use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};

use tla_check::inductive::gap::{
    analyze_inductive_gap, GapConfig, GapVerdict, DEFAULT_GAP_MAX_STATES,
};
use tla_eval::spec::{ConstructError, SpecSource};
use tla_sema::audit::parse_config;
use tla_sema::directives::parse_directives_if_ext;
use tla_sema::history_soundness::check_directives_and_history;
use tla_sema::spec::{LoaderConfig, Spec, Verdict};
use tla_value::Fp64;

use crate::options::RunOptions;
use crate::pcal_cmd::{self, resolve_tla_path};
use crate::request::standard_modules_location;
use crate::sany_cmd::render::{
    absolute_parent, first_meaningful_error, resolve_cfg, CfgResolution,
};

#[path = "inductive_gap_render.rs"]
mod render;

pub use render::{
    render_inductive_gap_error_json, render_inductive_gap_json, EXIT_INDUCTIVE_GAP_UNREACHABLE,
};

pub fn run_inductive_gap(options: &RunOptions) -> i32 {
    let tla_path = resolve_tla_path(&options.main_file);
    let root_name = tla_path.file_stem().map_or_else(
        || options.main_file.clone(),
        |s| s.to_string_lossy().into_owned(),
    );
    let spec_dir = absolute_parent(&tla_path);
    let ext_enabled = options.ext.ext.unwrap_or(true);
    let full = options.ext.wave5.inductive_gap_is_full();

    if options.llm_ux.translate == Some(true) {
        if let Err(err) = pcal_cmd::translate_for_run(&options.main_file) {
            return emit_err("SYNTAX_OR_SEMA_ERROR", 150, &err);
        }
    }
    if !tla_path.is_file() {
        return emit_err(
            "SYNTAX_OR_SEMA_ERROR",
            150,
            &format!("Cannot find TLA+ module file {}.", tla_path.display()),
        );
    }

    let config_text = match resolve_cfg(&tla_path, &root_name, options.config_file.as_deref()) {
        CfgResolution::MissingExplicit { display, .. } => {
            return emit_err(
                "CONFIG_ERROR",
                151,
                &format!("Configuration file not found: {display}."),
            );
        }
        CfgResolution::Present { path, display } => match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(err) => {
                return emit_err(
                    "CONFIG_ERROR",
                    151,
                    &format!("Cannot read {display}: {err}"),
                );
            }
        },
        CfgResolution::None => {
            return emit_err(
                "REFUSED",
                crate::EXIT_REFUSED,
                "--tlcrs-inductive-gap requires a .cfg file with INVARIANT.",
            );
        }
    };
    let parsed_cfg = match parse_config(&config_text) {
        Ok(cfg) => cfg,
        Err(failure) => return emit_err("CONFIG_ERROR", 151, &failure.message),
    };

    let root_src = fs::read_to_string(&tla_path).ok();
    let fp_index = options.fp_index.unwrap_or(0);
    let fp64 = Fp64::from_index(fp_index).unwrap_or_else(|| Fp64::from_index(0).expect("fp0"));
    tla_eval::modules::set_random_seed(options.seed.unwrap_or(0));

    let source = SpecSource {
        spec_dir: spec_dir.clone(),
        root_name: root_name.clone(),
        config_text,
        standard_modules: Some(standard_modules_location()),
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
        drop(alone);
        return emit_err("SYNTAX_OR_SEMA_ERROR", 150, &detail);
    }
    let Some(root_mod) = spec.sema.modules.root else {
        drop(alone);
        return emit_err(
            "SYNTAX_OR_SEMA_ERROR",
            150,
            &format!("Missing root module {root_name}."),
        );
    };

    let _quiet = QuietGuard::enter();
    let mut hook_err: Option<String> = None;
    let built = catch_unwind(AssertUnwindSafe(|| {
        tla_eval::spec::construct_with_ext_libs_and_hook(
            &source,
            &options.library_dirs,
            fp64,
            ext_enabled,
            |sema, mod_root, cfg, _has_pcal| {
                if ext_enabled {
                    if let Some(src) = root_src.as_deref() {
                        if let Err(err) = check_directives(src, sema, mod_root, cfg) {
                            hook_err = Some(err.clone());
                            return Err(err);
                        }
                    }
                }
                Ok(())
            },
        )
    }));

    let tool = match built {
        Ok(Ok(tool)) => tool,
        Ok(Err(ConstructError::Config(failure))) => {
            drop(_quiet);
            drop(alone);
            return emit_err("CONFIG_ERROR", 151, &failure.message);
        }
        Ok(Err(ConstructError::Value(err))) => {
            drop(_quiet);
            drop(alone);
            let msg = hook_err.unwrap_or_else(|| err.message.clone());
            return emit_err("SYNTAX_OR_SEMA_ERROR", 150, &msg);
        }
        Ok(Err(ConstructError::Java { class, message })) => {
            drop(_quiet);
            drop(alone);
            return emit_err("SYNTAX_OR_SEMA_ERROR", 150, &format!("{class}: {message}"));
        }
        Ok(Err(ConstructError::Defect(msg))) => {
            drop(_quiet);
            drop(alone);
            return emit_err("DEFECT", crate::EXIT_DEFECT, &msg);
        }
        Err(_) => {
            drop(_quiet);
            drop(alone);
            return emit_err(
                "DEFECT",
                crate::EXIT_DEFECT,
                "Unexpected panic while constructing spec for inductive gap check.",
            );
        }
    };

    tool.set_ext_mode(ext_enabled);
    let gap_cfg = GapConfig {
        max_states: options
            .ext
            .wave5
            .inductive_gap_max_states()
            .unwrap_or(DEFAULT_GAP_MAX_STATES),
        max_depth: options.depth.and_then(|d| usize::try_from(d).ok()),
        max_time_secs: options.limits.settings.time_seconds,
        symbolic_depth: options.ext.symbolic_max_depth(),
    };
    let report = analyze_inductive_gap(&mut spec.sema, root_mod, &parsed_cfg, &tool, &gap_cfg);
    drop(_quiet);
    drop(alone);

    let exit = match report.verdict {
        GapVerdict::InductiveProved => 0,
        GapVerdict::ReachableBug => 12,
        GapVerdict::UnreachableExhaustive => EXIT_INDUCTIVE_GAP_UNREACHABLE,
        GapVerdict::UnknownBounded => crate::EXIT_INDUCTIVE_INCONCLUSIVE,
        GapVerdict::Refused => crate::EXIT_REFUSED,
    };
    print!(
        "{}",
        render_inductive_gap_json(&root_name, &report, exit, full)
    );
    exit
}

fn check_directives(
    src: &str,
    sema: &mut tla_sema::sema::Sema,
    root_mod: tla_sema::graph::Nid,
    cfg: &tla_sema::audit::ModelConfig,
) -> Result<(), String> {
    if !src.contains('@') {
        return Ok(());
    }
    let parsed = parse_directives_if_ext(src, true);
    if !parsed.errors.is_empty() {
        let mut msg = String::from("Native directive error:");
        for err in &parsed.errors {
            msg.push_str(&format!(
                " line {} [{}] {};",
                err.line, err.code, err.detail
            ));
        }
        return Err(msg);
    }
    if parsed.directives.is_empty() {
        return Ok(());
    }
    let report = check_directives_and_history(sema, root_mod, Some(cfg), &parsed.directives);
    if !report.violations.is_empty() {
        let mut msg = String::from("Directive or history soundness violation:");
        for v in &report.violations {
            msg.push_str(&format!(" [{}] {}: {};", v.code, v.symbol, v.detail));
        }
        return Err(msg);
    }
    Ok(())
}

fn emit_err(code: &str, exit: i32, message: &str) -> i32 {
    print!("{}", render_inductive_gap_error_json(code, exit, message));
    eprintln!("Error: {message}");
    exit
}

struct QuietGuard;

impl QuietGuard {
    fn enter() -> Self {
        tla_msg::sink::set_quiet(true);
        Self
    }
}

impl Drop for QuietGuard {
    fn drop(&mut self) {
        tla_msg::sink::set_quiet(false);
    }
}
