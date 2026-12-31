use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("tlcrs-w4c-{prefix}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn write(&self, name: &str, body: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, body).unwrap();
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_tlc-rs")
}

fn find_lean() -> Option<PathBuf> {
    if let Ok(output) = Command::new("which").arg("lean").output() {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !text.is_empty() {
                return Some(PathBuf::from(text));
            }
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let elan = PathBuf::from(home).join(".elan").join("bin").join("lean");
        if elan.is_file() {
            return Some(elan);
        }
    }
    let fallback = PathBuf::from("/opt/homebrew/bin/lean");
    fallback.is_file().then_some(fallback)
}

fn check_with_lean(lean_path: &PathBuf, content: &str) {
    assert!(!content.contains("sorry"), "{content}");
    assert!(!content.contains("axiom "), "{content}");
    if let Some(lean_bin) = find_lean() {
        let out = Command::new(lean_bin).arg(lean_path).output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "lean failed: {err}\n{content}");
        assert!(err.is_empty(), "lean warnings: {err}\n{content}");
    }
}

#[test]
fn semantic_lean4_discharges_inductive_scalar_safety() {
    let dir = TempDir::new("inductive");
    let spec = dir.write(
        "ScalarSafety.tla",
        "---- MODULE ScalarSafety ----\n\
         EXTENDS Integers\n\
         VARIABLES phase, armed, mode\n\
         vars == <<phase, armed, mode>>\n\
         Init == phase = 0 /\\ armed = FALSE /\\ mode = \"idle\"\n\
         Next ==\n\
           \\/ (phase = 0 /\\ phase' = 1 /\\ armed' = TRUE /\\ mode' = \"run\")\n\
           \\/ (phase = 1 /\\ phase' = 0 /\\ armed' = FALSE /\\ UNCHANGED mode)\n\
           \\/ (phase = 1 /\\ UNCHANGED vars)\n\
         Spec == Init /\\ [][Next]_vars\n\
         TypeOK == phase \\in 0..1 /\\ armed \\in BOOLEAN /\\ mode \\in {\"idle\", \"run\"}\n\
         ====\n",
    );
    let cfg = dir.write(
        "ScalarSafety.cfg",
        "SPECIFICATION Spec\nINVARIANT TypeOK\nCHECK_DEADLOCK FALSE\n",
    );
    let lean_path = dir.0.join("ScalarSafety.lean");
    let out = Command::new(bin())
        .args([
            "--tlcrs-ontology",
            "--tlcrs-trace-json=stdout",
            "--tlcrs-ontology-lean",
            lean_path.to_str().unwrap(),
            "-config",
            cfg.to_str().unwrap(),
            spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(6),
        "stdout={stdout}\nstderr={stderr}"
    );
    assert!(stdout.contains("\"lean_discharged_count\":2"), "{stdout}");
    assert!(stdout.contains("\"lean_pending_count\":0"), "{stdout}");
    assert!(stdout.contains("\"proof\":false"), "{stdout}");

    let lean = fs::read_to_string(&lean_path).unwrap();
    assert!(lean.contains("phase : Int"), "{lean}");
    assert!(lean.contains("armed : Bool"), "{lean}");
    assert!(lean.contains("mode : String"), "{lean}");
    assert!(lean.contains("def specInit"), "{lean}");
    assert!(lean.contains("def specNext"), "{lean}");
    assert!(lean.contains("theorem concreteProofObligations"), "{lean}");
    assert!(
        lean.contains("theorem concrete_safety_TypeOK_proved"),
        "{lean}"
    );
    check_with_lean(&lean_path, &lean);
}

#[test]
fn semantic_lean4_discharges_concrete_refinement_proof() {
    let dir = TempDir::new("refinement");
    dir.write(
        "AbsCount.tla",
        "---- MODULE AbsCount ----\n\
         EXTENDS Integers\n\
         VARIABLE a\n\
         Init == a = 0\n\
         Next == a' = a + 1 \\/ a' = a\n\
         ====\n",
    );
    let spec = dir.write(
        "ImplCount.tla",
        "---- MODULE ImplCount ----\n\
         EXTENDS Integers\n\
         VARIABLES x, flag\n\
         Abs == INSTANCE AbsCount WITH a <- x\n\
         Init == x = 0 /\\ flag = FALSE\n\
         Next == (x' = x + 1 /\\ flag' = TRUE) \\/ (x' = x /\\ flag' = FALSE)\n\
         TypeOK == x \\in Nat /\\ flag \\in BOOLEAN\n\
         ====\n",
    );
    let cfg = dir.write(
        "ImplCount.cfg",
        "INIT Init\nNEXT Next\nINVARIANT TypeOK\nCHECK_DEADLOCK FALSE\n",
    );
    let lean_path = dir.0.join("ImplCount.lean");
    let out = Command::new(bin())
        .args([
            "--tlcrs-ontology",
            "--tlcrs-trace-json=stdout",
            "--tlcrs-ontology-lean",
            lean_path.to_str().unwrap(),
            "-config",
            cfg.to_str().unwrap(),
            spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{stdout}");
    assert!(stdout.contains("\"lean_discharged_count\":4"), "{stdout}");
    assert!(stdout.contains("\"lean_pending_count\":0"), "{stdout}");

    let lean = fs::read_to_string(&lean_path).unwrap();
    assert!(
        lean.contains("def concreteRefinement_AbsCount_Abs"),
        "{lean}"
    );
    assert!(
        lean.contains("theorem concrete_refinement_preserves_reachable_AbsCount_Abs_proved"),
        "{lean}"
    );
    check_with_lean(&lean_path, &lean);
}

#[test]
fn semantic_lean4_keeps_buggy_and_non_inductive_obligations_pending() {
    let dir = TempDir::new("pending");
    let spec = dir.write(
        "BuggySpec.tla",
        "---- MODULE BuggySpec ----\n\
         EXTENDS Integers\n\
         VARIABLE x\n\
         Init == x = 0\n\
         Next == x' = x + 1\n\
         Safe == x < 3\n\
         ====\n",
    );
    let cfg = dir.write(
        "BuggySpec.cfg",
        "INIT Init\nNEXT Next\nINVARIANT Safe\nCHECK_DEADLOCK FALSE\n",
    );
    let lean_path = dir.0.join("BuggySpec.lean");
    let out = Command::new(bin())
        .args([
            "--tlcrs-ontology",
            "--tlcrs-trace-json=stdout",
            "--tlcrs-ontology-lean",
            lean_path.to_str().unwrap(),
            "-config",
            cfg.to_str().unwrap(),
            spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(6), "{stdout}");
    assert!(stdout.contains("\"lean_discharged_count\":1"), "{stdout}");
    assert!(stdout.contains("\"lean_pending_count\":1"), "{stdout}");

    let lean = fs::read_to_string(&lean_path).unwrap();
    assert!(
        lean.contains("theorem auto_init_establishes_Safe"),
        "{lean}"
    );
    assert!(!lean.contains("theorem auto_next_preserves_Safe"), "{lean}");
    assert!(!lean.contains("theorem concreteProofObligations"), "{lean}");
    check_with_lean(&lean_path, &lean);
}

#[test]
fn semantic_lean4_handles_symbolic_const_assume_case_quant_and_div() {
    let dir = TempDir::new("symbolic");
    let spec = dir.write(
        "SymConst.tla",
        "---- MODULE SymConst ----\n\
         EXTENDS Integers\n\
         CONSTANT N\n\
         ASSUME N > 0\n\
         VARIABLE x\n\
         Init == x = 0\n\
         Next == x' = CASE x < N -> x + 1 [] OTHER -> x \\div 2 + (x % 2)\n\
         Bound == \\A k \\in 0..N : k \\leq N\n\
         ====\n",
    );
    let cfg = dir.write(
        "SymConst.cfg",
        "INIT Init\nNEXT Next\nINVARIANT Bound\nCHECK_DEADLOCK FALSE\n",
    );
    let lean_path = dir.0.join("SymConst.lean");
    let out = Command::new(bin())
        .args([
            "--tlcrs-ontology",
            "--tlcrs-trace-json=stdout",
            "--tlcrs-ontology-lean",
            lean_path.to_str().unwrap(),
            "-config",
            cfg.to_str().unwrap(),
            spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(6), "{stdout}");
    assert!(stdout.contains("\"lean_discharged_count\":0"), "{stdout}");
    assert!(stdout.contains("\"lean_pending_count\":2"), "{stdout}");

    let lean = fs::read_to_string(&lean_path).unwrap();
    assert!(lean.contains("structure Constants where"), "{lean}");
    assert!(lean.contains("def specAssume"), "{lean}");
    assert!(lean.contains("Int.fdiv"), "{lean}");
    assert!(lean.contains("Int.fmod"), "{lean}");
    assert!(lean.contains("∀"), "{lean}");
    check_with_lean(&lean_path, &lean);
}

#[test]
fn semantic_lean4_fails_closed_on_compound_and_conflicting_types() {
    let dir = TempDir::new("opaque");
    let spec = dir.write(
        "OpaqueSpec.tla",
        "---- MODULE OpaqueSpec ----\n\
         EXTENDS Integers\n\
         VARIABLES s, conflict\n\
         Init == s = {1, 2} /\\ conflict = 0\n\
         Next == s' = s /\\ conflict' = TRUE\n\
         TypeOK == conflict \\in {0, 1} \\/ s \\in SUBSET {1, 2}\n\
         ====\n",
    );
    let cfg = dir.write(
        "OpaqueSpec.cfg",
        "INIT Init\nNEXT Next\nINVARIANT TypeOK\nCHECK_DEADLOCK FALSE\n",
    );
    let lean_path = dir.0.join("OpaqueSpec.lean");
    let out = Command::new(bin())
        .args([
            "--tlcrs-ontology",
            "--tlcrs-trace-json=stdout",
            "--tlcrs-ontology-lean",
            lean_path.to_str().unwrap(),
            "-config",
            cfg.to_str().unwrap(),
            spec.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(6), "{stdout}");
    assert!(stdout.contains("\"lean_discharged_count\":0"), "{stdout}");
    assert!(stdout.contains("\"lean_pending_count\":2"), "{stdout}");

    let lean = fs::read_to_string(&lean_path).unwrap();
    assert!(lean.contains("theorem safety_TypeOK"), "{lean}");
    assert!(!lean.contains("def concreteModel"), "{lean}");
    check_with_lean(&lean_path, &lean);
}

#[test]
fn classic_mode_parity_unchanged_without_ontology_flag() {
    let dir = TempDir::new("classic");
    let spec = dir.write(
        "Classic4C.tla",
        "---- MODULE Classic4C ----\n\
         EXTENDS Integers\n\
         VARIABLE x\n\
         Init == x = 0\n\
         Next == x' = 1 - x\n\
         TypeOK == x \\in {0, 1}\n\
         ====\n",
    );
    let cfg = dir.write(
        "Classic4C.cfg",
        "INIT Init\nNEXT Next\nINVARIANT TypeOK\nCHECK_DEADLOCK FALSE\n",
    );
    let out = Command::new(bin())
        .args([
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
            "-config",
            cfg.to_str().unwrap(),
            spec.to_str().unwrap(),
        ])
        .env("TLCRS_ENGINE", "interp")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{stdout}");
    assert!(
        stdout.contains("Model checking completed. No error has been found."),
        "{stdout}"
    );
}
