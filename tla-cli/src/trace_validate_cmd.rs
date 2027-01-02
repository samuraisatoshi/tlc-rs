use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use tla_check::trace_validate::{
    validate_trace, TraceEvent, TraceValidateConfig, TraceValidateReport, TraceValue,
    DEFAULT_MAX_FRONTIER,
};
use tla_eval::lock::lock;
use tla_eval::spec::{ConstructError, SpecSource};
use tla_eval::tool::Tool;
use tla_sema::directives::{parse_directives_if_ext, Directive};
use tla_sema::history_soundness::check_directives_and_history;
use tla_value::Fp64;

use crate::options::RunOptions;
use crate::pcal_cmd::{self, resolve_tla_path};
use crate::request::standard_modules_location;
use crate::sany_cmd::render::{absolute_parent, resolve_cfg, CfgResolution};
use crate::trace_json::{
    parse_trace_jsonl_file, ParsedTrace, TraceInputFormat, TraceJsonVal, TraceParseLimits,
};
use crate::trace_map::{parse_trace_map_file, TraceMapSpec};

#[path = "trace_validate_render.rs"]
mod render;

pub use render::{
    detect_map_domain_drift, exit_code_for, render_trace_error_json, render_trace_map_init_json,
    render_trace_validate_json, EXIT_TRACE_INCONCLUSIVE, EXIT_TRACE_INVALID, EXIT_TRACE_REORDERED,
};

type ToolBuildErr = (&'static str, i32, String);
type BuiltTool = (Tool, String, Vec<Directive>);

pub(crate) struct BatchTraceResult {
    pub(crate) module: String,
    pub(crate) format: TraceInputFormat,
    pub(crate) trace_sha256: String,
    pub(crate) map_sha256: Option<String>,
    pub(crate) domain_drift: Vec<String>,
    pub(crate) report: TraceValidateReport,
}

pub fn run_trace_validate(options: &RunOptions) -> i32 {
    let Some(trace_path_str) = options.ext.wave5.trace_validate.as_deref() else {
        return emit_err("USAGE_ERROR", 2, "Missing --tlcrs-trace-validate path.");
    };
    let ext_enabled = options.ext.ext.unwrap_or(true);
    let parsed_trace =
        match parse_trace_jsonl_file(Path::new(trace_path_str), TraceParseLimits::default()) {
            Ok(p) => p,
            Err(err) => return emit_err("TRACE_PARSE_ERROR", 2, &err.to_string()),
        };
    let map_spec = match options.ext.wave5.trace_map.as_deref() {
        Some(mp) => match parse_trace_map_file(Path::new(mp), TraceParseLimits::default()) {
            Ok(m) => Some(m),
            Err(err) => return emit_err("TRACE_MAP_ERROR", 2, &err.to_string()),
        },
        None => None,
    };

    if options.llm_ux.translate == Some(true) {
        if let Err(err) = pcal_cmd::translate_for_run(&options.main_file) {
            return emit_err("SYNTAX_OR_SEMA_ERROR", 150, &err);
        }
    }

    let tla_path = resolve_tla_path(&options.main_file);
    let cfg_opt = options.config_file.as_deref().map(Path::new);
    match validate_trace_batch_in_process(
        &tla_path,
        cfg_opt,
        map_spec.as_ref(),
        &[parsed_trace],
        ext_enabled,
        options.fp_index.unwrap_or(0),
        options.seed.unwrap_or(0),
        &options.library_dirs,
    ) {
        Ok(mut results) => {
            let item = results.remove(0);
            let exit = exit_code_for(item.report.verdict);
            print!(
                "{}",
                render_trace_validate_json(
                    &item.module,
                    item.format,
                    &item.trace_sha256,
                    item.map_sha256.as_deref(),
                    &item.domain_drift,
                    &item.report,
                )
            );
            exit
        }
        Err((code, exit, msg)) => emit_err(code, exit, &msg),
    }
}

pub fn run_trace_map_init(options: &RunOptions) -> i32 {
    let Some(out_path) = options.ext.wave5.trace_map_init.as_deref() else {
        return emit_err("USAGE_ERROR", 2, "Missing --tlcrs-trace-map-init path.");
    };
    let ext_enabled = options.ext.ext.unwrap_or(true);
    let tla_path = resolve_tla_path(&options.main_file);
    let cfg_opt = options.config_file.as_deref().map(Path::new);
    let (tool, _root_name, directives) = match build_tool(
        &tla_path,
        cfg_opt,
        ext_enabled,
        options.fp_index.unwrap_or(0),
        options.seed.unwrap_or(0),
        &options.library_dirs,
    ) {
        Ok(res) => res,
        Err((code, exit, msg)) => return emit_err(code, exit, &msg),
    };

    let (variables, actions) = {
        let spec = lock(&tool.spec);
        let vars: Vec<String> = spec
            .variables
            .iter()
            .map(|&vid| tool.sema.name(vid).to_string())
            .collect();
        let mut acts: Vec<String> = spec
            .actions
            .iter()
            .filter_map(|a| tla_intern::text_of(a.name).map(|t| t.to_string()))
            .collect();
        acts.sort();
        acts.dedup();
        (vars, acts)
    };
    let mut domain_concepts = BTreeMap::new();
    for dir in &directives {
        if let Directive::Domain {
            target, concept, ..
        } = dir
        {
            domain_concepts.insert(target.clone(), concept.clone());
        }
    }
    let json = render_trace_map_init_json(&variables, &actions, &domain_concepts);
    if out_path == "-" {
        print!("{json}");
        return 0;
    }
    if let Err(err) = fs::write(out_path, &json) {
        return emit_err("IO_ERROR", 2, &format!("Cannot write {out_path}: {err}"));
    }
    print!("{json}");
    0
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn validate_trace_batch_in_process(
    tla_path: &Path,
    cfg_override: Option<&Path>,
    map_spec: Option<&TraceMapSpec>,
    traces: &[ParsedTrace],
    ext_enabled: bool,
    fp_index: usize,
    seed: i64,
    library_dirs: &[std::path::PathBuf],
) -> Result<Vec<BatchTraceResult>, ToolBuildErr> {
    let (tool, root_name, directives) = build_tool(
        tla_path,
        cfg_override,
        ext_enabled,
        fp_index,
        seed,
        library_dirs,
    )?;
    let spec_vars: Vec<String> = {
        let spec = lock(&tool.spec);
        spec.variables
            .iter()
            .map(|&vid| tool.sema.name(vid).to_string())
            .collect()
    };
    let domain_drift = detect_map_domain_drift(&directives, map_spec);
    let val_cfg = TraceValidateConfig {
        max_frontier: map_spec
            .and_then(|m| m.max_frontier)
            .unwrap_or(DEFAULT_MAX_FRONTIER),
        max_silent_depth: map_spec.and_then(|m| m.max_silent_depth).unwrap_or(0),
        dropped_fields: map_spec
            .map(|m| m.dropped_fields.clone())
            .unwrap_or_default(),
        ..TraceValidateConfig::default()
    };
    let map_sha256 = map_spec.map(|m| m.sha256.clone());

    let mut out = Vec::with_capacity(traces.len());
    for parsed in traces {
        let events = convert_trace_records(parsed, map_spec, &spec_vars)
            .map_err(|msg| ("TRACE_PARSE_ERROR", 2, msg))?;
        let report = validate_trace(&tool, &events, &val_cfg)
            .map_err(|msg| ("TRACE_CHECK_ERROR", 2, msg))?;
        out.push(BatchTraceResult {
            module: root_name.clone(),
            format: parsed.format,
            trace_sha256: parsed.sha256.clone(),
            map_sha256: map_sha256.clone(),
            domain_drift: domain_drift.clone(),
            report,
        });
    }
    Ok(out)
}

fn build_tool(
    tla_path: &Path,
    cfg_override: Option<&Path>,
    ext_enabled: bool,
    fp_index: usize,
    seed: i64,
    library_dirs: &[std::path::PathBuf],
) -> Result<BuiltTool, ToolBuildErr> {
    let root_name = tla_path.file_stem().map_or_else(
        || tla_path.display().to_string(),
        |s| s.to_string_lossy().into_owned(),
    );
    if !tla_path.is_file() {
        return Err((
            "SYNTAX_OR_SEMA_ERROR",
            150,
            format!("Cannot find TLA+ module file {}.", tla_path.display()),
        ));
    }
    let spec_dir = absolute_parent(tla_path);
    let cfg_str = cfg_override.map(|p| p.display().to_string());
    let config_text = match resolve_cfg(tla_path, &root_name, cfg_str.as_deref()) {
        CfgResolution::MissingExplicit { display, .. } => {
            return Err((
                "CONFIG_ERROR",
                151,
                format!("Configuration file not found: {display}."),
            ));
        }
        CfgResolution::Present { path, display } => fs::read_to_string(&path)
            .map_err(|err| ("CONFIG_ERROR", 151, format!("Cannot read {display}: {err}")))?,
        CfgResolution::None => {
            return Err((
                "CONFIG_ERROR",
                151,
                "--tlcrs-trace-validate requires a .cfg file with INIT/NEXT or SPECIFICATION."
                    .to_string(),
            ));
        }
    };

    let root_src = fs::read_to_string(tla_path).ok();
    let directives = if ext_enabled {
        root_src
            .as_deref()
            .filter(|s| s.contains('@'))
            .map(|s| parse_directives_if_ext(s, true).directives)
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let fp64 = Fp64::from_index(fp_index).unwrap_or_else(|| Fp64::from_index(0).expect("fp0"));
    tla_eval::modules::set_random_seed(seed);
    let source = SpecSource {
        spec_dir,
        root_name: root_name.clone(),
        config_text,
        standard_modules: Some(standard_modules_location()),
    };

    let alone = tla_intern::exclusive();
    if alone.is_outermost() {
        tla_intern::reset();
    }

    let _quiet = QuietGuard::enter();
    let mut hook_err: Option<String> = None;
    let built = catch_unwind(AssertUnwindSafe(|| {
        tla_eval::spec::construct_with_ext_libs_and_hook(
            &source,
            library_dirs,
            fp64,
            ext_enabled,
            |sema, root_mod, cfg, _has_pcal| {
                if ext_enabled {
                    if let Some(src) = root_src.as_deref() {
                        if let Err(err) = check_directives(src, sema, root_mod, cfg) {
                            hook_err = Some(err.clone());
                            return Err(err);
                        }
                    }
                }
                Ok(())
            },
        )
    }));

    match built {
        Ok(Ok(tool)) => Ok((tool, root_name, directives)),
        Ok(Err(ConstructError::Config(err))) => Err(("CONFIG_ERROR", 151, err.message)),
        Ok(Err(ConstructError::Value(err))) => {
            let msg = hook_err.unwrap_or_else(|| err.message.clone());
            Err(("DIRECTIVE_OR_SEMA_ERROR", 150, msg))
        }
        Ok(Err(ConstructError::Java { message, .. })) => {
            Err(("SYNTAX_OR_SEMA_ERROR", 150, message))
        }
        Ok(Err(ConstructError::Defect(msg))) => Err(("DEFECT", 3, msg)),
        Err(_) => Err((
            "DEFECT",
            3,
            "Panic while loading specification.".to_string(),
        )),
    }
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

fn convert_trace_records(
    parsed: &ParsedTrace,
    map: Option<&TraceMapSpec>,
    spec_vars: &[String],
) -> Result<Vec<TraceEvent>, String> {
    let mut events = Vec::with_capacity(parsed.records.len());
    let dropped: BTreeSet<&str> = map
        .map(|m| m.dropped_fields.iter().map(String::as_str).collect())
        .unwrap_or_default();

    for (idx, rec) in parsed.records.iter().enumerate() {
        if parsed.format == TraceInputFormat::NativeTlcrsV1 {
            let seq = find_field(&rec.fields, "step")
                .or_else(|| find_field(&rec.fields, "index"))
                .and_then(TraceJsonVal::as_i128);
            let raw_action = find_field(&rec.fields, "action").and_then(TraceJsonVal::as_str);
            let action = match raw_action {
                Some(a)
                    if idx == 0 && (a == "<Init>" || a == "Init" || a == "Initial predicate") =>
                {
                    None
                }
                Some(a) => Some(a.to_string()),
                None => None,
            };
            let bindings =
                if let Some(TraceJsonVal::Obj(state_fields)) = find_field(&rec.fields, "state") {
                    state_fields
                        .iter()
                        .filter(|(k, _)| !dropped.contains(k.as_str()))
                        .map(|(k, v)| (k.clone(), json_to_trace_val(v)))
                        .collect()
                } else {
                    let mut merged: BTreeMap<String, TraceValue> = BTreeMap::new();
                    if let Some(TraceJsonVal::Obj(before)) = find_field(&rec.fields, "before") {
                        for (k, v) in before {
                            if !dropped.contains(k.as_str()) {
                                merged.insert(k.clone(), json_to_trace_val(v));
                            }
                        }
                    }
                    if let Some(TraceJsonVal::Obj(changes)) = find_field(&rec.fields, "changes") {
                        for (k, v) in changes {
                            if !dropped.contains(k.as_str()) {
                                merged.insert(k.clone(), json_to_trace_val(v));
                            }
                        }
                    }
                    if merged.is_empty() {
                        return Err(format!(
                            "tlcrs.trace.v1 step {} missing 'state' or 'changes' object",
                            idx + 1
                        ));
                    }
                    merged.into_iter().collect()
                };
            events.push(TraceEvent {
                line: rec.line,
                seq,
                action,
                bindings,
            });
            continue;
        }

        let action_key = map
            .and_then(|m| m.action_field.as_deref())
            .unwrap_or("action");
        let seq_key = map.and_then(|m| m.seq_field.as_deref()).unwrap_or("seq");
        let seq = find_field(&rec.fields, seq_key).and_then(TraceJsonVal::as_i128);
        let raw_action = find_field(&rec.fields, action_key).and_then(TraceJsonVal::as_str);
        let action = raw_action.and_then(|a| {
            let mapped = map
                .and_then(|m| m.actions.get(a).map(String::as_str))
                .unwrap_or(a);
            if idx == 0 && (mapped == "<Init>" || mapped == "Init") {
                None
            } else {
                Some(mapped.to_string())
            }
        });

        let mut bindings = Vec::new();
        for (k, v) in &rec.fields {
            if k == action_key || k == seq_key || dropped.contains(k.as_str()) {
                continue;
            }
            let target = if let Some(m) = map {
                if let Some(var_name) = m.variables.get(k) {
                    var_name.as_str()
                } else if spec_vars.iter().any(|sv| sv == k) {
                    k.as_str()
                } else {
                    continue;
                }
            } else if spec_vars.iter().any(|sv| sv == k) {
                k.as_str()
            } else {
                continue;
            };
            bindings.push((target.to_string(), json_to_trace_val(v)));
        }
        events.push(TraceEvent {
            line: rec.line,
            seq,
            action,
            bindings,
        });
    }
    Ok(events)
}

fn find_field<'a>(fields: &'a [(String, TraceJsonVal)], key: &str) -> Option<&'a TraceJsonVal> {
    fields.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

fn json_to_trace_val(val: &TraceJsonVal) -> TraceValue {
    match val {
        TraceJsonVal::Null => TraceValue::Null,
        TraceJsonVal::Bool(b) => TraceValue::Bool(*b),
        TraceJsonVal::Int(n) => TraceValue::Int(*n),
        TraceJsonVal::Rational { num, den } => TraceValue::Rational {
            num: *num,
            den: *den,
        },
        TraceJsonVal::Str(s) => TraceValue::Str(s.clone()),
        TraceJsonVal::Arr(items) => TraceValue::Seq(items.iter().map(json_to_trace_val).collect()),
        TraceJsonVal::Obj(entries) => TraceValue::Record(
            entries
                .iter()
                .map(|(k, v)| (k.clone(), json_to_trace_val(v)))
                .collect(),
        ),
    }
}

fn emit_err(code: &str, exit: i32, message: &str) -> i32 {
    print!("{}", render_trace_error_json(code, exit, message));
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
