use std::thread;

use crate::llm::json::json_escape;
use crate::mcp::jsonrpc::JVal;
use crate::mcp::policy::{
    resolve_checked_path, resolve_trace_input_paths, verify_regular_spec_inputs, McpPolicy,
    ToolError,
};
use crate::trace_json::{
    parse_trace_jsonl_bytes, parse_trace_jsonl_file, ParsedTrace, TraceParseLimits,
};
use crate::trace_map::{parse_trace_map_file, TraceMapSpec};
use crate::trace_validate_cmd::{
    exit_code_for, render_trace_validate_json, validate_trace_batch_in_process,
};

const MAX_BATCH_TRACES: usize = 256;
const WORKER_STACK_BYTES: usize = 16 * 1024 * 1024;

pub(crate) fn run_trace_validate_tool(
    args: &JVal,
    policy: &McpPolicy,
) -> Result<(String, bool), ToolError> {
    let (spec_abs, cfg_abs) = resolve_spec_cfg(args, policy)?;
    let map_raw = opt_str(args, "trace_map");
    let map_spec = match map_raw {
        Some(raw) => {
            let (_, Some(mp)) = resolve_trace_input_paths(
                opt_str(args, "trace").unwrap_or(raw),
                Some(raw),
                policy,
            )?
            else {
                return Err(ToolError::InvalidParams(
                    "missing trace_map path".to_string(),
                ));
            };
            Some(
                parse_trace_map_file(&mp, TraceParseLimits::default())
                    .map_err(|e| ToolError::InvalidParams(e.to_string()))?,
            )
        }
        None => None,
    };

    let parsed = load_single_trace(args, policy)?;
    let ext_enabled = args.get("ext").and_then(JVal::as_bool).unwrap_or(true);
    let results = exec_batch_worker(spec_abs, cfg_abs, map_spec, vec![parsed], ext_enabled)?;
    let item = &results[0];
    let code = exit_code_for(item.report.verdict);
    let payload = render_trace_validate_json(
        &item.module,
        item.format,
        &item.trace_sha256,
        item.map_sha256.as_deref(),
        &item.domain_drift,
        &item.report,
    );
    let body = format!(
        "{{\"tool\":\"tlcrs_trace_validate\",\"exit\":{code},\"ok\":{},\"result\":{}}}",
        code == 0,
        payload.trim()
    );
    Ok((body, false))
}

pub(crate) fn run_trace_validate_batch_tool(
    args: &JVal,
    policy: &McpPolicy,
) -> Result<(String, bool), ToolError> {
    let (spec_abs, cfg_abs) = resolve_spec_cfg(args, policy)?;
    let map_spec = match opt_str(args, "trace_map") {
        Some(raw) => {
            let mp = resolve_checked_path(raw, "trace_map", policy)?;
            crate::mcp::policy::verify_regular_trace_inputs(&spec_abs, Some(&mp), policy)?;
            Some(
                parse_trace_map_file(&mp, TraceParseLimits::default())
                    .map_err(|e| ToolError::InvalidParams(e.to_string()))?,
            )
        }
        None => None,
    };
    let Some(JVal::Arr(entries)) = args.get("traces") else {
        return Err(ToolError::InvalidParams(
            "missing required array argument 'traces'".to_string(),
        ));
    };
    if entries.is_empty() || entries.len() > MAX_BATCH_TRACES {
        return Err(ToolError::InvalidParams(format!(
            "argument 'traces' must contain 1..={MAX_BATCH_TRACES} entries"
        )));
    }
    let mut parsed_list = Vec::with_capacity(entries.len());
    for entry in entries {
        if let Some(path_str) = entry.as_str() {
            let (trace_abs, _) = resolve_trace_input_paths(path_str, None, policy)?;
            let parsed = parse_trace_jsonl_file(&trace_abs, TraceParseLimits::default())
                .map_err(|e| ToolError::InvalidParams(e.to_string()))?;
            parsed_list.push(parsed);
        } else if entry.is_object() {
            parsed_list.push(load_single_trace(entry, policy)?);
        } else {
            return Err(ToolError::InvalidParams(
                "each entry in 'traces' must be a file path string or object with 'trace'/'trace_jsonl'"
                    .to_string(),
            ));
        }
    }

    let ext_enabled = args.get("ext").and_then(JVal::as_bool).unwrap_or(true);
    let results = exec_batch_worker(spec_abs, cfg_abs, map_spec, parsed_list, ext_enabled)?;
    let mut all_ok = true;
    let mut items_json = String::new();
    for (idx, item) in results.iter().enumerate() {
        if idx > 0 {
            items_json.push(',');
        }
        let code = exit_code_for(item.report.verdict);
        if code != 0 {
            all_ok = false;
        }
        let payload = render_trace_validate_json(
            &item.module,
            item.format,
            &item.trace_sha256,
            item.map_sha256.as_deref(),
            &item.domain_drift,
            &item.report,
        );
        items_json.push_str(payload.trim());
    }
    let body = format!(
        "{{\"tool\":\"tlcrs_trace_validate_batch\",\"count\":{},\"all_ok\":{all_ok},\"results\":[{items_json}]}}",
        results.len()
    );
    Ok((body, false))
}

fn load_single_trace(args: &JVal, policy: &McpPolicy) -> Result<ParsedTrace, ToolError> {
    if let Some(inline) = opt_str(args, "trace_jsonl") {
        if opt_str(args, "trace").is_some() {
            return Err(ToolError::InvalidParams(
                "provide either 'trace' or 'trace_jsonl', not both".to_string(),
            ));
        }
        return parse_trace_jsonl_bytes(inline.as_bytes(), TraceParseLimits::default())
            .map_err(|e| ToolError::InvalidParams(e.to_string()));
    }
    let trace_raw = opt_str(args, "trace").ok_or_else(|| {
        ToolError::InvalidParams(
            "missing required trace input ('trace' file path or 'trace_jsonl' string)".to_string(),
        )
    })?;
    let (trace_abs, _) = resolve_trace_input_paths(trace_raw, None, policy)?;
    parse_trace_jsonl_file(&trace_abs, TraceParseLimits::default())
        .map_err(|e| ToolError::InvalidParams(e.to_string()))
}

fn exec_batch_worker(
    spec_abs: std::path::PathBuf,
    cfg_abs: Option<std::path::PathBuf>,
    map_spec: Option<TraceMapSpec>,
    traces: Vec<ParsedTrace>,
    ext_enabled: bool,
) -> Result<Vec<crate::trace_validate_cmd::BatchTraceResult>, ToolError> {
    let handle = thread::Builder::new()
        .name("tlcrs-trace-batch".to_string())
        .stack_size(WORKER_STACK_BYTES)
        .spawn(move || {
            validate_trace_batch_in_process(
                &spec_abs,
                cfg_abs.as_deref(),
                map_spec.as_ref(),
                &traces,
                ext_enabled,
                0,
                0,
                &[],
            )
        })
        .map_err(|e| ToolError::Internal(format!("cannot spawn trace worker: {e}")))?;

    match handle.join() {
        Ok(Ok(res)) => Ok(res),
        Ok(Err((code, exit, msg))) => Err(ToolError::InvalidParams(format!(
            "[{code}] (exit {exit}): {}",
            json_escape(&msg)
        ))),
        Err(_) => Err(ToolError::Internal(
            "trace validation worker panicked".to_string(),
        )),
    }
}

fn resolve_spec_cfg(
    args: &JVal,
    policy: &McpPolicy,
) -> Result<(std::path::PathBuf, Option<std::path::PathBuf>), ToolError> {
    let spec_raw = opt_str(args, "spec").ok_or_else(|| {
        ToolError::InvalidParams("missing required string argument 'spec'".to_string())
    })?;
    let spec_abs = resolve_checked_path(spec_raw, "spec", policy)?;
    let cfg_abs = match opt_str(args, "config") {
        Some(c) => Some(resolve_checked_path(c, "config", policy)?),
        None => None,
    };
    verify_regular_spec_inputs(&spec_abs, cfg_abs.as_deref(), policy)?;
    Ok((spec_abs, cfg_abs))
}

fn opt_str<'a>(args: &'a JVal, key: &str) -> Option<&'a str> {
    args.get(key)
        .and_then(JVal::as_str)
        .filter(|s| !s.trim().is_empty())
}
