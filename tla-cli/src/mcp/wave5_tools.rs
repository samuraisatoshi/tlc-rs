use std::time::Duration;

use crate::llm::json::json_escape;
use crate::mcp::exec::exec_sync;
use crate::mcp::jsonrpc::{parse_json, JVal};
use crate::mcp::policy::{
    parse_max_time, parse_workers_for_load, resolve_checked_path, verify_regular_spec_inputs,
    McpMode, McpPolicy, ToolError,
};
use crate::{
    EXIT_AUDIT_WEAK, EXIT_INDUCTIVE_GAP_UNREACHABLE, EXIT_INDUCTIVE_INCONCLUSIVE,
    EXIT_REFINEMENT_FAILED, EXIT_WITNESS_INCONCLUSIVE, EXIT_WITNESS_UNREACHABLE,
};

const FAST_TIMEOUT: Duration = Duration::from_secs(30);

pub(crate) fn push_check_flags(out: &mut Vec<String>, args: &JVal) -> Result<(), ToolError> {
    if args.get("action_params").and_then(JVal::as_bool) == Some(true) {
        out.push("--tlcrs-action-params".to_string());
    }
    for (k, f) in [
        ("ext", "--tlcrs-ext"),
        ("check_machine_closure", "--tlcrs-check-machine-closure"),
    ] {
        if let Some(v) = args.get(k).and_then(JVal::as_bool) {
            out.push(format!("{f}={}", if v { "on" } else { "off" }));
        }
    }
    if args.get("audit_strict").and_then(JVal::as_bool) == Some(true) {
        out.push("--tlcrs-audit-strict".to_string());
    }
    if let Some(raw) = opt_str(args, "check_vacuity") {
        let lower = raw.trim().to_ascii_lowercase();
        if !matches!(lower.as_str(), "off" | "warn" | "strict") {
            return Err(ToolError::InvalidParams(format!(
                "check_vacuity must be 'off', 'warn', or 'strict' (got '{raw}')"
            )));
        }
        out.push(format!("--tlcrs-check-vacuity={lower}"));
    }
    Ok(())
}

pub(crate) fn dispatch(
    name: &str,
    args: &JVal,
    policy: &McpPolicy,
) -> Result<(String, bool), ToolError> {
    match name {
        "tlcrs_blueprint" => run_blueprint(args, policy),
        "tlcrs_witness" => run_witness(args, policy),
        "tlcrs_check_refinement" => run_refinement(args, policy),
        "tlcrs_inductive_check" => run_inductive(args, policy),
        "tlcrs_symbolic_check" => run_symbolic(args, policy),
        "tlcrs_trace_validate" => crate::mcp::trace_tools::run_trace_validate_tool(args, policy),
        "tlcrs_trace_validate_batch" => {
            crate::mcp::trace_tools::run_trace_validate_batch_tool(args, policy)
        }
        "tlcrs_inductive_gap" => run_inductive_gap(args, policy),
        _ => Err(ToolError::InvalidParams(format!("unknown tool: {name}"))),
    }
}

fn req_str<'a>(args: &'a JVal, key: &str) -> Result<&'a str, ToolError> {
    args.get(key)
        .and_then(JVal::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| {
            ToolError::InvalidParams(format!("missing required string argument '{key}'"))
        })
}

fn opt_str<'a>(args: &'a JVal, key: &str) -> Option<&'a str> {
    args.get(key)
        .and_then(JVal::as_str)
        .filter(|s| !s.trim().is_empty())
}

fn resolve_spec_cfg(
    args: &JVal,
    policy: &McpPolicy,
) -> Result<(std::path::PathBuf, Option<std::path::PathBuf>), ToolError> {
    let spec_abs = resolve_checked_path(req_str(args, "spec")?, "spec", policy)?;
    let cfg_abs = match opt_str(args, "config") {
        Some(c) => Some(resolve_checked_path(c, "config", policy)?),
        None => None,
    };
    verify_regular_spec_inputs(&spec_abs, cfg_abs.as_deref(), policy)?;
    Ok((spec_abs, cfg_abs))
}

fn json_or_null(raw: &str) -> &str {
    let trimmed = raw.trim();
    if trimmed.starts_with('{') && parse_json(trimmed).is_ok() {
        trimmed
    } else {
        "null"
    }
}

fn run_blueprint(args: &JVal, policy: &McpPolicy) -> Result<(String, bool), ToolError> {
    let (spec_abs, cfg_abs) = resolve_spec_cfg(args, policy)?;
    let full = args.get("full").and_then(JVal::as_bool).unwrap_or(false);
    let metrics_only = args
        .get("metrics_only")
        .and_then(JVal::as_bool)
        .unwrap_or(false);
    let mut cmd_args = Vec::new();
    if metrics_only {
        cmd_args.push("--tlcrs-metrics-json".to_string());
    } else if full {
        cmd_args.push("--tlcrs-blueprint-full".to_string());
    } else {
        cmd_args.push("--tlcrs-blueprint-json".to_string());
    }
    if let Some(ext) = args.get("ext").and_then(JVal::as_bool) {
        cmd_args.push(format!("--tlcrs-ext={}", if ext { "on" } else { "off" }));
    }
    if let Some(cfg) = &cfg_abs {
        cmd_args.push("-config".to_string());
        cmd_args.push(cfg.display().to_string());
    }
    cmd_args.push(spec_abs.display().to_string());
    let (code, stdout, stderr) = exec_sync(&cmd_args, policy.root.as_deref(), FAST_TIMEOUT)?;
    let payload = json_or_null(&stdout);
    let body = format!(
        "{{\"tool\":\"tlcrs_blueprint\",\"exit\":{code},\"ok\":{},\"result\":{payload},\"stderr\":\"{}\"}}",
        code == 0,
        json_escape(stderr.trim_end())
    );
    Ok((body, code != 0))
}

fn parse_waypoints(args: &JVal) -> Result<String, ToolError> {
    match args.get("waypoints") {
        Some(JVal::Str(s)) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                return Err(ToolError::InvalidParams(
                    "argument 'waypoints' must not be empty".to_string(),
                ));
            }
            Ok(trimmed.to_string())
        }
        Some(JVal::Arr(items)) => {
            if items.is_empty() || items.len() > 8 {
                return Err(ToolError::InvalidParams(
                    "argument 'waypoints' must contain 1..=8 predicates".to_string(),
                ));
            }
            let mut names = Vec::with_capacity(items.len());
            for item in items {
                let name = item
                    .as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .ok_or_else(|| {
                        ToolError::InvalidParams(
                            "each waypoint in 'waypoints' must be a non-empty string".to_string(),
                        )
                    })?;
                names.push(name);
            }
            Ok(names.join(","))
        }
        _ => Err(ToolError::InvalidParams(
            "missing required argument 'waypoints' (string or array of 1..=8 names)".to_string(),
        )),
    }
}

fn run_witness(args: &JVal, policy: &McpPolicy) -> Result<(String, bool), ToolError> {
    let (spec_abs, cfg_abs) = resolve_spec_cfg(args, policy)?;
    let waypoints = parse_waypoints(args)?;
    let full = args.get("full").and_then(JVal::as_bool).unwrap_or(false);
    let mut cmd_args = vec!["--tlcrs-witness".to_string(), waypoints];
    if full {
        cmd_args.push("--tlcrs-witness-full".to_string());
    }
    if let Some(max_states) = args.get("max_states").and_then(JVal::as_i64) {
        if max_states < 1 {
            return Err(ToolError::InvalidParams(
                "max_states must be >= 1".to_string(),
            ));
        }
        cmd_args.push("--tlcrs-witness-max-states".to_string());
        cmd_args.push(max_states.to_string());
    }
    if let Some(max_depth) = args.get("max_depth").and_then(JVal::as_i64) {
        if max_depth < 0 {
            return Err(ToolError::InvalidParams(
                "max_depth must be >= 0".to_string(),
            ));
        }
        cmd_args.push("-depth".to_string());
        cmd_args.push(max_depth.to_string());
    }
    if let Some(ext) = args.get("ext").and_then(JVal::as_bool) {
        cmd_args.push(format!("--tlcrs-ext={}", if ext { "on" } else { "off" }));
    }
    if let Some(cfg) = &cfg_abs {
        cmd_args.push("-config".to_string());
        cmd_args.push(cfg.display().to_string());
    }
    cmd_args.push(spec_abs.display().to_string());
    let (code, stdout, stderr) = exec_sync(&cmd_args, policy.root.as_deref(), FAST_TIMEOUT)?;
    let payload = json_or_null(&stdout);
    let is_err = code != 0 && code != EXIT_WITNESS_INCONCLUSIVE && code != EXIT_WITNESS_UNREACHABLE;
    let body = format!(
        "{{\"tool\":\"tlcrs_witness\",\"exit\":{code},\"ok\":{},\"result\":{payload},\"stderr\":\"{}\"}}",
        code == 0,
        json_escape(stderr.trim_end())
    );
    Ok((body, is_err))
}

fn run_refinement(args: &JVal, policy: &McpPolicy) -> Result<(String, bool), ToolError> {
    let (spec_abs, cfg_abs) = resolve_spec_cfg(args, policy)?;
    let check_guard = crate::mcp::exec::ActiveCheckGuard::acquire();
    let workers = parse_workers_for_load(args, check_guard.load())?;
    let (max_time, max_secs) = parse_max_time(args, false)?;
    let mut cmd_args = vec![
        "--tlcrs-check-refinement".to_string(),
        "--tlcrs-max-time".to_string(),
        max_time.to_string(),
        "-workers".to_string(),
        workers.to_string(),
    ];
    if let Some(cfg) = &cfg_abs {
        cmd_args.push("-config".to_string());
        cmd_args.push(cfg.display().to_string());
    }
    cmd_args.push(spec_abs.display().to_string());
    let timeout = Duration::from_secs(max_secs.saturating_add(15));
    let (code, stdout, stderr) = exec_sync(&cmd_args, policy.root.as_deref(), timeout)?;
    let payload = json_or_null(&stdout);
    let is_err = code != 0 && code != EXIT_REFINEMENT_FAILED && code != EXIT_AUDIT_WEAK;
    let body = format!(
        "{{\"tool\":\"tlcrs_check_refinement\",\"exit\":{code},\"ok\":{},\"result\":{payload},\"stderr\":\"{}\"}}",
        code == 0,
        json_escape(stderr.trim_end())
    );
    Ok((body, is_err))
}

fn run_inductive(args: &JVal, policy: &McpPolicy) -> Result<(String, bool), ToolError> {
    let smt_opt = opt_str(args, "smt_out");
    let cert_opt = opt_str(args, "proof_cert_out");
    if policy.mode == McpMode::Readonly && (smt_opt.is_some() || cert_opt.is_some()) {
        return Err(ToolError::InvalidParams(
            "inductive file export (smt_out/proof_cert_out) is disabled in readonly MCP mode"
                .to_string(),
        ));
    }
    let (spec_abs, cfg_abs) = resolve_spec_cfg(args, policy)?;
    let mut cmd_args = vec![
        "--tlcrs-inductive".to_string(),
        "--tlcrs-llm=stdout".to_string(),
    ];
    if let Some(smt) = smt_opt {
        let p = resolve_checked_path(smt, "smt_out", policy)?;
        cmd_args.push("--tlcrs-inductive-smt".to_string());
        cmd_args.push(p.display().to_string());
    }
    if let Some(cert) = cert_opt {
        let p = resolve_checked_path(cert, "proof_cert_out", policy)?;
        cmd_args.push("--tlcrs-proof-cert".to_string());
        cmd_args.push(p.display().to_string());
    }
    if let Some(cfg) = &cfg_abs {
        cmd_args.push("-config".to_string());
        cmd_args.push(cfg.display().to_string());
    }
    cmd_args.push(spec_abs.display().to_string());
    let (code, stdout, stderr) = exec_sync(&cmd_args, policy.root.as_deref(), FAST_TIMEOUT)?;
    let is_err = code != 0 && code != EXIT_INDUCTIVE_INCONCLUSIVE;
    let body = format!(
        "{{\"tool\":\"tlcrs_inductive_check\",\"exit\":{code},\"ok\":{},\"report_5w2h\":\"{}\",\"stderr\":\"{}\"}}",
        code == 0,
        json_escape(stdout.trim_end()),
        json_escape(stderr.trim_end())
    );
    Ok((body, is_err))
}

fn run_symbolic(args: &JVal, policy: &McpPolicy) -> Result<(String, bool), ToolError> {
    let (spec_abs, cfg_abs) = resolve_spec_cfg(args, policy)?;
    let mut cmd_args = vec![
        "--tlcrs-engine=symbolic".to_string(),
        "--tlcrs-llm=stdout".to_string(),
    ];
    if let Some(depth) = args.get("max_depth").and_then(JVal::as_i64) {
        if !(1..=64).contains(&depth) {
            return Err(ToolError::InvalidParams(
                "max_depth must be between 1 and 64".to_string(),
            ));
        }
        cmd_args.push("--tlcrs-symbolic-depth".to_string());
        cmd_args.push(depth.to_string());
    }
    if let Some(cfg) = &cfg_abs {
        cmd_args.push("-config".to_string());
        cmd_args.push(cfg.display().to_string());
    }
    cmd_args.push(spec_abs.display().to_string());
    let (code, stdout, stderr) = exec_sync(&cmd_args, policy.root.as_deref(), FAST_TIMEOUT)?;
    let is_err = code != 0 && code != EXIT_INDUCTIVE_INCONCLUSIVE;
    let body = format!(
        "{{\"tool\":\"tlcrs_symbolic_check\",\"exit\":{code},\"ok\":{},\"report_5w2h\":\"{}\",\"stderr\":\"{}\"}}",
        code == 0,
        json_escape(stdout.trim_end()),
        json_escape(stderr.trim_end())
    );
    Ok((body, is_err))
}

fn run_inductive_gap(args: &JVal, policy: &McpPolicy) -> Result<(String, bool), ToolError> {
    let (spec_abs, cfg_abs) = resolve_spec_cfg(args, policy)?;
    let mut cmd_args = vec!["--tlcrs-inductive-gap".to_string()];
    if args.get("full").and_then(JVal::as_bool) == Some(true) {
        cmd_args.push("--tlcrs-inductive-gap-full".to_string());
    }
    if let Some(max_states) = args.get("max_states").and_then(JVal::as_i64) {
        if max_states < 1 {
            return Err(ToolError::InvalidParams(
                "max_states must be >= 1".to_string(),
            ));
        }
        cmd_args.push("--tlcrs-inductive-gap-max-states".to_string());
        cmd_args.push(max_states.to_string());
    }
    if let Some(max_depth) = args.get("max_depth").and_then(JVal::as_i64) {
        if max_depth < 0 {
            return Err(ToolError::InvalidParams(
                "max_depth must be >= 0".to_string(),
            ));
        }
        cmd_args.push("-depth".to_string());
        cmd_args.push(max_depth.to_string());
    }
    if let Some(sym_depth) = args.get("symbolic_depth").and_then(JVal::as_i64) {
        if !(1..=64).contains(&sym_depth) {
            return Err(ToolError::InvalidParams(
                "symbolic_depth must be between 1 and 64".to_string(),
            ));
        }
        cmd_args.push("--tlcrs-symbolic-depth".to_string());
        cmd_args.push(sym_depth.to_string());
    }
    if let Some(ext) = args.get("ext").and_then(JVal::as_bool) {
        cmd_args.push(format!("--tlcrs-ext={}", if ext { "on" } else { "off" }));
    }
    if let Some(cfg) = &cfg_abs {
        cmd_args.push("-config".to_string());
        cmd_args.push(cfg.display().to_string());
    }
    cmd_args.push(spec_abs.display().to_string());
    let (code, stdout, stderr) = exec_sync(&cmd_args, policy.root.as_deref(), FAST_TIMEOUT)?;
    let payload = json_or_null(&stdout);
    let is_err = code != 0
        && code != 12
        && code != EXIT_INDUCTIVE_INCONCLUSIVE
        && code != EXIT_INDUCTIVE_GAP_UNREACHABLE;
    let body = format!(
        "{{\"tool\":\"tlcrs_inductive_gap\",\"exit\":{code},\"ok\":{},\"result\":{payload},\"stderr\":\"{}\"}}",
        code == 0,
        json_escape(stderr.trim_end())
    );
    Ok((body, is_err))
}
