use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_tlc-rs"))
}

fn temp_dir(label: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("tlcrs-tel-cap-{label}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

fn write_case(dir: &Path, name: &str, tla: &str, cfg: &str) {
    fs::write(dir.join(format!("{name}.tla")), tla).expect("write tla");
    fs::write(dir.join(format!("{name}.cfg")), cfg).expect("write cfg");
}

#[test]
fn continue_mode_reports_exact_entity_counters_in_snapshot_json() {
    let dir = temp_dir("continue-counters");
    let tla = "---- MODULE MultiInv ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x < 3 /\\ x' = x + 1\nTypeOK == x \\in 0..3\nSafety == x < 2\n====\n";
    let cfg = "INIT Init\nNEXT Next\nINVARIANT TypeOK\nINVARIANT Safety\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "MultiInv", tla, cfg);
    let snap = dir.join("progress.json");

    let out = Command::new(bin())
        .current_dir(&dir)
        .env_remove("TLCRS_PROGRESS_JSON")
        .args([
            format!("--tlcrs-progress-json=snapshot:{}", snap.display()),
            "-continue".to_string(),
            "-fp".to_string(),
            "0".to_string(),
            "-seed".to_string(),
            "1".to_string(),
            "-config".to_string(),
            "MultiInv.cfg".to_string(),
            "MultiInv.tla".to_string(),
        ])
        .output()
        .expect("run tlc-rs");

    assert_eq!(out.status.code(), Some(0));
    let content = fs::read_to_string(&snap).expect("read snapshot");
    let lines: Vec<&str> = content.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(lines.len(), 1, "snapshot must stay O(1) single JSON line");
    let line = lines[0];
    assert!(line.contains("\"schema\":\"tlcrs.progress.v1\""), "{line}");
    assert!(line.contains("\"final\":true"), "{line}");
    assert!(
        line.contains("\"total_failures\":2"),
        "expected 2 violations for x=2 and x=3: {line}"
    );
    assert!(
        line.contains(
            "\"TypeOK\":{\"status\":\"ok\",\"failures\":0,\"eval_errors\":0,\"first_level\":null,\"last_level\":null}"
        ),
        "{line}"
    );
    assert!(
        line.contains(
            "\"Safety\":{\"status\":\"violated\",\"failures\":2,\"eval_errors\":0,\"first_level\":3,\"last_level\":4}"
        ),
        "{line}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn mcp_progress_reports_failed_entity_summary_over_o1_snapshot() {
    let dir = temp_dir("mcp-failed-entity");
    let tla = "---- MODULE McpFail ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x < 2 /\\ x' = x + 1\nTypeOK == x \\in 0..2\nSafety == x < 2\n====\n";
    let cfg = "INIT Init\nNEXT Next\nINVARIANT TypeOK\nINVARIANT Safety\nCHECK_DEADLOCK FALSE\n";
    write_case(&dir, "McpFail", tla, cfg);

    let mut child = Command::new(bin())
        .args([
            "--tlcrs-mcp",
            "--tlcrs-mcp-root",
            &dir.display().to_string(),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn mcp");

    let mut stdin = child.stdin.take().expect("stdin");
    let mut reader = BufReader::new(child.stdout.take().expect("stdout"));
    let spec_path = dir
        .join("McpFail.tla")
        .display()
        .to_string()
        .replace('\\', "\\\\");

    let req = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"tools/call\",\"params\":{{\"name\":\"tlcrs_check_run\",\"arguments\":{{\"spec\":\"{spec_path}\",\"workers\":1}},\"_meta\":{{\"progressToken\":\"e7\"}}}}}}\n"
    );
    stdin.write_all(req.as_bytes()).expect("write call");
    stdin.flush().expect("flush call");

    let mut progress_lines = Vec::new();
    let reply_line = loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).expect("read line");
        assert!(n > 0, "unexpected EOF waiting for reply");
        if line.contains("\"method\":\"notifications/progress\"") {
            progress_lines.push(line);
        } else {
            break line;
        }
    };
    assert!(!progress_lines.is_empty(), "expected progress events");
    let last = progress_lines.last().unwrap();
    assert!(last.contains("failures=1"), "last={last}");
    assert!(last.contains("failed=[Safety:1]"), "last={last}");
    assert!(reply_line.contains("\"id\":7"), "{reply_line}");
    assert!(reply_line.contains("\\\"exit\\\":12"), "{reply_line}");

    drop(stdin);
    let _ = child.wait();
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn progress_json_refuses_empty_snapshot_prefix() {
    let out = Command::new(bin())
        .args(["--tlcrs-progress-json=snapshot:", "Missing.tla"])
        .output()
        .expect("run tlc-rs");
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("snapshot: requires a file path"));
}
