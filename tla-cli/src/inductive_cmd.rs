use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::time::Instant;

use tla_check::inductive::cert_render::render_proof_cert_file;
use tla_check::inductive::{check_inductive, InductiveStatus};
use tla_msg::sink;
use tla_sema::audit::parse_config;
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

#[path = "inductive_render.rs"]
mod render;

use render::{
    error_payload, render_inductive_coach, render_inductive_json, render_inductive_tsv,
    InductivePayload,
};

pub const EXIT_INDUCTIVE_INCONCLUSIVE: i32 = 7;

pub fn run_inductive(options: &RunOptions) -> i32 {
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
            return finish_inductive(options, &tla_path, payload, started.elapsed().as_millis());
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
        return finish_inductive(options, &tla_path, payload, started.elapsed().as_millis());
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
            return finish_inductive(options, &tla_path, payload, started.elapsed().as_millis());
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
                    return finish_inductive(
                        options,
                        &tla_path,
                        payload,
                        started.elapsed().as_millis(),
                    );
                }
            };
            match parse_config(&text) {
                Ok(cfg) => (display, cfg),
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
                    return finish_inductive(
                        options,
                        &tla_path,
                        payload,
                        started.elapsed().as_millis(),
                    );
                }
            }
        }
        CfgResolution::None => {
            let msg = "--tlcrs-inductive requires a .cfg file with INVARIANT.".to_string();
            let payload = error_payload(
                "REFUSED",
                crate::EXIT_REFUSED,
                msg.clone(),
                spec_display,
                "-".to_string(),
                String::new(),
                format!("Error: {msg}"),
            );
            return finish_inductive(options, &tla_path, payload, started.elapsed().as_millis());
        }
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
        return finish_inductive(options, &tla_path, payload, started.elapsed().as_millis());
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
        return finish_inductive(options, &tla_path, payload, started.elapsed().as_millis());
    };
    let report = check_inductive(&mut spec.sema, root_mod, &parsed_cfg);
    drop(alone);

    let mut smt2_written = None;
    if let Some(path) = &options.ext.inductive_smt {
        if let Err(err) = llm::write_atomic(Path::new(path), &report.smt2) {
            let payload = error_payload(
                "INDUCTIVE_ERROR",
                1,
                format!("Cannot write SMT-LIB2 file {path}: {err}"),
                spec_display,
                cfg_display,
                String::new(),
                format!("Error: cannot write --tlcrs-inductive-smt file: {err}"),
            );
            return finish_inductive(options, &tla_path, payload, started.elapsed().as_millis());
        }
        smt2_written = Some(path.clone());
    }

    let mut cert_written = None;
    if let Some(path) = &options.ext.proof_cert {
        match render_proof_cert_file(&report, Path::new(path)) {
            Ok(body) => {
                if let Err(err) = llm::write_atomic(Path::new(path), &body) {
                    let payload = error_payload(
                        "INDUCTIVE_ERROR",
                        1,
                        format!("Cannot write proof cert file {path}: {err}"),
                        spec_display,
                        cfg_display,
                        String::new(),
                        format!("Error: cannot write --tlcrs-proof-cert file: {err}"),
                    );
                    return finish_inductive(
                        options,
                        &tla_path,
                        payload,
                        started.elapsed().as_millis(),
                    );
                }
                cert_written = Some(path.clone());
            }
            Err(err) => {
                let payload = error_payload(
                    "REFUSED",
                    crate::EXIT_REFUSED,
                    err.clone(),
                    spec_display,
                    cfg_display,
                    String::new(),
                    format!("Error: {err}"),
                );
                return finish_inductive(
                    options,
                    &tla_path,
                    payload,
                    started.elapsed().as_millis(),
                );
            }
        }
    }

    let (exit, proof) = match report.status {
        InductiveStatus::Proved => (0, true),
        InductiveStatus::Refuted => (12, false),
        InductiveStatus::Inconclusive => (EXIT_INDUCTIVE_INCONCLUSIVE, false),
        InductiveStatus::Refused => (crate::EXIT_REFUSED, false),
    };
    let mut stdout_text = String::new();
    let _ = writeln!(
        stdout_text,
        "Inductive check: {} ({} proved, {} refuted, {} inconclusive, proof={}).",
        report.status.as_str(),
        report.proved_count(),
        report.refuted_count(),
        report.inconclusive_count(),
        if proof { "yes" } else { "no" }
    );
    for ob in &report.obligations {
        let _ = writeln!(
            stdout_text,
            "  [{}:{}] {} - {}",
            ob.kind.as_str(),
            ob.invariant,
            ob.status.as_str(),
            ob.reason
        );
    }
    let payload = InductivePayload {
        verdict: report.status.as_str(),
        exit,
        proof,
        why: report.why,
        cfg_display,
        spec_display,
        variables: report.variables,
        constants: report.constants,
        invariants: report.invariants,
        obligations: report.obligations,
        smt2_written,
        cert_written,
        stdout_text,
        stderr_text: String::new(),
    };
    finish_inductive(options, &tla_path, payload, started.elapsed().as_millis())
}

fn finish_inductive(
    options: &RunOptions,
    tla_path: &Path,
    payload: InductivePayload,
    elapsed_ms: u128,
) -> i32 {
    let spec_arg = shell_arg(&tla_path.display().to_string());
    let how = match payload.exit {
        0 => "All inductive obligations proved with verified certificates.".to_string(),
        12 => format!("Strengthen the invariant or fix Next to eliminate the CTI on {spec_arg}."),
        EXIT_INDUCTIVE_INCONCLUSIVE => {
            format!(
                "Pass --tlcrs-inductive-smt out.smt2 and check with an SMT solver on {spec_arg}."
            )
        }
        crate::EXIT_REFUSED => {
            format!("Provide a .cfg with INVARIANT and Init/Next for {spec_arg}.")
        }
        151 => format!(
            "Fix configuration file {} and re-run tlc-rs --tlcrs-inductive {spec_arg}.",
            payload.cfg_display
        ),
        _ => format!("Fix TLA+ syntax or semantic errors in {spec_arg}."),
    };
    let llm_tsv = render_inductive_tsv(&payload, &how, elapsed_ms);
    let coach = render_inductive_coach(&payload, &how, elapsed_ms);
    let mut exit = payload.exit;
    let emitted = emit_subcmd_output(
        &options.llm_ux,
        &payload.stdout_text,
        &payload.stderr_text,
        &llm_tsv,
        &coach,
    );
    if !emitted {
        exit = 1;
    }
    if let Some(target) = &options.llm_ux.trace_json {
        let json = render_inductive_json(&payload, &how, elapsed_ms);
        match target {
            LlmTarget::Off => {}
            LlmTarget::Stdout => print!("{json}"),
            LlmTarget::File(path) => {
                if let Err(err) = llm::write_atomic(path, &json) {
                    sink::eprintln(&format!("tlc-rs: {err}"));
                    exit = 1;
                }
            }
        }
    }
    exit
}
