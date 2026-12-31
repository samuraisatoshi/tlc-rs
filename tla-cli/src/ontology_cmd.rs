use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::time::Instant;

use tla_msg::sink;
use tla_sema::audit::parse_config;
use tla_sema::ontology_extract::extract_spec_ontology;
use tla_sema::ontology_port::active_ontology_port;
use tla_sema::spec::{LoaderConfig, Spec, Verdict};

use crate::llm::trace::shell_arg;
use crate::llm::{self, LlmTarget};
use crate::options::RunOptions;
use crate::pcal_cmd::{self, resolve_tla_path};
use crate::request::standard_modules_location;
use crate::sany_cmd::render::{
    absolute_parent, first_meaningful_error, resolve_cfg, CfgResolution,
};
use crate::subcmd::emit_subcmd_output;

#[path = "ontology_render.rs"]
mod render;

use render::{
    error_payload, render_ontology_coach, render_ontology_json, render_ontology_tsv,
    OntologyPayload,
};

pub const EXIT_ONTOLOGY_GAPS: i32 = 6;

pub fn run_ontology(options: &RunOptions) -> i32 {
    let started = Instant::now();
    let tla_path = resolve_tla_path(&options.main_file);
    let spec_display = tla_path.file_name().map_or_else(
        || options.main_file.clone(),
        |n| n.to_string_lossy().into_owned(),
    );
    let root_name = tla_path.file_stem().map_or_else(
        || options.main_file.clone(),
        |s| s.to_string_lossy().into_owned(),
    );
    let spec_dir = absolute_parent(&tla_path);

    if options.llm_ux.translate == Some(true) {
        if let Err(err) = pcal_cmd::translate_for_run(&options.main_file) {
            let payload = error_payload(
                "SYNTAX_OR_SEMA_ERROR",
                150,
                err.clone(),
                spec_display,
                "-".to_string(),
                String::new(),
                err,
            );
            return finish_ontology(options, &tla_path, payload, started.elapsed().as_millis());
        }
    }

    if !tla_path.is_file() {
        let msg = format!("Cannot find TLA+ module file {}.", tla_path.display());
        let payload = error_payload(
            "SYNTAX_OR_SEMA_ERROR",
            150,
            msg.clone(),
            spec_display,
            "-".to_string(),
            String::new(),
            format!("Error: {msg}"),
        );
        return finish_ontology(options, &tla_path, payload, started.elapsed().as_millis());
    }

    let resolved_cfg = resolve_cfg(&tla_path, &root_name, options.config_file.as_deref());
    let (cfg_display, parsed_cfg) = match resolved_cfg {
        CfgResolution::MissingExplicit { display, .. } => {
            let msg = format!(
                "TLC encountered the following error when trying to read the configuration file {display}: File not found."
            );
            let payload = error_payload(
                "CONFIG_ERROR",
                151,
                msg.clone(),
                spec_display,
                display,
                format!("Error: {msg}"),
                String::new(),
            );
            return finish_ontology(options, &tla_path, payload, started.elapsed().as_millis());
        }
        CfgResolution::Present { path, display } => {
            let text = match fs::read_to_string(&path) {
                Ok(t) => t,
                Err(e) => {
                    let msg = format!("Cannot read {display}: {e}");
                    let payload = error_payload(
                        "CONFIG_ERROR",
                        151,
                        msg.clone(),
                        spec_display,
                        display,
                        format!("Error: {msg}"),
                        String::new(),
                    );
                    return finish_ontology(
                        options,
                        &tla_path,
                        payload,
                        started.elapsed().as_millis(),
                    );
                }
            };
            match parse_config(&text) {
                Ok(cfg) => (display, Some(cfg)),
                Err(failure) => {
                    let payload = error_payload(
                        "CONFIG_ERROR",
                        151,
                        failure.message.clone(),
                        spec_display,
                        display,
                        format!("Error: {}", failure.message),
                        String::new(),
                    );
                    return finish_ontology(
                        options,
                        &tla_path,
                        payload,
                        started.elapsed().as_millis(),
                    );
                }
            }
        }
        CfgResolution::None => ("-".to_string(), None),
    };

    let alone = tla_intern::exclusive();
    if alone.is_outermost() {
        tla_intern::reset();
    }
    let mut loader = LoaderConfig::oracle(spec_dir);
    loader.library_dirs = options.library_dirs.clone();
    let std_loc = standard_modules_location();
    loader.standard_dir_display = std_loc.clone();
    loader.library_path_display =
        LoaderConfig::format_library_path_display(&loader.library_dirs, &std_loc);
    let mut spec = Spec::new(loader, &root_name);
    spec.validate_parse_units = true;
    let verdict = spec.run_front_end();
    let ok = matches!(verdict, Verdict::Accepted)
        && spec.init_errors.is_success()
        && spec.parse_errors.is_success()
        && spec.sema.errors.is_success();
    if !ok {
        let combined = format!("{}\n{}", spec.err, spec.out);
        let detail = first_meaningful_error(&combined).unwrap_or_else(|| {
            format!("SANY front-end rejected {root_name} ({}).", verdict.text())
        });
        let payload = error_payload(
            "SYNTAX_OR_SEMA_ERROR",
            150,
            detail,
            spec_display,
            cfg_display,
            spec.out,
            spec.err,
        );
        drop(alone);
        return finish_ontology(options, &tla_path, payload, started.elapsed().as_millis());
    }

    let Some(root_mod) = spec.sema.modules.root else {
        let payload = error_payload(
            "SYNTAX_OR_SEMA_ERROR",
            150,
            format!("Missing root module {root_name}."),
            spec_display,
            cfg_display,
            spec.out,
            spec.err,
        );
        drop(alone);
        return finish_ontology(options, &tla_path, payload, started.elapsed().as_millis());
    };

    let graph = extract_spec_ontology(&mut spec.sema, root_mod, parsed_cfg.as_ref());
    drop(alone);

    let port = active_ontology_port();
    let turtle = match port.export_turtle(&graph.triples) {
        Ok(export) => export,
        Err(err) => {
            let payload = error_payload(
                "ONTOLOGY_ERROR",
                1,
                err.clone(),
                spec_display,
                cfg_display,
                String::new(),
                format!("Error: {err}"),
            );
            return finish_ontology(options, &tla_path, payload, started.elapsed().as_millis());
        }
    };
    let lean = match port.export_lean4(&graph) {
        Ok(export) => export,
        Err(err) => {
            let payload = error_payload(
                "ONTOLOGY_ERROR",
                1,
                err.clone(),
                spec_display,
                cfg_display,
                String::new(),
                format!("Error: {err}"),
            );
            return finish_ontology(options, &tla_path, payload, started.elapsed().as_millis());
        }
    };

    if let (Some(ttl), Some(lean)) = (&options.ext.ontology_turtle, &options.ext.ontology_lean) {
        if Path::new(ttl) == Path::new(lean) {
            let msg =
                format!("Cannot write both Turtle and Lean 4 outputs to the same path: {ttl}");
            let payload = error_payload(
                "ONTOLOGY_ERROR",
                1,
                msg.clone(),
                spec_display,
                cfg_display,
                String::new(),
                format!("Error: {msg}"),
            );
            return finish_ontology(options, &tla_path, payload, started.elapsed().as_millis());
        }
    }
    if let Some(path) = &options.ext.ontology_turtle {
        if let Err(err) = llm::write_atomic(Path::new(path), &turtle.body) {
            let payload = error_payload(
                "ONTOLOGY_ERROR",
                1,
                format!("Cannot write Turtle file {path}: {err}"),
                spec_display,
                cfg_display,
                String::new(),
                format!("Error: cannot write --tlcrs-ontology-turtle file: {err}"),
            );
            return finish_ontology(options, &tla_path, payload, started.elapsed().as_millis());
        }
    }
    if let Some(path) = &options.ext.ontology_lean {
        if let Err(err) = llm::write_atomic(Path::new(path), &lean.body) {
            let payload = error_payload(
                "ONTOLOGY_ERROR",
                1,
                format!("Cannot write Lean 4 file {path}: {err}"),
                spec_display,
                cfg_display,
                String::new(),
                format!("Error: cannot write --tlcrs-ontology-lean file: {err}"),
            );
            return finish_ontology(options, &tla_path, payload, started.elapsed().as_millis());
        }
    }

    let gap_count = turtle.gaps.len();
    let (verdict, exit, why) = if gap_count == 0 {
        (
            "ONTOLOGY_OK",
            0,
            format!(
                "Ontology export completed with 0 gaps ({} triples, {} Lean obligations).",
                turtle.triple_count, lean.obligation_count
            ),
        )
    } else {
        (
            "ONTOLOGY_GAPS",
            EXIT_ONTOLOGY_GAPS,
            format!(
                "Ontology export found {gap_count} gap(s) ({} triples, {} Lean obligations).",
                turtle.triple_count, lean.obligation_count
            ),
        )
    };
    let mut stdout_text = String::new();
    for gap in &turtle.gaps {
        let _ = writeln!(stdout_text, "[{}] {}: {}", gap.code, gap.entity, gap.detail);
    }
    let _ = writeln!(
        stdout_text,
        "Ontology export completed: {} triples, {gap_count} gaps, {} Lean obligations ({} discharged, {} pending, {} translated, proof=no).",
        turtle.triple_count,
        lean.obligation_count,
        lean.discharged_count,
        lean.pending_count,
        lean.translated_formulas
    );
    let payload = OntologyPayload {
        verdict,
        exit,
        why,
        cfg_display,
        spec_display,
        triple_count: turtle.triple_count,
        variables: graph.variables,
        constants: graph.constants,
        invariants: graph.invariants,
        properties: graph.properties,
        actions: graph.actions,
        refinements: graph.refinements,
        blast_radius: graph.blast_radius,
        gaps: turtle.gaps,
        lean_module: lean.module_name,
        lean_obligation_count: lean.obligation_count,
        lean_discharged_count: lean.discharged_count,
        lean_pending_count: lean.pending_count,
        lean_translated_formulas: lean.translated_formulas,
        stdout_text,
        stderr_text: String::new(),
    };
    finish_ontology(options, &tla_path, payload, started.elapsed().as_millis())
}

fn finish_ontology(
    options: &RunOptions,
    tla_path: &Path,
    payload: OntologyPayload,
    elapsed_ms: u128,
) -> i32 {
    let spec_arg = shell_arg(&tla_path.display().to_string());
    let how = match payload.exit {
        0 => format!("Check Lean obligations with lean or run model checking on {spec_arg}."),
        EXIT_ONTOLOGY_GAPS => {
            format!("Resolve listed ontology gaps and re-run tlc-rs --tlcrs-ontology {spec_arg}.")
        }
        151 => format!(
            "Fix configuration file {} and re-run tlc-rs --tlcrs-ontology {spec_arg}.",
            payload.cfg_display
        ),
        _ => format!("Fix input errors and re-run tlc-rs --tlcrs-ontology {spec_arg}."),
    };
    let tsv = render_ontology_tsv(&payload, &how, elapsed_ms);
    let coach = render_ontology_coach(&payload, &how, elapsed_ms);
    let json = render_ontology_json(&payload, &how, elapsed_ms);

    let mut ux = options.llm_ux.clone();
    let json_stdout = matches!(ux.trace_json, Some(LlmTarget::Stdout));
    if json_stdout {
        if matches!(ux.llm, Some(LlmTarget::Stdout)) {
            ux.llm = Some(LlmTarget::Off);
        }
        if ux.explain.is_some() && !matches!(ux.explain, Some(crate::llm::ExplainTarget::File(_))) {
            ux.explain = Some(crate::llm::ExplainTarget::Off);
        }
    }
    let mut io_ok = emit_subcmd_output(
        &ux,
        if json_stdout {
            ""
        } else {
            &payload.stdout_text
        },
        &payload.stderr_text,
        &tsv,
        &coach,
    );
    match ux.trace_json.take() {
        Some(LlmTarget::Stdout) => {
            for line in json.lines() {
                println!("{line}");
            }
        }
        Some(LlmTarget::File(path)) => {
            if let Err(err) = llm::write_atomic(&path, &json) {
                sink::eprintln(&format!(
                    "Error: cannot write --tlcrs-trace-json file: {err}"
                ));
                io_ok = false;
            }
        }
        Some(LlmTarget::Off) | None => {}
    }
    if !io_ok && payload.exit == 0 {
        1
    } else {
        payload.exit
    }
}
