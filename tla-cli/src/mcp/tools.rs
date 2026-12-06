use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;

use crate::llm::json::json_escape;
use crate::mcp::exec::{
    exec_sync, make_tmp_dir, parse_max_memory, parse_max_time, parse_workers, poll_child_run_id,
    resolve_checked_path, resolve_mcp_home, self_exe, snapshot_run_ids, validate_run_id, AsyncSlot,
    ToolError,
};
use crate::mcp::jsonrpc::{parse_json, JVal};

pub fn tools_list_json() -> &'static str {
    concat!(
        "{\"tools\":[",
        "{\"name\":\"tlcrs_sany_check\",",
        "\"description\":\"Validate TLA+ module and .cfg syntax and semantics in milliseconds without JVM (proof=no).\",",
        "\"inputSchema\":{\"type\":\"object\",\"properties\":{",
        "\"spec\":{\"type\":\"string\",\"description\":\"Path to <Spec>.tla\"},",
        "\"config\":{\"type\":\"string\",\"description\":\"Optional path to <Cfg>.cfg\"}",
        "},\"required\":[\"spec\"]}},",
        "{\"name\":\"tlcrs_pcal_translate\",",
        "\"description\":\"Translate PlusCal (--algorithm) to TLA+ or check CRC-32 drift without JVM.\",",
        "\"inputSchema\":{\"type\":\"object\",\"properties\":{",
        "\"spec\":{\"type\":\"string\",\"description\":\"Path to <Spec>.tla\"},",
        "\"check_only\":{\"type\":\"boolean\",\"description\":\"Check translation checksum without modifying disk\"}",
        "},\"required\":[\"spec\"]}},",
        "{\"name\":\"tlcrs_check_run\",",
        "\"description\":\"Run bounded TLC model checking returning ASD-STE100 5W2H and tlcrs.trace.v1 JSON.\",",
        "\"inputSchema\":{\"type\":\"object\",\"properties\":{",
        "\"spec\":{\"type\":\"string\",\"description\":\"Path to <Spec>.tla\"},",
        "\"config\":{\"type\":\"string\",\"description\":\"Optional path to <Cfg>.cfg\"},",
        "\"translate_pcal\":{\"type\":\"boolean\",\"description\":\"Translate PlusCal before checking\"},",
        "\"workers\":{\"type\":\"integer\",\"description\":\"Worker count (1..64, default 1)\"},",
        "\"max_time\":{\"type\":\"string\",\"description\":\"Wall-clock limit (default 60s, max 300s sync / 24h async)\"},",
        "\"max_memory\":{\"type\":\"string\",\"description\":\"Memory limit (e.g. 2GiB)\"},",
        "\"coverage\":{\"type\":\"boolean\",\"description\":\"Enable dead-action vacuity detection (default true)\"},",
        "\"recover_from\":{\"type\":\"string\",\"description\":\"Checkpoint directory for lossless resume\"},",
        "\"async_run\":{\"type\":\"boolean\",\"description\":\"Launch in background and return run_id for tlcrs_runs_query\"},",
        "\"home\":{\"type\":\"string\",\"description\":\"Optional absolute --tlcrs-home directory\"}",
        "},\"required\":[\"spec\"]}},",
        "{\"name\":\"tlcrs_runs_query\",",
        "\"description\":\"Query 250ms live 5W2H telemetry and DECISION (KEEP|PAUSE|STOP|STOP_OR_PAUSE) for an active or saved run.\",",
        "\"inputSchema\":{\"type\":\"object\",\"properties\":{",
        "\"run_id\":{\"type\":\"string\",\"description\":\"Optional run ID\"},",
        "\"home\":{\"type\":\"string\",\"description\":\"Optional absolute --tlcrs-home directory\"}",
        "}}},",
        "{\"name\":\"tlcrs_runs_control\",",
        "\"description\":\"Send cooperative pause (atomic checkpoint) or stop, or list runs.\",",
        "\"inputSchema\":{\"type\":\"object\",\"properties\":{",
        "\"action\":{\"type\":\"string\",\"description\":\"pause, stop, or list\"},",
        "\"run_id\":{\"type\":\"string\",\"description\":\"Optional run ID\"},",
        "\"home\":{\"type\":\"string\",\"description\":\"Optional absolute --tlcrs-home directory\"}",
        "},\"required\":[\"action\"]}}",
        "]}"
    )
}

pub fn call_tool(name: &str, args: Option<&JVal>) -> Result<(String, bool), ToolError> {
    let empty = JVal::Obj(Vec::new());
    let args = match args {
        None | Some(JVal::Null) => &empty,
        Some(obj) if obj.is_object() => obj,
        Some(_) => {
            return Err(ToolError::InvalidParams(
                "tools/call 'arguments' must be a JSON object".to_string(),
            ))
        }
    };
    match name {
        "tlcrs_sany_check" => run_sany(args),
        "tlcrs_pcal_translate" => run_pcal(args),
        "tlcrs_check_run" => run_check(args),
        "tlcrs_runs_query" => run_query(args),
        "tlcrs_runs_control" => run_control(args),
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

fn run_sany(args: &JVal) -> Result<(String, bool), ToolError> {
    let spec_abs = resolve_checked_path(req_str(args, "spec")?, "spec")?;
    let mut cmd_args = vec!["--tlcrs-sany".to_string(), "--tlcrs-llm=stdout".to_string()];
    if let Some(cfg_raw) = opt_str(args, "config") {
        let cfg_abs = resolve_checked_path(cfg_raw, "config")?;
        cmd_args.push("-config".to_string());
        cmd_args.push(cfg_abs.display().to_string());
    }
    cmd_args.push(spec_abs.display().to_string());
    let (code, stdout, stderr) = exec_sync(&cmd_args, None)?;
    let body = format!(
        "{{\"tool\":\"tlcrs_sany_check\",\"exit\":{code},\"ok\":{},\"report_5w2h\":\"{}\",\"stderr\":\"{}\"}}",
        if code == 0 { "true" } else { "false" },
        json_escape(stdout.trim_end()),
        json_escape(stderr.trim_end())
    );
    Ok((body, code != 0))
}

fn run_pcal(args: &JVal) -> Result<(String, bool), ToolError> {
    let spec_abs = resolve_checked_path(req_str(args, "spec")?, "spec")?;
    let check_only = args
        .get("check_only")
        .and_then(JVal::as_bool)
        .unwrap_or(false);
    let mut cmd_args = vec!["--tlcrs-pcal".to_string(), "--tlcrs-llm=stdout".to_string()];
    if check_only {
        cmd_args.push("--check".to_string());
    }
    cmd_args.push(spec_abs.display().to_string());
    let (code, stdout, stderr) = exec_sync(&cmd_args, None)?;
    let body = format!(
        "{{\"tool\":\"tlcrs_pcal_translate\",\"exit\":{code},\"ok\":{},\"report_5w2h\":\"{}\",\"stderr\":\"{}\"}}",
        if code == 0 { "true" } else { "false" },
        json_escape(stdout.trim_end()),
        json_escape(stderr.trim_end())
    );
    Ok((body, code != 0))
}

fn run_check(args: &JVal) -> Result<(String, bool), ToolError> {
    let spec_abs = resolve_checked_path(req_str(args, "spec")?, "spec")?;
    let cfg_abs = match opt_str(args, "config") {
        Some(c) => Some(resolve_checked_path(c, "config")?),
        None => None,
    };
    let rec_abs = match opt_str(args, "recover_from") {
        Some(r) => Some(resolve_checked_path(r, "recover_from")?),
        None => None,
    };
    let async_run = args
        .get("async_run")
        .and_then(JVal::as_bool)
        .unwrap_or(false);
    let translate_pcal = args
        .get("translate_pcal")
        .and_then(JVal::as_bool)
        .unwrap_or(false);
    let coverage = args.get("coverage").and_then(JVal::as_bool).unwrap_or(true);
    let workers = parse_workers(args)?;
    let max_time = parse_max_time(args, async_run)?;
    let max_mem = match opt_str(args, "max_memory") {
        Some(m) => Some(parse_max_memory(m)?),
        None => None,
    };

    if async_run {
        return spawn_async_check(
            args,
            &spec_abs,
            cfg_abs.as_deref(),
            rec_abs.as_deref(),
            translate_pcal,
            coverage,
            workers,
            max_time,
            max_mem,
        );
    }

    let explicit_home = match opt_str(args, "home") {
        Some(h) => Some(resolve_mcp_home(Some(h))?),
        None => None,
    };
    let tmp_dir = make_tmp_dir("check")?;
    let tsv_path = tmp_dir.join("report.tsv");
    let json_path = tmp_dir.join("trace.json");

    let mut cmd_args = vec![
        format!("--tlcrs-llm={}", tsv_path.display()),
        format!("--tlcrs-trace-json={}", json_path.display()),
        "--tlcrs-max-time".to_string(),
        max_time.to_string(),
        "-workers".to_string(),
        workers.to_string(),
    ];
    if let Some(home) = &explicit_home {
        cmd_args.push("--tlcrs-history".to_string());
        cmd_args.push("--tlcrs-home".to_string());
        cmd_args.push(home.display().to_string());
    }
    if let Some(mem) = max_mem {
        cmd_args.push("--tlcrs-max-memory".to_string());
        cmd_args.push(mem.to_string());
    }
    if translate_pcal {
        cmd_args.push("--tlcrs-translate".to_string());
    }
    if coverage && rec_abs.is_none() {
        cmd_args.push("-coverage".to_string());
        cmd_args.push("1".to_string());
    }
    if let Some(rec) = &rec_abs {
        cmd_args.push("-recover".to_string());
        cmd_args.push(rec.display().to_string());
    }
    if let Some(cfg) = &cfg_abs {
        cmd_args.push("-config".to_string());
        cmd_args.push(cfg.display().to_string());
    }
    cmd_args.push(spec_abs.display().to_string());

    let res = exec_sync(&cmd_args, Some(&tmp_dir));
    let tsv = fs::read_to_string(&tsv_path).unwrap_or_default();
    let trace_raw = fs::read_to_string(&json_path).unwrap_or_default();
    let _ = fs::remove_dir_all(&tmp_dir);

    let (code, _, stderr) = res?;
    let (trace_embed, trace_says_proof) = validate_trace_json(&trace_raw);
    let tsv_says_proof = tsv
        .lines()
        .next()
        .is_some_and(|first| first.starts_with("WHAT\tVALID_EXHAUSTIVE\texit=0\tproof=yes\t"));
    let proof = code == 0 && tsv_says_proof && trace_says_proof;
    let is_fatal_err = !matches!(code, 0 | 4 | 10..=15 | 75..=77);
    let body = format!(
        "{{\"tool\":\"tlcrs_check_run\",\"exit\":{code},\"proof\":{},\"report_5w2h\":\"{}\",\"trace\":{trace_embed},\"stderr\":\"{}\"}}",
        if proof { "true" } else { "false" },
        json_escape(tsv.trim_end()),
        json_escape(stderr.trim_end())
    );
    Ok((body, is_fatal_err))
}

fn validate_trace_json(raw: &str) -> (&str, bool) {
    let trimmed = raw.trim();
    let Ok(doc) = parse_json(trimmed) else {
        return ("null", false);
    };
    if !doc.is_object() || doc.get("schema").and_then(JVal::as_str) != Some("tlcrs.trace.v1") {
        return ("null", false);
    }
    let is_proof = doc.get("proof") == Some(&JVal::Bool(true))
        && doc.get("exit").and_then(JVal::as_i64) == Some(0)
        && doc.get("verdict").and_then(JVal::as_str) == Some("VALID_EXHAUSTIVE");
    (trimmed, is_proof)
}

#[allow(clippy::too_many_arguments)]
fn spawn_async_check(
    args: &JVal,
    spec_abs: &Path,
    cfg_abs: Option<&Path>,
    rec_abs: Option<&Path>,
    translate_pcal: bool,
    coverage: bool,
    workers: i64,
    max_time: &str,
    max_mem: Option<&str>,
) -> Result<(String, bool), ToolError> {
    let slot = AsyncSlot::acquire()?;
    let exe = self_exe()?;
    let home = resolve_mcp_home(opt_str(args, "home"))?;
    let before = snapshot_run_ids(&home);

    let mut cmd = Command::new(exe);
    cmd.current_dir(&home);
    cmd.args([
        "--tlcrs-history",
        "--tlcrs-home",
        &home.display().to_string(),
        "--tlcrs-max-time",
        max_time,
        "-workers",
        &workers.to_string(),
    ]);
    if let Some(mem) = max_mem {
        cmd.args(["--tlcrs-max-memory", mem]);
    }
    if translate_pcal {
        cmd.arg("--tlcrs-translate");
    }
    if coverage && rec_abs.is_none() {
        cmd.args(["-coverage", "1"]);
    }
    if let Some(rec) = rec_abs {
        cmd.arg("-recover").arg(rec);
    }
    if let Some(cfg) = cfg_abs {
        cmd.arg("-config").arg(cfg);
    }
    cmd.arg(spec_abs);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    let mut child = cmd
        .spawn()
        .map_err(|e| ToolError::Internal(format!("spawn failed: {e}")))?;
    let pid = child.id();
    thread::spawn(move || {
        let _keep_slot = slot;
        let _ = child.wait();
    });

    let run_id = poll_child_run_id(&home, pid, &before);
    let body = format!(
        "{{\"tool\":\"tlcrs_check_run\",\"status\":\"running\",\"pid\":{pid},\"run_id\":\"{}\",\"home\":\"{}\",\"next\":\"Poll tlcrs_runs_query to inspect live DECISION.\"}}",
        json_escape(&run_id),
        json_escape(&home.display().to_string())
    );
    Ok((body, false))
}

fn run_query(args: &JVal) -> Result<(String, bool), ToolError> {
    let home = resolve_mcp_home(opt_str(args, "home"))?;
    let mut cmd_args = vec!["--tlcrs-runs".to_string(), "query".to_string()];
    if let Some(raw_id) = opt_str(args, "run_id") {
        cmd_args.push(validate_run_id(raw_id)?.to_string());
    }
    cmd_args.push("--tlcrs-home".to_string());
    cmd_args.push(home.display().to_string());
    let (code, stdout, stderr) = exec_sync(&cmd_args, None)?;
    let decision = extract_decision(&stdout).unwrap_or("-");
    let body = format!(
        "{{\"tool\":\"tlcrs_runs_query\",\"exit\":{code},\"decision\":\"{}\",\"report_5w2h\":\"{}\",\"stderr\":\"{}\"}}",
        json_escape(decision),
        json_escape(stdout.trim_end()),
        json_escape(stderr.trim_end())
    );
    Ok((body, code != 0))
}

fn run_control(args: &JVal) -> Result<(String, bool), ToolError> {
    let action = req_str(args, "action")?;
    if !matches!(action, "pause" | "stop" | "list") {
        return Err(ToolError::InvalidParams(
            "action must be 'pause', 'stop', or 'list'".to_string(),
        ));
    }
    let home = resolve_mcp_home(opt_str(args, "home"))?;
    let mut cmd_args = vec!["--tlcrs-runs".to_string(), action.to_string()];
    if action != "list" {
        if let Some(raw_id) = opt_str(args, "run_id") {
            cmd_args.push(validate_run_id(raw_id)?.to_string());
        }
    }
    cmd_args.push("--tlcrs-home".to_string());
    cmd_args.push(home.display().to_string());
    let (code, stdout, stderr) = exec_sync(&cmd_args, None)?;
    let body = format!(
        "{{\"tool\":\"tlcrs_runs_control\",\"action\":\"{}\",\"exit\":{code},\"output\":\"{}\",\"stderr\":\"{}\"}}",
        json_escape(action),
        json_escape(stdout.trim_end()),
        json_escape(stderr.trim_end())
    );
    Ok((body, code != 0))
}

fn extract_decision(tsv: &str) -> Option<&str> {
    for line in tsv.lines() {
        if !line.starts_with("HOW\t") {
            continue;
        }
        if let Some((_, rest)) = line.split_once("DECISION=") {
            let tok = rest.split_whitespace().next().unwrap_or("");
            if !tok.is_empty() {
                return Some(tok);
            }
        }
    }
    None
}
