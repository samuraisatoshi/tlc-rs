mod render;

use std::fmt::Write as _;
use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::time::Instant;

use tla_check::exit_status::exit_status;
use tla_eval::lock::lock;
use tla_eval::spec::{construct, ConstructError, SpecSource};
use tla_msg::{ec, sink};
use tla_sema::spec::{LoaderConfig, Spec, Verdict};
use tla_value::Fp64;

use crate::llm::Requested;
use crate::pcal_cmd::{apply_ux, consume_optional_mode, resolve_tla_path, split_tlcrs_ux};
use crate::request::standard_modules_location;
use render::{absolute_parent, finish_sany, first_meaningful_error, pcal_drift_warning};

pub const OPTION_SANY: &str = "--tlcrs-sany";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SanyArgs {
    pub spec: String,
    pub config: Option<String>,
    pub warnings: bool,
    pub ux: Requested,
}

pub(crate) struct SanySummary {
    pub what_code: &'static str,
    pub exit: i32,
    pub why: String,
    pub cfg_display: String,
    pub variables: Vec<String>,
    pub constants: Vec<String>,
    pub actions: Vec<String>,
    pub invariants: Vec<String>,
    pub properties: Vec<String>,
    pub stdout_text: String,
    pub stderr_text: String,
    pub error_file: PathBuf,
}

impl SanySummary {
    fn failed(
        what_code: &'static str,
        exit: i32,
        why: String,
        cfg_display: String,
        stdout_text: String,
        stderr_text: String,
        error_file: PathBuf,
    ) -> Self {
        Self {
            what_code,
            exit,
            why,
            cfg_display,
            variables: Vec::new(),
            constants: Vec::new(),
            actions: Vec::new(),
            invariants: Vec::new(),
            properties: Vec::new(),
            stdout_text,
            stderr_text,
            error_file,
        }
    }
}

pub fn parse_args(
    args: &[String],
    lookup: &dyn Fn(&str) -> Option<String>,
) -> Result<SanyArgs, String> {
    let mut spec: Option<String> = None;
    let mut config: Option<String> = None;
    let mut warnings = true;
    let mut ux = Requested::default();
    let mut idx = 0usize;
    while idx < args.len() {
        let arg = &args[idx];
        idx += 1;
        if arg == OPTION_SANY {
            continue;
        }
        if arg == "-nowarning" {
            warnings = false;
            continue;
        }
        if arg == "-config" {
            let Some(cfg) = args.get(idx) else {
                return Err("Error: expect a file name for -config option.".to_string());
            };
            idx += 1;
            config = Some(cfg.clone());
            continue;
        }
        if let Some((name, inline)) = split_tlcrs_ux(arg) {
            let val = inline.or_else(|| consume_optional_mode(args, &mut idx, spec.is_some()));
            apply_ux(&mut ux, name, val.as_deref())?;
            continue;
        }
        if arg.starts_with('-') {
            return Err(format!("Error: unrecognized --tlcrs-sany option: {arg}"));
        }
        if let Some(prev) = &spec {
            return Err(format!(
                "Error: more than one input files: {prev} and {arg}"
            ));
        }
        spec = Some(arg.clone());
    }
    let Some(spec) = spec else {
        return Err("Error: Missing input TLA+ module.".to_string());
    };
    ux.fill_from_environment(lookup)?;
    Ok(SanyArgs {
        spec,
        config,
        warnings,
        ux,
    })
}

pub fn execute(args: &SanyArgs) -> i32 {
    let started = Instant::now();
    let tla_path = resolve_tla_path(&args.spec);
    let spec_display = tla_path
        .file_name()
        .map_or_else(|| args.spec.clone(), |n| n.to_string_lossy().into_owned());
    let root_name = tla_path
        .file_stem()
        .map_or_else(|| args.spec.clone(), |s| s.to_string_lossy().into_owned());
    let spec_dir = absolute_parent(&tla_path);

    if !tla_path.is_file() {
        let msg = format!("Cannot find TLA+ module file {}.", tla_path.display());
        let summary = SanySummary::failed(
            "SYNTAX_OR_SEMA_ERROR",
            150,
            msg.clone(),
            "-".to_string(),
            String::new(),
            format!("Error: {msg}"),
            tla_path.clone(),
        );
        return finish_sany(
            args,
            &tla_path,
            &spec_display,
            summary,
            started.elapsed().as_millis(),
        );
    }

    let resolved_cfg = resolve_cfg(&tla_path, &root_name, args.config.as_deref());
    let alone = tla_intern::exclusive();
    if alone.is_outermost() {
        tla_intern::reset();
    }

    let summary = match resolved_cfg {
        CfgResolution::MissingExplicit { path, display } => {
            let msg = format!(
                "TLC encountered the following error when trying to read the configuration file {display}: File not found."
            );
            SanySummary::failed(
                "CONFIG_ERROR",
                151,
                msg.clone(),
                display,
                format!("Error: {msg}"),
                String::new(),
                path,
            )
        }
        CfgResolution::Present { path, display } => validate_with_cfg(
            &tla_path,
            &spec_dir,
            &root_name,
            &path,
            &display,
            args.warnings,
        ),
        CfgResolution::None => {
            validate_module_only(&tla_path, &spec_dir, &root_name, args.warnings)
        }
    };
    drop(alone);
    finish_sany(
        args,
        &tla_path,
        &spec_display,
        summary,
        started.elapsed().as_millis(),
    )
}

enum CfgResolution {
    Present { path: PathBuf, display: String },
    MissingExplicit { path: PathBuf, display: String },
    None,
}

fn resolve_cfg(tla_path: &Path, root_name: &str, explicit: Option<&str>) -> CfgResolution {
    if let Some(raw) = explicit {
        let with_ext = if raw.ends_with(".cfg") {
            raw.to_string()
        } else {
            format!("{raw}.cfg")
        };
        let direct = PathBuf::from(&with_ext);
        let candidate = if direct.is_file() || direct.is_absolute() {
            direct
        } else if let Some(parent) = tla_path.parent().filter(|p| !p.as_os_str().is_empty()) {
            let joined = parent.join(&with_ext);
            if joined.is_file() {
                joined
            } else {
                PathBuf::from(&with_ext)
            }
        } else {
            direct
        };
        let display = candidate
            .file_name()
            .map_or_else(|| with_ext.clone(), |n| n.to_string_lossy().into_owned());
        if candidate.is_file() {
            CfgResolution::Present {
                path: candidate,
                display,
            }
        } else {
            CfgResolution::MissingExplicit {
                path: candidate,
                display,
            }
        }
    } else {
        let default_name = format!("{root_name}.cfg");
        let candidate = match tla_path.parent().filter(|p| !p.as_os_str().is_empty()) {
            Some(parent) => parent.join(&default_name),
            None => PathBuf::from(&default_name),
        };
        if candidate.is_file() {
            CfgResolution::Present {
                path: candidate,
                display: default_name,
            }
        } else {
            CfgResolution::None
        }
    }
}

fn validate_with_cfg(
    tla_path: &Path,
    spec_dir: &Path,
    root_name: &str,
    cfg_path: &Path,
    cfg_display: &str,
    warnings: bool,
) -> SanySummary {
    let config_text = match fs::read_to_string(cfg_path) {
        Ok(t) => t,
        Err(e) => {
            let msg = format!("Cannot read {cfg_display}: {e}");
            return SanySummary::failed(
                "CONFIG_ERROR",
                151,
                msg.clone(),
                cfg_display.to_string(),
                format!("Error: {msg}"),
                String::new(),
                cfg_path.to_path_buf(),
            );
        }
    };
    let source = SpecSource {
        spec_dir: spec_dir.to_path_buf(),
        root_name: root_name.to_string(),
        config_text,
        standard_modules: Some(standard_modules_location()),
    };
    sink::set_echo(false);
    sink::set_warnings(warnings);
    let _ = sink::take();
    let fp64 = Fp64::from_index(0).expect("fp 0");
    let outcome = catch_unwind(AssertUnwindSafe(|| construct(&source, fp64)));
    let captured = sink::take().join("\n");
    sink::set_echo(true);
    sink::set_warnings(true);

    match outcome {
        Ok(Ok(tool)) => {
            let guard = lock(&tool.spec);
            let variables: Vec<String> = guard
                .variables
                .iter()
                .map(|&id| tool.sema.name(id).to_string())
                .collect();
            let mut constants = Vec::new();
            if let Some(root_mod) = guard.root_module {
                if let Some(decls) = &tool.sema.module(root_mod).constant_decls {
                    for &cid in decls {
                        constants.push(tool.sema.name(cid).to_string());
                    }
                }
            }
            let actions: Vec<String> = guard
                .actions
                .iter()
                .map(|a| {
                    tla_intern::text_of(a.name)
                        .map_or_else(|| "Action".to_string(), |s| s.to_string())
                })
                .collect();
            let invariants: Vec<String> = guard.invariants.iter().map(|(_, n)| n.clone()).collect();
            let properties: Vec<String> = guard.temporals.iter().map(|(_, n)| n.clone()).collect();
            drop(guard);

            let pcal_warn = if warnings {
                pcal_drift_warning(tla_path, root_name)
            } else {
                None
            };
            let mut why = format!(
                "SANY and config validation passed ({} vars, {} actions, {} invariants, {} properties).",
                variables.len(),
                actions.len(),
                invariants.len(),
                properties.len()
            );
            if let Some(w) = &pcal_warn {
                why.push(' ');
                why.push_str(w);
            }
            let mut stdout_text = captured;
            if !stdout_text.is_empty() && !stdout_text.ends_with('\n') {
                stdout_text.push('\n');
            }
            if let Some(w) = &pcal_warn {
                let _ = writeln!(stdout_text, "{w}");
            }
            let _ = writeln!(
                stdout_text,
                "SANY validation completed: module {root_name} + {cfg_display} valid."
            );
            SanySummary {
                what_code: "SANY_VALID",
                exit: 0,
                why,
                cfg_display: cfg_display.to_string(),
                variables,
                constants,
                actions,
                invariants,
                properties,
                stdout_text,
                stderr_text: String::new(),
                error_file: tla_path.to_path_buf(),
            }
        }
        Ok(Err(ConstructError::Config(failure))) => {
            let why = failure.message.clone();
            SanySummary::failed(
                "CONFIG_ERROR",
                151,
                why.clone(),
                cfg_display.to_string(),
                format!("{captured}\nError: {why}").trim().to_string(),
                String::new(),
                cfg_path.to_path_buf(),
            )
        }
        Ok(Err(ConstructError::Value(err))) => {
            let exit = exit_status(err.code);
            let code = if exit == 151
                || matches!(
                    err.code,
                    ec::TLC_CONFIG_ID_DOES_NOT_APPEAR_IN_SPEC
                        | ec::TLC_CONFIG_NOT_BOTH_SPEC_AND_INIT
                ) {
                "CONFIG_ERROR"
            } else {
                "SYNTAX_OR_SEMA_ERROR"
            };
            let final_exit = if exit == 0 { 150 } else { exit };
            let detail = first_meaningful_error(&captured).unwrap_or_else(|| err.message.clone());
            let target = if code == "CONFIG_ERROR" {
                cfg_path.to_path_buf()
            } else {
                tla_path.to_path_buf()
            };
            let out_txt = if captured.trim().is_empty() {
                format!("Error: {}", err.message)
            } else {
                captured
            };
            SanySummary::failed(
                code,
                final_exit,
                detail,
                cfg_display.to_string(),
                out_txt,
                String::new(),
                target,
            )
        }
        Ok(Err(ConstructError::Java { class, message })) => {
            let why = format!("{class}: {message}");
            SanySummary::failed(
                "SYNTAX_OR_SEMA_ERROR",
                150,
                why.clone(),
                cfg_display.to_string(),
                format!("{captured}\nError: {why}").trim().to_string(),
                String::new(),
                tla_path.to_path_buf(),
            )
        }
        Ok(Err(ConstructError::Defect(msg))) => SanySummary::failed(
            "INTERNAL_DEFECT",
            3,
            msg.clone(),
            cfg_display.to_string(),
            captured,
            format!("Error: {msg}"),
            tla_path.to_path_buf(),
        ),
        Err(_) => SanySummary::failed(
            "SYNTAX_OR_SEMA_ERROR",
            150,
            first_meaningful_error(&captured).unwrap_or_else(|| {
                "Unexpected exception during SANY/config construction.".to_string()
            }),
            cfg_display.to_string(),
            captured,
            String::new(),
            tla_path.to_path_buf(),
        ),
    }
}

fn validate_module_only(
    tla_path: &Path,
    spec_dir: &Path,
    root_name: &str,
    warnings: bool,
) -> SanySummary {
    let mut loader = LoaderConfig::oracle(spec_dir.to_path_buf());
    let std_loc = standard_modules_location();
    loader.standard_dir_display = std_loc.clone();
    loader.library_path_display = format!("{std_loc}/");
    let mut spec = Spec::new(loader, root_name);
    spec.validate_parse_units = true;
    let verdict = spec.run_front_end();
    let ok = matches!(verdict, Verdict::Accepted)
        && spec.init_errors.is_success()
        && spec.parse_errors.is_success()
        && spec.sema.errors.is_success();
    if ok {
        let mut variables = Vec::new();
        let mut constants = Vec::new();
        let mut actions = Vec::new();
        if let Some(root_mod) = spec.sema.modules.root {
            for vid in spec.sema.variable_decls(root_mod) {
                variables.push(spec.sema.name(vid).to_string());
            }
            for cid in spec.sema.constant_decls(root_mod) {
                constants.push(spec.sema.name(cid).to_string());
            }
            for oid in spec.sema.module_op_defs(root_mod) {
                actions.push(spec.sema.name(oid).to_string());
            }
        }
        let pcal_warn = if warnings {
            pcal_drift_warning(tla_path, root_name)
        } else {
            None
        };
        let mut why = format!(
            "SANY module validation passed ({} vars, {} constants, {} operators; no .cfg checked).",
            variables.len(),
            constants.len(),
            actions.len()
        );
        if let Some(w) = &pcal_warn {
            why.push(' ');
            why.push_str(w);
        }
        let mut stdout_text = spec.out.clone();
        if !stdout_text.is_empty() && !stdout_text.ends_with('\n') {
            stdout_text.push('\n');
        }
        if let Some(w) = &pcal_warn {
            let _ = writeln!(stdout_text, "{w}");
        }
        let _ = writeln!(
            stdout_text,
            "SANY validation completed: module {root_name} valid (no .cfg)."
        );
        SanySummary {
            what_code: "SANY_VALID",
            exit: 0,
            why,
            cfg_display: "-".to_string(),
            variables,
            constants,
            actions,
            invariants: Vec::new(),
            properties: Vec::new(),
            stdout_text,
            stderr_text: spec.err,
            error_file: tla_path.to_path_buf(),
        }
    } else {
        let combined = format!("{}\n{}", spec.err, spec.out);
        let detail = first_meaningful_error(&combined).unwrap_or_else(|| {
            format!("SANY front-end rejected {root_name} ({}).", verdict.text())
        });
        SanySummary::failed(
            "SYNTAX_OR_SEMA_ERROR",
            150,
            detail,
            "-".to_string(),
            spec.out,
            spec.err,
            tla_path.to_path_buf(),
        )
    }
}
