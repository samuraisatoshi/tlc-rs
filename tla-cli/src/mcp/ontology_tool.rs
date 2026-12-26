use std::fs;
use std::time::Duration;

use crate::llm::json::json_escape;
use crate::mcp::exec::{exec_sync, make_tmp_guard};
use crate::mcp::jsonrpc::JVal;
use crate::mcp::policy::{
    resolve_checked_path, verify_regular_spec_inputs, McpMode, McpPolicy, ToolError,
};
use crate::EXIT_ONTOLOGY_GAPS;

const ONTOLOGY_TIMEOUT: Duration = Duration::from_secs(15);

fn opt_str<'a>(args: &'a JVal, key: &str) -> Option<&'a str> {
    args.get(key)
        .and_then(JVal::as_str)
        .filter(|s| !s.trim().is_empty())
}

pub(crate) fn run_ontology(args: &JVal, policy: &McpPolicy) -> Result<(String, bool), ToolError> {
    let spec_str = opt_str(args, "spec").ok_or_else(|| {
        ToolError::InvalidParams("missing required string argument 'spec'".to_string())
    })?;
    let cfg_opt = opt_str(args, "config");
    let turtle_opt = opt_str(args, "turtle_out");
    let lean_opt = opt_str(args, "lean_out");

    if policy.mode == McpMode::Readonly && (turtle_opt.is_some() || lean_opt.is_some()) {
        return Err(ToolError::InvalidParams(
            "ontology file export is disabled in readonly MCP mode; omit turtle_out and lean_out"
                .to_string(),
        ));
    }

    let spec_abs = resolve_checked_path(spec_str, "spec", policy)?;
    let cfg_abs = match cfg_opt {
        Some(c) => Some(resolve_checked_path(c, "config", policy)?),
        None => None,
    };
    let turtle_abs = match turtle_opt {
        Some(t) => Some(resolve_checked_path(t, "turtle_out", policy)?),
        None => None,
    };
    let lean_abs = match lean_opt {
        Some(l) => Some(resolve_checked_path(l, "lean_out", policy)?),
        None => None,
    };
    verify_regular_spec_inputs(&spec_abs, cfg_abs.as_deref(), policy)?;

    let tmp = make_tmp_guard("ontology")?;
    let trace_path = tmp.0.join("ontology-trace.json");
    let mut cmd_args = vec![
        "--tlcrs-ontology".to_string(),
        "--tlcrs-llm=stdout".to_string(),
        format!("--tlcrs-trace-json={}", trace_path.display()),
    ];
    if let Some(t) = &turtle_abs {
        cmd_args.push("--tlcrs-ontology-turtle".to_string());
        cmd_args.push(t.display().to_string());
    }
    if let Some(l) = &lean_abs {
        cmd_args.push("--tlcrs-ontology-lean".to_string());
        cmd_args.push(l.display().to_string());
    }
    if let Some(cfg) = &cfg_abs {
        cmd_args.push("-config".to_string());
        cmd_args.push(cfg.display().to_string());
    }
    cmd_args.push(spec_abs.display().to_string());

    let (code, stdout, stderr) = exec_sync(&cmd_args, policy.root.as_deref(), ONTOLOGY_TIMEOUT)?;
    let raw_trace = fs::read_to_string(&trace_path).unwrap_or_else(|_| "{}".to_string());
    let trace_json = raw_trace.trim();
    let trace_json = if trace_json.starts_with('{') && trace_json.ends_with('}') {
        trace_json
    } else {
        "{}"
    };
    let status = match code {
        0 => "ONTOLOGY_OK",
        EXIT_ONTOLOGY_GAPS => "ONTOLOGY_GAPS",
        _ => "ERROR",
    };
    let is_err = code != 0 && code != EXIT_ONTOLOGY_GAPS;
    let body = format!(
        "{{\"tool\":\"tlcrs_ontology_check\",\"exit\":{code},\"ok\":{},\"proof\":false,\"status\":\"{status}\",\"report_5w2h\":\"{}\",\"trace_json\":{trace_json},\"stderr\":\"{}\"}}",
        if code == 0 { "true" } else { "false" },
        json_escape(stdout.trim_end()),
        json_escape(stderr.trim_end())
    );
    Ok((body, is_err))
}
