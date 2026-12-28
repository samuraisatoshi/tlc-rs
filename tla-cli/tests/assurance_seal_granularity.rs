use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_tlc-rs"))
}

fn temp_dir(label: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-seal-gran-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

fn run(dir: &PathBuf, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(bin())
        .current_dir(dir)
        .args(args)
        .env_remove("TLCRS_EXT")
        .env_remove("TLCRS_AUDIT")
        .env_remove("TLCRS_AUDIT_STRICT")
        .output()
        .expect("run tlc-rs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn temporal_exists_emits_bounded_safety_witness_tier() {
    let dir = temp_dir("ee");
    let tla = r#"---- MODULE Witness ----
EXTENDS Naturals
VARIABLE x
vars == <<x>>
Init == x = 0
Next == x' = 1 - x
Prop == \EE y : /\ y \in {0, 1} /\ y = x /\ [][y' = x']_<<y, x>> /\ [](y \in {0, 1})
====
"#;
    let cfg = "INIT Init\nNEXT Next\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n";
    fs::write(dir.join("Witness.tla"), tla).expect("write tla");
    fs::write(dir.join("Witness.cfg"), cfg).expect("write cfg");

    let (l_code, l_out, l_err) = run(
        &dir,
        &[
            "--tlcrs-ext",
            "--tlcrs-llm=stdout",
            "-workers",
            "1",
            "-config",
            "Witness.cfg",
            "Witness.tla",
        ],
    );
    assert_eq!(l_code, 0, "stdout={l_out}\nstderr={l_err}");
    assert!(
        l_out.contains("ASSURANCE\ttier=bounded_safety_witness"),
        "{l_out}"
    );
    assert!(!l_out.contains("tier=exact_finite_state_mc"), "{l_out}");

    let (j_code, j_out, _) = run(
        &dir,
        &[
            "--tlcrs-ext",
            "--tlcrs-trace-json=stdout",
            "-workers",
            "1",
            "-config",
            "Witness.cfg",
            "Witness.tla",
        ],
    );
    assert_eq!(j_code, 0, "{j_out}");
    assert!(
        j_out.contains("\"tier\": \"bounded_safety_witness\""),
        "{j_out}"
    );
    assert!(j_out.contains("\"3b_big_rational\""), "{j_out}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn audit_strict_reports_strict_flag_in_tsv_and_json() {
    let dir = temp_dir("audit-strict");
    let tla = "---- MODULE Weak ----\nEXTENDS Naturals\nVARIABLES x, unused\nInit == x = 0 /\\ unused = 0\nNext == x' = x /\\ unused' = unused\nSafety == TRUE\n====\n";
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Safety\nCHECK_DEADLOCK FALSE\n";
    fs::write(dir.join("Weak.tla"), tla).expect("write tla");
    fs::write(dir.join("Weak.cfg"), cfg).expect("write cfg");

    let (l_code, l_out, _) = run(
        &dir,
        &[
            "--tlcrs-audit-strict",
            "--tlcrs-llm=stdout",
            "-workers",
            "1",
            "-config",
            "Weak.cfg",
            "Weak.tla",
        ],
    );
    assert_eq!(l_code, 5, "{l_out}");
    assert!(
        l_out.contains(
            "ASSURANCE\ttier=syntactic_heuristic\tflags=--tlcrs-audit-strict\tbounds=proof=no"
        ),
        "{l_out}"
    );

    let (j_code, j_out, _) = run(
        &dir,
        &[
            "--tlcrs-audit-strict",
            "--tlcrs-trace-json=stdout",
            "-workers",
            "1",
            "-config",
            "Weak.cfg",
            "Weak.tla",
        ],
    );
    assert_eq!(j_code, 5, "{j_out}");
    assert!(
        j_out.contains("\"flags\":[\"--tlcrs-audit-strict\"]"),
        "{j_out}"
    );

    let _ = fs::remove_dir_all(&dir);
}
