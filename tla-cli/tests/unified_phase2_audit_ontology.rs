use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use tla_cli::mcp::jsonrpc::parse_json;

static SEQ: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "tlcrs-unified-p2-{label}-{}-{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("mkdir");
        Self(dir)
    }

    fn write(&self, name: &str, body: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, body).expect("write");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_tlc-rs"))
}

fn run(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(bin())
        .current_dir(dir)
        .args(args)
        .env_remove("TLCRS_AUDIT")
        .env_remove("TLCRS_AUDIT_STRICT")
        .env_remove("TLCRS_ONTOLOGY")
        .env_remove("TLCRS_EXT")
        .env_remove("TLCRS_CHECK_MACHINE_CLOSURE")
        .output()
        .expect("run tlc-rs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

const WEAK_TLA: &str = "---- MODULE WeakP2 ----\nEXTENDS Naturals\nVARIABLES x, orphan\nInit == x = 0 /\\ orphan = 0\nNext == x' = 1 - x /\\ orphan' = orphan\nInv == TRUE\n====\n";
const WEAK_CFG: &str = "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n";

const STRONG_TLA: &str = "---- MODULE StrongP2 ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 1 - x\nInv == x \\in {0, 1}\n====\n";
const STRONG_CFG: &str = "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n";

#[test]
fn b4_audit_warn_emits_to_stderr_only_and_completes_bfs() {
    let dir = TempDir::new("warn-stderr");
    dir.write("WeakP2.tla", WEAK_TLA);
    dir.write("WeakP2.cfg", WEAK_CFG);
    let (code, stdout, stderr) = run(
        &dir.0,
        &[
            "--tlcrs-audit=warn",
            "-workers",
            "1",
            "-config",
            "WeakP2.cfg",
            "WeakP2.tla",
        ],
    );
    assert_eq!(code, 0, "stdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(
        stdout.contains("Model checking completed. No error has been found."),
        "{stdout}"
    );
    assert!(!stdout.contains("Warning: static audit"), "{stdout}");
    assert!(stderr.contains("Warning: static audit"), "{stderr}");
    assert!(stderr.contains("orphan"), "{stderr}");
}

#[test]
fn b4_audit_warn_suppressed_by_nowarning_off_and_tool() {
    let dir = TempDir::new("warn-suppress");
    dir.write("WeakP2.tla", WEAK_TLA);
    dir.write("WeakP2.cfg", WEAK_CFG);

    let (nw_code, nw_out, nw_err) = run(
        &dir.0,
        &[
            "--tlcrs-audit=warn",
            "-nowarning",
            "-workers",
            "1",
            "-config",
            "WeakP2.cfg",
            "WeakP2.tla",
        ],
    );
    assert_eq!(nw_code, 0, "stdout:\n{nw_out}\nstderr:\n{nw_err}");
    assert!(!nw_err.contains("Warning: static audit"), "{nw_err}");

    let (off_code, off_out, off_err) = run(
        &dir.0,
        &[
            "--tlcrs-audit=off",
            "-workers",
            "1",
            "-config",
            "WeakP2.cfg",
            "WeakP2.tla",
        ],
    );
    assert_eq!(off_code, 0, "stdout:\n{off_out}\nstderr:\n{off_err}");
    assert!(!off_err.contains("Warning: static audit"), "{off_err}");

    let (tool_code, tool_out, tool_err) = run(
        &dir.0,
        &[
            "--tlcrs-audit=warn",
            "-tool",
            "-workers",
            "1",
            "-config",
            "WeakP2.cfg",
            "WeakP2.tla",
        ],
    );
    assert_eq!(tool_code, 0, "stdout:\n{tool_out}\nstderr:\n{tool_err}");
    assert!(tool_out.contains("@!@!@STARTMSG"), "{tool_out}");
    assert!(!tool_err.contains("Warning: static audit"), "{tool_err}");
}

#[test]
fn b4_audit_warn_preserves_clean_llm_and_trace_json_stdout() {
    let dir = TempDir::new("warn-protocols");
    dir.write("WeakP2.tla", WEAK_TLA);
    dir.write("WeakP2.cfg", WEAK_CFG);

    let (j_code, j_out, j_err) = run(
        &dir.0,
        &[
            "--tlcrs-audit=warn",
            "--tlcrs-trace-json=stdout",
            "-workers",
            "1",
            "-config",
            "WeakP2.cfg",
            "WeakP2.tla",
        ],
    );
    assert_eq!(j_code, 0, "stdout:\n{j_out}\nstderr:\n{j_err}");
    let parsed = parse_json(j_out.trim()).expect("valid json stdout");
    assert_eq!(
        parsed.get("verdict").and_then(|v| v.as_str()),
        Some("VALID_EXHAUSTIVE")
    );
    assert!(!j_out.contains("Warning: static audit"), "{j_out}");

    let (l_code, l_out, l_err) = run(
        &dir.0,
        &[
            "--tlcrs-audit=warn",
            "--tlcrs-llm=stdout",
            "-workers",
            "1",
            "-config",
            "WeakP2.cfg",
            "WeakP2.tla",
        ],
    );
    assert_eq!(l_code, 0, "stdout:\n{l_out}\nstderr:\n{l_err}");
    assert!(l_out.starts_with("WHAT\tVALID_EXHAUSTIVE\t"), "{l_out}");
    assert!(!l_out.contains("Warning: static audit"), "{l_out}");
}

#[test]
fn b4_audit_warn_single_parse_on_syntax_error() {
    let dir = TempDir::new("warn-syntax");
    dir.write(
        "BadP2.tla",
        "---- MODULE BadP2 ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = \n====\n",
    );
    dir.write("BadP2.cfg", "INIT Init\n");
    let (code, stdout, stderr) = run(
        &dir.0,
        &[
            "--tlcrs-audit=warn",
            "-workers",
            "1",
            "-config",
            "BadP2.cfg",
            "BadP2.tla",
        ],
    );
    assert_eq!(code, 150, "stdout:\n{stdout}\nstderr:\n{stderr}");
    let parse_count = stdout
        .lines()
        .filter(|l| l.starts_with("Parsing file ") && l.ends_with("BadP2.tla"))
        .count();
    assert_eq!(parse_count, 1, "expected single parse, got:\n{stdout}");
    assert!(!stderr.contains("Warning: static audit"), "{stderr}");
}

#[test]
fn h4_composable_ontology_outputs_run_bfs_and_compose_with_strict() {
    let dir = TempDir::new("ont-compose");
    dir.write(
        "Abstract.tla",
        "---- MODULE Abstract ----\nEXTENDS Integers\nVARIABLE a\nInit == a = 0\nNext == a' = a\n====\n",
    );
    dir.write(
        "ImplP2.tla",
        "---- MODULE ImplP2 ----\nEXTENDS Integers\nVARIABLE x\nAbs == INSTANCE Abstract WITH a <- x\nInit == x = 0\nNext == x' = 1 - x\nTypeOK == x \\in {0, 1}\n====\n",
    );
    dir.write(
        "ImplP2.cfg",
        "INIT Init\nNEXT Next\nINVARIANT TypeOK\nCHECK_DEADLOCK FALSE\n",
    );
    let ttl = dir.0.join("out.ttl");
    let lean = dir.0.join("ImplP2.lean");
    let (code, stdout, stderr) = run(
        &dir.0,
        &[
            "--tlcrs-ontology-turtle",
            ttl.to_str().unwrap(),
            "--tlcrs-ontology-lean",
            lean.to_str().unwrap(),
            "-workers",
            "1",
            "-config",
            "ImplP2.cfg",
            "ImplP2.tla",
        ],
    );
    assert_eq!(code, 0, "stdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(
        stdout.contains("Model checking completed. No error has been found."),
        "{stdout}"
    );
    assert!(ttl.is_file());
    assert!(lean.is_file());
    assert!(fs::read_to_string(&ttl).unwrap().contains("hasInvariant"));
    assert!(fs::read_to_string(&lean).unwrap().contains("safety_TypeOK"));

    dir.write("StrongP2.tla", STRONG_TLA);
    dir.write("StrongP2.cfg", STRONG_CFG);
    let strict_ttl = dir.0.join("strict.ttl");
    let (sc, sout, serr) = run(
        &dir.0,
        &[
            "--tlcrs-audit-strict",
            "--tlcrs-ontology-turtle",
            strict_ttl.to_str().unwrap(),
            "-workers",
            "1",
            "-config",
            "StrongP2.cfg",
            "StrongP2.tla",
        ],
    );
    assert_eq!(sc, 0, "stdout:\n{sout}\nstderr:\n{serr}");
    assert!(strict_ttl.is_file());

    dir.write("WeakP2.tla", WEAK_TLA);
    dir.write("WeakP2.cfg", WEAK_CFG);
    let blocked_ttl = dir.0.join("blocked.ttl");
    let (bc, bout, berr) = run(
        &dir.0,
        &[
            "--tlcrs-audit-strict",
            "--tlcrs-ontology-turtle",
            blocked_ttl.to_str().unwrap(),
            "-workers",
            "1",
            "-config",
            "WeakP2.cfg",
            "WeakP2.tla",
        ],
    );
    assert_eq!(bc, 5, "stdout:\n{bout}\nstderr:\n{berr}");
    assert!(!blocked_ttl.exists());

    let same = dir.0.join("same.out");
    let (ec, eout, eerr) = run(
        &dir.0,
        &[
            "--tlcrs-ontology-turtle",
            same.to_str().unwrap(),
            "--tlcrs-ontology-lean",
            same.to_str().unwrap(),
            "-workers",
            "1",
            "-config",
            "StrongP2.cfg",
            "StrongP2.tla",
        ],
    );
    assert_eq!(ec, 1, "stdout:\n{eout}\nstderr:\n{eerr}");
    assert!(
        eerr.contains("Cannot write both Turtle and Lean 4 outputs to the same path"),
        "{eerr}"
    );
    assert!(!same.exists());
}
