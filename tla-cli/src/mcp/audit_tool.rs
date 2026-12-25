use std::fs;
use std::time::Duration;

use crate::llm::json::json_escape;
use crate::mcp::exec::{exec_sync, make_tmp_guard};
use crate::mcp::jsonrpc::JVal;
use crate::mcp::policy::{resolve_checked_path, verify_regular_spec_inputs, McpPolicy, ToolError};
use crate::EXIT_AUDIT_WEAK;

const AUDIT_TIMEOUT: Duration = Duration::from_secs(15);

pub(crate) fn run_audit(args: &JVal, policy: &McpPolicy) -> Result<(String, bool), ToolError> {
    let spec_str = args
        .get("spec")
        .and_then(JVal::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| {
            ToolError::InvalidParams("missing required string argument 'spec'".to_string())
        })?;
    let cfg_opt = args
        .get("config")
        .and_then(JVal::as_str)
        .filter(|s| !s.trim().is_empty());

    let spec_abs = resolve_checked_path(spec_str, "spec", policy)?;
    let cfg_abs = match cfg_opt {
        Some(c) => Some(resolve_checked_path(c, "config", policy)?),
        None => None,
    };
    verify_regular_spec_inputs(&spec_abs, cfg_abs.as_deref(), policy)?;

    let tmp = make_tmp_guard("audit")?;
    let trace_path = tmp.0.join("audit-trace.json");
    let mut cmd_args = vec![
        "--tlcrs-audit".to_string(),
        "--tlcrs-llm=stdout".to_string(),
        format!("--tlcrs-trace-json={}", trace_path.display()),
    ];
    if let Some(cfg) = &cfg_abs {
        cmd_args.push("-config".to_string());
        cmd_args.push(cfg.display().to_string());
    }
    cmd_args.push(spec_abs.display().to_string());

    let (code, stdout, stderr) = exec_sync(&cmd_args, policy.root.as_deref(), AUDIT_TIMEOUT)?;
    let raw_trace = fs::read_to_string(&trace_path).unwrap_or_else(|_| "{}".to_string());
    let trace_json = raw_trace.trim();
    let trace_json = if trace_json.starts_with('{') && trace_json.ends_with('}') {
        trace_json
    } else {
        "{}"
    };
    let status = match code {
        0 => "AUDIT_PASS",
        EXIT_AUDIT_WEAK => "QUALITY_WEAK",
        _ => "ERROR",
    };
    let is_err = code != 0 && code != EXIT_AUDIT_WEAK;
    let body = format!(
        "{{\"tool\":\"tlcrs_spec_audit\",\"exit\":{code},\"ok\":{},\"status\":\"{status}\",\"report_5w2h\":\"{}\",\"trace_json\":{trace_json},\"stderr\":\"{}\"}}",
        if code == 0 { "true" } else { "false" },
        json_escape(stdout.trim_end()),
        json_escape(stderr.trim_end())
    );
    Ok((body, is_err))
}
