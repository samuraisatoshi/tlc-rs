use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_tlc-rs"))
}

fn temp_dir(label: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("tlcrs-4d-{label}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

fn run(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(bin())
        .current_dir(dir)
        .args(args)
        .env_remove("TLCRS_EXT")
        .env_remove("TLCRS_CHECK_MACHINE_CLOSURE")
        .env_remove("TLCRS_AUDIT")
        .env_remove("TLCRS_ONTOLOGY")
        .env_remove("TLCRS_INDUCTIVE")
        .output()
        .expect("run tlc-rs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn find_z3() -> Option<PathBuf> {
    if let Ok(path_var) = std::env::var("PATH") {
        for entry in std::env::split_paths(&path_var) {
            let candidate = entry.join("z3");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    for candidate in ["/opt/homebrew/bin/z3", "/usr/local/bin/z3", "/usr/bin/z3"] {
        let p = PathBuf::from(candidate);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn run_z3_check_sat(smt_path: &Path) -> Option<Vec<String>> {
    let z3 = find_z3()?;
    let out = Command::new(z3).arg(smt_path).output().expect("execute z3");
    assert_eq!(
        out.status.code(),
        Some(0),
        "z3 failed: stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let results = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::trim)
        .filter(|line| matches!(*line, "sat" | "unsat" | "unknown"))
        .map(str::to_string)
        .collect();
    Some(results)
}

#[test]
fn inductive_proves_unbounded_counter_with_z3_and_json_cert() {
    let dir = temp_dir("counter");
    fs::write(
        dir.join("Counter.tla"),
        "---- MODULE Counter ----\nEXTENDS Integers\nVARIABLE x\nInit == x = 0\nNext == x' = x + 1\nInv == x >= 0\n====\n",
    )
    .expect("write tla");
    fs::write(
        dir.join("Counter.cfg"),
        "INIT Init\nNEXT Next\nINVARIANT Inv\n",
    )
    .expect("write cfg");

    let smt_path = dir.join("counter.smt2");
    let cert_path = dir.join("counter.cert.json");
    let (code, stdout, stderr) = run(
        &dir,
        &[
            "--tlcrs-inductive",
            "--tlcrs-inductive-smt",
            smt_path.to_str().expect("utf8"),
            "--tlcrs-proof-cert",
            cert_path.to_str().expect("utf8"),
            "--tlcrs-llm=stdout",
            "-config",
            "Counter.cfg",
            "Counter.tla",
        ],
    );
    assert_eq!(code, 0, "stdout={stdout}\nstderr={stderr}");
    assert!(stdout.contains("INDUCTIVE_PROVED"), "{stdout}");
    assert!(stdout.contains("proof=yes"), "{stdout}");

    let cert = fs::read_to_string(&cert_path).expect("read cert");
    assert!(
        cert.contains("\"schema\":\"tlcrs.proof_cert.v1\""),
        "{cert}"
    );
    assert!(cert.contains("\"kind\":\"lia_fm\""), "{cert}");
    assert!(cert.contains("\"verified\":true"), "{cert}");

    if let Some(z3_res) = run_z3_check_sat(&smt_path) {
        assert_eq!(z3_res, vec!["unsat", "unsat"], "z3 disagreed: {z3_res:?}");
    }
}

#[test]
fn inductive_proves_symbolic_constant_spec_and_matches_z3() {
    let dir = temp_dir("symbolic");
    fs::write(
        dir.join("SymPair.tla"),
        "---- MODULE SymPair ----\nEXTENDS Integers\nCONSTANT N\nASSUME N >= 0\nVARIABLES x, y\nInit == x = N /\\ y = N\nNext == x' = x + 1 /\\ y' = y + 1\nInv == x = y /\\ x >= 0\n====\n",
    )
    .expect("write tla");
    fs::write(
        dir.join("SymPair.cfg"),
        "INIT Init\nNEXT Next\nINVARIANT Inv\n",
    )
    .expect("write cfg");

    let smt_path = dir.join("sym.smt2");
    let (code, stdout, stderr) = run(
        &dir,
        &[
            "--tlcrs-inductive-smt",
            smt_path.to_str().expect("utf8"),
            "--tlcrs-trace-json=stdout",
            "-config",
            "SymPair.cfg",
            "SymPair.tla",
        ],
    );
    assert_eq!(code, 0, "stdout={stdout}\nstderr={stderr}");
    assert!(
        stdout.contains("\"verdict\":\"INDUCTIVE_PROVED\""),
        "{stdout}"
    );
    assert!(stdout.contains("\"proof\":true"), "{stdout}");

    if let Some(z3_res) = run_z3_check_sat(&smt_path) {
        assert_eq!(z3_res, vec!["unsat", "unsat"], "z3 disagreed: {z3_res:?}");
    }
}

#[test]
fn inductive_refutes_weak_invariant_with_cti_and_matches_z3() {
    let dir = temp_dir("weak");
    fs::write(
        dir.join("Weak.tla"),
        "---- MODULE Weak ----\nEXTENDS Integers\nVARIABLE x\nInit == x = 0\nNext == x' = x - 1\nInv == x >= 0\n====\n",
    )
    .expect("write tla");
    fs::write(
        dir.join("Weak.cfg"),
        "INIT Init\nNEXT Next\nINVARIANT Inv\n",
    )
    .expect("write cfg");

    let smt_path = dir.join("weak.smt2");
    let (code, stdout, stderr) = run(
        &dir,
        &[
            "--tlcrs-inductive",
            "--tlcrs-inductive-smt",
            smt_path.to_str().expect("utf8"),
            "--tlcrs-llm=stdout",
            "-config",
            "Weak.cfg",
            "Weak.tla",
        ],
    );
    assert_eq!(code, 12, "stdout={stdout}\nstderr={stderr}");
    assert!(stdout.contains("INDUCTIVE_REFUTED"), "{stdout}");
    assert!(stdout.contains("proof=no"), "{stdout}");
    assert!(stdout.contains("CTI:"), "{stdout}");

    if let Some(z3_res) = run_z3_check_sat(&smt_path) {
        assert_eq!(z3_res, vec!["unsat", "sat"], "z3 disagreed: {z3_res:?}");
    }
}

#[test]
fn inductive_emits_verified_lrat_and_drat_for_pure_bool_spec() {
    let dir = temp_dir("bool");
    fs::write(
        dir.join("Toggle.tla"),
        "---- MODULE Toggle ----\nVARIABLES a, b\nInit == ~a /\\ b\nNext == (a' = b) /\\ (b' = a)\nInv == (a /= b)\n====\n",
    )
    .expect("write tla");
    fs::write(
        dir.join("Toggle.cfg"),
        "INIT Init\nNEXT Next\nINVARIANT Inv\n",
    )
    .expect("write cfg");

    let lrat_path = dir.join("toggle.lrat");
    let drat_path = dir.join("toggle.drat");
    let json_path = dir.join("toggle.json");
    let (c1, out1, err1) = run(
        &dir,
        &[
            "--tlcrs-inductive",
            "--tlcrs-proof-cert",
            lrat_path.to_str().expect("utf8"),
            "-config",
            "Toggle.cfg",
            "Toggle.tla",
        ],
    );
    assert_eq!(c1, 0, "stdout={out1}\nstderr={err1}");
    let lrat = fs::read_to_string(&lrat_path).expect("read lrat");
    assert!(!lrat.trim().is_empty(), "empty lrat");
    assert!(
        lrat.lines().last().is_some_and(|l| l.contains(" 0 ")),
        "{lrat}"
    );

    let (c2, out2, err2) = run(
        &dir,
        &[
            "--tlcrs-inductive",
            "--tlcrs-proof-cert",
            drat_path.to_str().expect("utf8"),
            "-config",
            "Toggle.cfg",
            "Toggle.tla",
        ],
    );
    assert_eq!(c2, 0, "stdout={out2}\nstderr={err2}");
    let drat = fs::read_to_string(&drat_path).expect("read drat");
    assert!(!drat.trim().is_empty(), "empty drat");
    assert_eq!(drat.lines().last().map(str::trim), Some("0"), "{drat}");

    let (c3, out3, err3) = run(
        &dir,
        &[
            "--tlcrs-inductive",
            "--tlcrs-proof-cert",
            json_path.to_str().expect("utf8"),
            "-config",
            "Toggle.cfg",
            "Toggle.tla",
        ],
    );
    assert_eq!(c3, 0, "stdout={out3}\nstderr={err3}");
    let bundle = fs::read_to_string(&json_path).expect("read json");
    assert!(bundle.contains("\"dimacs_cnf\":\"p cnf "), "{bundle}");
    assert!(bundle.contains("\"lrat\":"), "{bundle}");
    assert!(bundle.contains("\"drat\":"), "{bundle}");
}

#[test]
fn inductive_fails_closed_on_nonlinear_and_refuses_missing_invariant() {
    let dir = temp_dir("opaque");
    fs::write(
        dir.join("NonLin.tla"),
        "---- MODULE NonLin ----\nEXTENDS Integers\nVARIABLES x, y\nInit == x = 1 /\\ y = 1\nNext == x' = x * y /\\ y' = y + 1\nInv == x >= 1\n====\n",
    )
    .expect("write tla");
    fs::write(
        dir.join("NonLin.cfg"),
        "INIT Init\nNEXT Next\nINVARIANT Inv\n",
    )
    .expect("write cfg");

    let (code, stdout, stderr) = run(
        &dir,
        &["--tlcrs-inductive", "-config", "NonLin.cfg", "NonLin.tla"],
    );
    assert_eq!(code, 7, "stdout={stdout}\nstderr={stderr}");
    assert!(stdout.contains("INDUCTIVE_INCONCLUSIVE"), "{stdout}");
    assert!(stdout.contains("proof=no"), "{stdout}");

    fs::write(dir.join("NoInv.cfg"), "INIT Init\nNEXT Next\n").expect("write cfg");
    let (rcode, rstdout, rstderr) = run(
        &dir,
        &["--tlcrs-inductive", "-config", "NoInv.cfg", "NonLin.tla"],
    );
    assert_eq!(rcode, 2, "stdout={rstdout}\nstderr={rstderr}");
}

#[test]
fn temporal_exists_refutation_emits_lrat_and_drat_proof_certs() {
    let dir = temp_dir("ee3a");
    fs::write(
        dir.join("BadRef.tla"),
        "---- MODULE BadRef ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = (x + 1) % 2\nSpec == Init /\\ [][Next]_x\nProp == \\EE h : (h = 0) /\\ [](h \\in {0, 1}) /\\ [][h' = h]_h /\\ [](h = x)\n====\n",
    )
    .expect("write tla");
    fs::write(
        dir.join("BadRef.cfg"),
        "SPECIFICATION Spec\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n",
    )
    .expect("write cfg");

    let lrat_path = dir.join("ee.lrat");
    let drat_path = dir.join("ee.drat");
    let (c1, out1, err1) = run(
        &dir,
        &[
            "--tlcrs-ext",
            "--tlcrs-proof-cert",
            lrat_path.to_str().expect("utf8"),
            "--tlcrs-llm=stdout",
            "-workers",
            "1",
            "-config",
            "BadRef.cfg",
            "BadRef.tla",
        ],
    );
    assert_eq!(c1, 13, "stdout={out1}\nstderr={err1}");
    let lrat = fs::read_to_string(&lrat_path).expect("read lrat");
    assert!(!lrat.trim().is_empty(), "empty 3a lrat");
    assert!(out1.contains("3a_lrat_verified"), "{out1}");

    let (c2, out2, err2) = run(
        &dir,
        &[
            "--tlcrs-ext",
            "--tlcrs-proof-cert",
            drat_path.to_str().expect("utf8"),
            "-workers",
            "1",
            "-config",
            "BadRef.cfg",
            "BadRef.tla",
        ],
    );
    assert_eq!(c2, 13, "stdout={out2}\nstderr={err2}");
    let drat = fs::read_to_string(&drat_path).expect("read drat");
    assert!(!drat.trim().is_empty(), "empty 3a drat");
    assert_eq!(drat.lines().last().map(str::trim), Some("0"), "{drat}");
}

#[test]
fn classic_mode_parity_unchanged_without_inductive_flag() {
    let dir = temp_dir("classic");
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

    let (code, stdout, stderr) = run(
        &dir,
        &[
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
            "-workers",
            "1",
            "-config",
            "Simple.cfg",
            "Simple.tla",
        ],
    );
    assert_eq!(code, 0, "stdout={stdout}\nstderr={stderr}");
    assert!(!stdout.contains("INDUCTIVE_"), "{stdout}");
}
