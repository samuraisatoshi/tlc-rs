use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use crate::llm::json::json_escape;
use crate::mcp::jsonrpc::JVal;

static MCP_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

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
        "\"workers\":{\"type\":\"integer\",\"description\":\"Worker count (default 1)\"},",
        "\"max_time\":{\"type\":\"string\",\"description\":\"Wall-clock limit (default 60s)\"},",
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

pub fn call_tool(name: &str, args: Option<&JVal>) -> Result<(String, bool), String> {
    let empty = JVal::Obj(Vec::new());
    let args = args.unwrap_or(&empty);
    match name {
        "tlcrs_sany_check" => run_sany(args),
        "tlcrs_pcal_translate" => run_pcal(args),
        "tlcrs_check_run" => run_check(args),
        "tlcrs_runs_query" => run_query(args),
        "tlcrs_runs_control" => run_control(args),
        _ => Err(format!("unknown tool: {name}")),
    }
}

fn self_exe() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| format!("cannot resolve tlc-rs binary: {e}"))
}

fn req_str<'a>(args: &'a JVal, key: &str) -> Result<&'a str, String> {
    args.get(key)
        .and_then(JVal::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| format!("missing required string argument '{key}'"))
}

fn opt_str<'a>(args: &'a JVal, key: &str) -> Option<&'a str> {
    args.get(key)
        .and_then(JVal::as_str)
        .filter(|s| !s.trim().is_empty())
}

fn run_sany(args: &JVal) -> Result<(String, bool), String> {
    let spec = req_str(args, "spec")?;
    let mut cmd_args = vec!["--tlcrs-sany".to_string(), "--tlcrs-llm".to_string()];
    if let Some(cfg) = opt_str(args, "config") {
        cmd_args.push("-config".to_string());
        cmd_args.push(cfg.to_string());
    }
    cmd_args.push(spec.to_string());
    let (code, stdout, stderr) = exec_sync(&cmd_args, None)?;
    let body = format!(
        "{{\"tool\":\"tlcrs_sany_check\",\"exit\":{code},\"ok\":{},\"report_5w2h\":\"{}\",\"stderr\":\"{}\"}}",
        if code == 0 { "true" } else { "false" },
        json_escape(stdout.trim_end()),
        json_escape(stderr.trim_end())
    );
    Ok((body, code != 0))
}

fn run_pcal(args: &JVal) -> Result<(String, bool), String> {
    let spec = req_str(args, "spec")?;
    let check_only = args
        .get("check_only")
        .and_then(JVal::as_bool)
        .unwrap_or(false);
    let mut cmd_args = vec!["--tlcrs-pcal".to_string(), "--tlcrs-llm".to_string()];
    if check_only {
        cmd_args.push("--check".to_string());
    }
    cmd_args.push(spec.to_string());
    let (code, stdout, stderr) = exec_sync(&cmd_args, None)?;
    let body = format!(
        "{{\"tool\":\"tlcrs_pcal_translate\",\"exit\":{code},\"ok\":{},\"report_5w2h\":\"{}\",\"stderr\":\"{}\"}}",
        if code == 0 { "true" } else { "false" },
        json_escape(stdout.trim_end()),
        json_escape(stderr.trim_end())
    );
    Ok((body, code != 0))
}

fn run_check(args: &JVal) -> Result<(String, bool), String> {
    let spec = req_str(args, "spec")?;
    let spec_path = Path::new(spec);
    let cwd = spec_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf);
    let spec_arg = if cwd.is_some() {
        spec_path
            .file_name()
            .map_or_else(|| spec.to_string(), |n| n.to_string_lossy().into_owned())
    } else {
        spec.to_string()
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
    let workers = args
        .get("workers")
        .and_then(JVal::as_i64)
        .unwrap_or(1)
        .max(1);
    let max_time = opt_str(args, "max_time").unwrap_or("60s");

    if async_run {
        return spawn_async_check(
            args,
            cwd.as_deref(),
            &spec_arg,
            translate_pcal,
            coverage,
            workers,
            max_time,
        );
    }

    let tmp_dir = make_tmp_dir();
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
    if let Some(home) = opt_str(args, "home") {
        cmd_args.push("--tlcrs-history".to_string());
        cmd_args.push("--tlcrs-home".to_string());
        cmd_args.push(home.to_string());
    }
    if let Some(mem) = opt_str(args, "max_memory") {
        cmd_args.push("--tlcrs-max-memory".to_string());
        cmd_args.push(mem.to_string());
    }
    if translate_pcal {
        cmd_args.push("--tlcrs-translate".to_string());
    }
    if coverage && opt_str(args, "recover_from").is_none() {
        cmd_args.push("-coverage".to_string());
        cmd_args.push("1".to_string());
    }
    if let Some(rec) = opt_str(args, "recover_from") {
        cmd_args.push("-recover".to_string());
        cmd_args.push(rec.to_string());
    }
    if let Some(cfg) = opt_str(args, "config") {
        cmd_args.push("-config".to_string());
        cmd_args.push(cfg.to_string());
    }
    cmd_args.push(spec_arg);

    let res = exec_sync(&cmd_args, cwd.as_deref());
    let tsv = fs::read_to_string(&tsv_path).unwrap_or_default();
    let trace_raw = fs::read_to_string(&json_path).unwrap_or_else(|_| "null".to_string());
    let _ = fs::remove_dir_all(&tmp_dir);

    let (code, _, stderr) = res?;
    let trace_trimmed = trace_raw.trim();
    let trace_embed = if trace_trimmed.starts_with('{') && trace_trimmed.ends_with('}') {
        trace_trimmed
    } else {
        "null"
    };
    let proof = tsv.contains("\tproof=yes\t");
    let body = format!(
        "{{\"tool\":\"tlcrs_check_run\",\"exit\":{code},\"proof\":{},\"report_5w2h\":\"{}\",\"trace\":{trace_embed},\"stderr\":\"{}\"}}",
        if proof { "true" } else { "false" },
        json_escape(tsv.trim_end()),
        json_escape(stderr.trim_end())
    );
    Ok((body, false))
}

fn spawn_async_check(
    args: &JVal,
    cwd: Option<&Path>,
    spec_arg: &str,
    translate_pcal: bool,
    coverage: bool,
    workers: i64,
    max_time: &str,
) -> Result<(String, bool), String> {
    let exe = self_exe()?;
    let home = match opt_str(args, "home") {
        Some(h) => PathBuf::from(h),
        None => default_mcp_home(),
    };
    fs::create_dir_all(&home).map_err(|e| format!("cannot create home {}: {e}", home.display()))?;
    let before = list_dir_names(&home.join("incoming"));

    let mut cmd = Command::new(exe);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    cmd.args([
        "--tlcrs-history",
        "--tlcrs-home",
        &home.display().to_string(),
        "--tlcrs-max-time",
        max_time,
        "-workers",
        &workers.to_string(),
    ]);
    if let Some(mem) = opt_str(args, "max_memory") {
        cmd.args(["--tlcrs-max-memory", mem]);
    }
    if translate_pcal {
        cmd.arg("--tlcrs-translate");
    }
    if coverage && opt_str(args, "recover_from").is_none() {
        cmd.args(["-coverage", "1"]);
    }
    if let Some(rec) = opt_str(args, "recover_from") {
        cmd.args(["-recover", rec]);
    }
    if let Some(cfg) = opt_str(args, "config") {
        cmd.args(["-config", cfg]);
    }
    cmd.arg(spec_arg);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    let mut child = cmd.spawn().map_err(|e| format!("spawn failed: {e}"))?;
    let pid = child.id();
    thread::spawn(move || {
        let _ = child.wait();
    });

    let mut run_id = String::new();
    for _ in 0..25 {
        for cand in list_dir_names(&home.join("incoming")) {
            if !before.contains(&cand) && !cand.ends_with(".lock") {
                run_id = cand;
                break;
            }
        }
        if !run_id.is_empty() {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    let body = format!(
        "{{\"tool\":\"tlcrs_check_run\",\"status\":\"running\",\"pid\":{pid},\"run_id\":\"{}\",\"home\":\"{}\",\"next\":\"Poll tlcrs_runs_query to inspect live DECISION.\"}}",
        json_escape(&run_id),
        json_escape(&home.display().to_string())
    );
    Ok((body, false))
}

fn run_query(args: &JVal) -> Result<(String, bool), String> {
    let mut cmd_args = vec!["--tlcrs-runs".to_string(), "query".to_string()];
    if let Some(run_id) = opt_str(args, "run_id") {
        cmd_args.push(run_id.to_string());
    }
    if let Some(home) = opt_str(args, "home") {
        cmd_args.push("--tlcrs-home".to_string());
        cmd_args.push(home.to_string());
    }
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

fn run_control(args: &JVal) -> Result<(String, bool), String> {
    let action = req_str(args, "action")?;
    if !matches!(action, "pause" | "stop" | "list") {
        return Err("action must be 'pause', 'stop', or 'list'".to_string());
    }
    let mut cmd_args = vec!["--tlcrs-runs".to_string(), action.to_string()];
    if action != "list" {
        if let Some(run_id) = opt_str(args, "run_id") {
            cmd_args.push(run_id.to_string());
        }
    }
    if let Some(home) = opt_str(args, "home") {
        cmd_args.push("--tlcrs-home".to_string());
        cmd_args.push(home.to_string());
    }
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
        if let Some((_, rest)) = line.split_once("DECISION=") {
            let tok = rest.split_whitespace().next().unwrap_or("");
            if !tok.is_empty() {
                return Some(tok);
            }
        }
    }
    None
}

fn exec_sync(args: &[String], cwd: Option<&Path>) -> Result<(i32, String, String), String> {
    let exe = self_exe()?;
    let mut cmd = Command::new(exe);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let out = cmd
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("failed to run tlc-rs: {e}"))?;
    let code = out.status.code().unwrap_or(255);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    Ok((code, stdout, stderr))
}

fn make_tmp_dir() -> PathBuf {
    let seq = MCP_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("tlcrs-mcp-{}-{seq}", std::process::id()));
    let _ = fs::create_dir_all(&dir);
    dir
}

fn default_mcp_home() -> PathBuf {
    if let Ok(env_home) = std::env::var("TLCRS_HOME") {
        let p = PathBuf::from(&env_home);
        if p.is_absolute() {
            return p;
        }
    }
    std::env::temp_dir().join("tlcrs-mcp-runs")
}

fn list_dir_names(dir: &Path) -> Vec<String> {
    let Ok(rd) = fs::read_dir(dir) else {
        return Vec::new();
    };
    rd.filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}
