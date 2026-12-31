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
    let dir = std::env::temp_dir().join(format!("tlcrs-seal-{label}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

fn run(dir: &PathBuf, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(bin())
        .current_dir(dir)
        .args(args)
        .env_remove("TLCRS_EXT")
        .env_remove("TLCRS_CHECK_MACHINE_CLOSURE")
        .env_remove("TLCRS_AUDIT")
        .env_remove("TLCRS_ONTOLOGY")
        .output()
        .expect("run tlc-rs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn classic_run_omits_assurance_seal_and_ext_emits_tier_and_bounds() {
    let dir = temp_dir("ext");
    fs::write(
        dir.join("Simple.tla"),
        "---- MODULE Simple ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x < 1 /\\ x' = x + 1\nInv == x <= 1\n====\n",
    )
    .expect("write tla");
    fs::write(
        dir.join("Simple.cfg"),
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write cfg");

    let (c_code, c_out, _) = run(
        &dir,
        &[
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
            "--tlcrs-llm=stdout",
            "-workers",
            "1",
            "-config",
            "Simple.cfg",
            "Simple.tla",
        ],
    );
    assert_eq!(c_code, 0, "{c_out}");
    assert!(!c_out.contains("ASSURANCE\t"), "{c_out}");

    let (e_code, e_out, _) = run(
        &dir,
        &[
            "--tlcrs-ext",
            "--tlcrs-llm=stdout",
            "-workers",
            "1",
            "-config",
            "Simple.cfg",
            "Simple.tla",
        ],
    );
    assert_eq!(e_code, 0, "{e_out}");
    assert!(
        e_out.contains("ASSURANCE\ttier=exact_finite_state_mc"),
        "{e_out}"
    );
    assert!(e_out.contains("2b_closure<=100000"), "{e_out}");
    assert!(e_out.contains("2c_sym_lifted<=2000000"), "{e_out}");
    assert!(e_out.contains("3a_ee_tuples<=512"), "{e_out}");

    let (j_code, j_out, _) = run(
        &dir,
        &[
            "--tlcrs-ext",
            "--tlcrs-trace-json=stdout",
            "-workers",
            "1",
            "-config",
            "Simple.cfg",
            "Simple.tla",
        ],
    );
    assert_eq!(j_code, 0, "{j_out}");
    assert!(
        j_out.contains("\"assurance\": {\"tier\": \"exact_finite_state_mc\""),
        "{j_out}"
    );
    assert!(j_out.contains("\"3a_ee_tuples<=512\""), "{j_out}");

    let (m_code, m_out, _) = run(
        &dir,
        &[
            "--tlcrs-check-machine-closure",
            "--tlcrs-llm=stdout",
            "-workers",
            "1",
            "-config",
            "Simple.cfg",
            "Simple.tla",
        ],
    );
    assert_eq!(m_code, 0, "{m_out}");
    assert!(m_out.contains("1b_finite_graph"), "{m_out}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn audit_and_ontology_emit_syntactic_heuristic_assurance_seal() {
    let dir = temp_dir("heur");
    fs::write(
        dir.join("Weak.tla"),
        "---- MODULE Weak ----\nEXTENDS Naturals\nVARIABLES x, orphan\nInit == x = 0 /\\ orphan = 0\nNext == x' = x /\\ orphan' = orphan\nInv == TRUE\n====\n",
    )
    .expect("write tla");
    fs::write(
        dir.join("Weak.cfg"),
        "INIT Init\nNEXT Next\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write cfg");

    let (a_code, a_out, _) = run(
        &dir,
        &[
            "--tlcrs-audit",
            "--tlcrs-llm=stdout",
            "-config",
            "Weak.cfg",
            "Weak.tla",
        ],
    );
    assert_eq!(a_code, 5, "{a_out}");
    assert!(
        a_out.contains("ASSURANCE\ttier=syntactic_heuristic\tflags=--tlcrs-audit\tbounds=proof=no"),
        "{a_out}"
    );

    let (aj_code, aj_out, _) = run(
        &dir,
        &[
            "--tlcrs-audit",
            "--tlcrs-trace-json=stdout",
            "-config",
            "Weak.cfg",
            "Weak.tla",
        ],
    );
    assert_eq!(aj_code, 5, "{aj_out}");
    assert!(aj_out.contains("\"proof\":false"), "{aj_out}");
    assert!(
        aj_out.contains("\"tier\":\"syntactic_heuristic\""),
        "{aj_out}"
    );

    let (o_code, o_out, _) = run(
        &dir,
        &[
            "--tlcrs-ontology",
            "--tlcrs-llm=stdout",
            "-config",
            "Weak.cfg",
            "Weak.tla",
        ],
    );
    assert_eq!(o_code, 6, "{o_out}");
    assert!(
        o_out.contains("ASSURANCE\ttier=syntactic_heuristic\tflags=--tlcrs-ontology\tbounds=proof=no,lean_semantic_subset"),
        "{o_out}"
    );

    let (oj_code, oj_out, _) = run(
        &dir,
        &[
            "--tlcrs-ontology",
            "--tlcrs-trace-json=stdout",
            "-config",
            "Weak.cfg",
            "Weak.tla",
        ],
    );
    assert_eq!(oj_code, 6, "{oj_out}");
    assert!(oj_out.contains("\"proof\":false"), "{oj_out}");
    assert!(oj_out.contains("\"lean_semantic_subset\""), "{oj_out}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn temporal_exists_hard_cap_exits_non_zero() {
    let dir = temp_dir("cap-3a");
    fs::write(
        dir.join("Cap3A.tla"),
        "---- MODULE Cap3A ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = x\nProp == \\EE w : (w = 1) /\\ [](w \\in 1..600)\n====\n",
    )
    .expect("write tla");
    fs::write(
        dir.join("Cap3A.cfg"),
        "INIT Init\nNEXT Next\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write cfg");

    let (code, out, err) = run(
        &dir,
        &[
            "--tlcrs-ext",
            "-workers",
            "1",
            "-config",
            "Cap3A.cfg",
            "Cap3A.tla",
        ],
    );
    assert_ne!(
        code, 0,
        "expected non-zero exit when exceeding 512-tuple cap\nstdout:\n{out}\nstderr:\n{err}"
    );
    let _ = fs::remove_dir_all(&dir);
}
