use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use tla_cli::mcp::jsonrpc::parse_json;

static SEQ: AtomicU64 = AtomicU64::new(0);

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_tlc-rs"))
}

fn temp_dir(label: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-wave2e-audit-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

fn write_spec(dir: &Path, name: &str, tla: &str, cfg: &str) -> PathBuf {
    let tla_path = dir.join(format!("{name}.tla"));
    fs::write(&tla_path, tla).expect("write tla");
    fs::write(dir.join(format!("{name}.cfg")), cfg).expect("write cfg");
    tla_path
}

const DEFECTIVE_TLA: &str = "\
---- MODULE AllFourCli ----
EXTENDS Naturals
CONSTANT Nodes
VARIABLES msgs, shadow
Init == msgs = {} /\\ shadow = 0
Send == \\E n \\in Nodes : shadow < 2 /\\ msgs' = msgs \\cup {n} /\\ shadow' = shadow + 1
Next == Send
Trivial == TRUE
====
";

const DEFECTIVE_CFG: &str =
    "CONSTANT Nodes = {n1}\nINIT Init\nNEXT Next\nINVARIANT Trivial\nCHECK_DEADLOCK FALSE\n";

const CLEAN_TLA: &str = "\
---- MODULE CleanDistCli ----
EXTENDS Naturals
CONSTANT Nodes
VARIABLE msgs
Init == msgs = {}
Send == \\E n \\in Nodes : msgs' = msgs \\cup {n}
Drop == \\E n \\in msgs : msgs' = msgs \\ {n}
Next == Send \\/ Drop
Inv == msgs \\subseteq Nodes
====
";

const CLEAN_CFG: &str =
    "CONSTANT Nodes = {n1, n2}\nINIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n";

#[test]
fn classic_mode_and_explicit_off_ignore_audit_findings() {
    let dir = temp_dir("classic-off");
    let spec = write_spec(&dir, "AllFourCli", DEFECTIVE_TLA, DEFECTIVE_CFG);

    let default_out = Command::new(bin())
        .arg(&spec)
        .output()
        .expect("default run");
    assert_eq!(default_out.status.code(), Some(0));
    let default_txt = String::from_utf8_lossy(&default_out.stdout);
    assert!(
        default_txt.contains("Model checking completed. No error has been found."),
        "{default_txt}"
    );

    let off_out = Command::new(bin())
        .args(["--tlcrs-audit=off"])
        .arg(&spec)
        .output()
        .expect("off run");
    assert_eq!(off_out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&off_out.stdout)
        .contains("Model checking completed. No error has been found."));

    let env_off_out = Command::new(bin())
        .env("TLCRS_AUDIT", "0")
        .arg(&spec)
        .output()
        .expect("env off run");
    assert_eq!(env_off_out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&env_off_out.stdout)
        .contains("Model checking completed. No error has been found."));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn audit_pass_and_quality_weak_emit_plain_5w2h_and_trace_json() {
    let dir = temp_dir("formats");
    let clean = write_spec(&dir, "CleanDistCli", CLEAN_TLA, CLEAN_CFG);
    let weak = write_spec(&dir, "AllFourCli", DEFECTIVE_TLA, DEFECTIVE_CFG);

    let clean_out = Command::new(bin())
        .args(["--tlcrs-audit", "--tlcrs-trace-json=stdout"])
        .arg(&clean)
        .output()
        .expect("clean audit");
    assert_eq!(clean_out.status.code(), Some(0));
    let clean_txt = String::from_utf8_lossy(&clean_out.stdout);
    assert!(
        !clean_txt.contains("Model checking completed"),
        "{clean_txt}"
    );
    let clean_json = parse_json(clean_txt.trim()).expect("valid clean json");
    assert_eq!(
        clean_json.get("schema").and_then(|v| v.as_str()),
        Some("tlcrs.trace.v1")
    );
    assert_eq!(
        clean_json.get("verdict").and_then(|v| v.as_str()),
        Some("AUDIT_PASS")
    );
    assert_eq!(
        clean_json.get("proof").and_then(|v| v.as_bool()),
        Some(false)
    );
    assert_eq!(
        clean_json.get("finding_count").and_then(|v| v.as_i64()),
        Some(0)
    );

    let weak_plain = Command::new(bin())
        .env("TLCRS_AUDIT", "1")
        .arg(&weak)
        .output()
        .expect("weak plain");
    assert_eq!(weak_plain.status.code(), Some(5));
    let weak_txt = String::from_utf8_lossy(&weak_plain.stdout);
    assert!(!weak_txt.contains("Model checking completed"), "{weak_txt}");
    for code in [
        "TRIVIAL_INVARIANT",
        "UNDER_SAMPLED_CONCURRENCY",
        "MISSING_FAILURE_MODES",
        "DISCONNECTED_STATE",
        "proof=no",
    ] {
        assert!(weak_txt.contains(code), "missing {code} in {weak_txt}");
    }

    let weak_llm = Command::new(bin())
        .args(["--tlcrs-audit", "--tlcrs-llm=stdout"])
        .arg(&weak)
        .output()
        .expect("weak llm");
    assert_eq!(weak_llm.status.code(), Some(5));
    let llm_txt = String::from_utf8_lossy(&weak_llm.stdout);
    assert!(
        llm_txt.contains("WHAT\tQUALITY_WEAK\texit=5\tproof=no"),
        "{llm_txt}"
    );
    assert!(
        llm_txt.contains("FINDING\tTRIVIAL_INVARIANT\t"),
        "{llm_txt}"
    );
    assert!(
        llm_txt.contains("FINDING\tUNDER_SAMPLED_CONCURRENCY\t"),
        "{llm_txt}"
    );
    assert!(
        llm_txt.contains("FINDING\tMISSING_FAILURE_MODES\t"),
        "{llm_txt}"
    );
    assert!(
        llm_txt.contains("FINDING\tDISCONNECTED_STATE\t"),
        "{llm_txt}"
    );

    let weak_json_out = Command::new(bin())
        .args(["--tlcrs-audit", "--tlcrs-trace-json=stdout"])
        .arg(&weak)
        .output()
        .expect("weak json");
    assert_eq!(weak_json_out.status.code(), Some(5));
    let weak_json_txt = String::from_utf8_lossy(&weak_json_out.stdout);
    let parsed = parse_json(weak_json_txt.trim()).expect("valid weak json");
    assert_eq!(
        parsed.get("verdict").and_then(|v| v.as_str()),
        Some("QUALITY_WEAK")
    );
    assert_eq!(parsed.get("proof").and_then(|v| v.as_bool()), Some(false));
    assert_eq!(
        parsed.get("finding_count").and_then(|v| v.as_i64()),
        Some(5)
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn audit_reports_syntax_and_config_error_exit_codes() {
    let dir = temp_dir("errors");
    let bad_tla = write_spec(&dir, "BadSyn", "---- MODULE BadSyn ====\n", "INIT Init\n");
    let syn_out = Command::new(bin())
        .args(["--tlcrs-audit", "--tlcrs-llm=stdout"])
        .arg(&bad_tla)
        .output()
        .expect("bad syntax");
    assert_eq!(syn_out.status.code(), Some(150));
    let syn_txt = String::from_utf8_lossy(&syn_out.stdout);
    assert!(
        syn_txt.contains("WHAT\tSYNTAX_OR_SEMA_ERROR\texit=150\tproof=no"),
        "{syn_txt}"
    );

    let bad_cfg = write_spec(&dir, "BadCfg", CLEAN_TLA, "NOT_A_VALID_KEYWORD ???\n");
    let cfg_out = Command::new(bin())
        .args(["--tlcrs-audit", "--tlcrs-llm=stdout"])
        .arg(&bad_cfg)
        .output()
        .expect("bad cfg");
    assert_eq!(cfg_out.status.code(), Some(151));
    let cfg_txt = String::from_utf8_lossy(&cfg_out.stdout);
    assert!(
        cfg_txt.contains("WHAT\tCONFIG_ERROR\texit=151\tproof=no"),
        "{cfg_txt}"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn mcp_exposes_tlcrs_spec_audit_including_readonly_mode() {
    let dir = temp_dir("mcp");
    let clean = write_spec(&dir, "CleanDistCli", CLEAN_TLA, CLEAN_CFG);
    let weak = write_spec(&dir, "AllFourCli", DEFECTIVE_TLA, DEFECTIVE_CFG);

    let mut child = Command::new(bin())
        .args([
            "--tlcrs-mcp",
            "--tlcrs-mcp-mode",
            "readonly",
            "--tlcrs-mcp-root",
        ])
        .arg(&dir)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn readonly mcp");

    let mut stdin = child.stdin.take().expect("stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("stdout"));
    let mut call = |req: &str| -> String {
        writeln!(stdin, "{req}").expect("write");
        stdin.flush().expect("flush");
        let mut line = String::new();
        stdout.read_line(&mut line).expect("read");
        line
    };

    let list = call("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\"}");
    assert!(list.contains("tlcrs_spec_audit"), "{list}");

    let clean_str = clean.display().to_string().replace('\\', "\\\\");
    let clean_res = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_spec_audit\",\"arguments\":{{\"spec\":\"{clean_str}\"}}}}}}"
    ));
    assert!(clean_res.contains("\"isError\":false"), "{clean_res}");
    assert!(clean_res.contains("AUDIT_PASS"), "{clean_res}");

    let weak_str = weak.display().to_string().replace('\\', "\\\\");
    let weak_res = call(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_spec_audit\",\"arguments\":{{\"spec\":\"{weak_str}\"}}}}}}"
    ));
    assert!(weak_res.contains("\"isError\":false"), "{weak_res}");
    assert!(weak_res.contains("QUALITY_WEAK"), "{weak_res}");
    assert!(weak_res.contains("TRIVIAL_INVARIANT"), "{weak_res}");
    assert!(weak_res.contains("UNDER_SAMPLED_CONCURRENCY"), "{weak_res}");
    assert!(weak_res.contains("MISSING_FAILURE_MODES"), "{weak_res}");
    assert!(weak_res.contains("DISCONNECTED_STATE"), "{weak_res}");

    drop(stdin);
    let status = child.wait().expect("wait");
    assert!(status.success());
    let _ = fs::remove_dir_all(&dir);
}
