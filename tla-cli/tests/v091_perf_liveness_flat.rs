use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

struct CaseDir {
    dir: PathBuf,
}

impl CaseDir {
    fn new(label: &str, tla: &str, cfg: &str) -> CaseDir {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("v091-pr1-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create test folder");
        fs::write(dir.join("Spec.tla"), tla).expect("write tla");
        fs::write(dir.join("Spec.cfg"), cfg).expect("write cfg");
        CaseDir { dir }
    }

    fn run(&self, extra_args: &[&str], engine: Option<&str>) -> (Option<i32>, String, String) {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_tlc-rs"));
        cmd.current_dir(&self.dir).args([
            "-fp",
            "0",
            "-seed",
            "1",
            "-noGenerateSpecTE",
            "-config",
            "Spec.cfg",
        ]);
        cmd.args(extra_args);
        cmd.arg("Spec.tla");
        for (name, _) in std::env::vars() {
            if name.starts_with("TLCRS_") {
                cmd.env_remove(name);
            }
        }
        if let Some(eng) = engine {
            cmd.env("TLCRS_ENGINE", eng);
        }
        let out = cmd.output().expect("run tlc-rs");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }
}

impl Drop for CaseDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn distinct_states(stdout: &str) -> Option<u64> {
    for line in stdout.lines() {
        if let Some(idx) = line.find("distinct states found") {
            let prefix = &line[..idx];
            if let Some(num) = prefix.split_whitespace().last() {
                if let Ok(parsed) = num.replace(',', "").parse::<u64>() {
                    return Some(parsed);
                }
            }
        }
    }
    None
}

#[test]
fn symmetry_safety_property_with_wf_matches_classic_and_catches_violation() {
    let tla_ok = r#"---- MODULE Spec ----
EXTENDS Naturals, TLC
CONSTANTS A
VARIABLE x
vars == <<x>>
Sym == Permutations(A)
Init == x = [a \in A |-> 0]
Step == \E a \in A : x[a] < 2 /\ x' = [x EXCEPT ![a] = @ + 1]
Next == Step \/ UNCHANGED vars
Spec == Init /\ [][Next]_vars /\ WF_vars(Step)
Monotonic == LET ok == \A a \in A : x'[a] >= x[a] IN [][ok]_vars
====
"#;
    let cfg = "SPECIFICATION Spec\nCONSTANTS A = {a1, a2, a3}\nSYMMETRY Sym\nPROPERTY Monotonic\n";
    let case_ok = CaseDir::new("sym-safety-ok", tla_ok, cfg);
    let (def_rc, def_out, def_err) = case_ok.run(&["-workers", "1"], None);
    let (cls_rc, cls_out, cls_err) = case_ok.run(
        &[
            "-workers",
            "1",
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
        ],
        Some("interp"),
    );
    assert_eq!(def_rc, Some(0), "default failed:\n{def_out}\n{def_err}");
    assert_eq!(cls_rc, Some(0), "classic failed:\n{cls_out}\n{cls_err}");
    assert_eq!(distinct_states(&def_out), distinct_states(&cls_out));

    let tla_bad = r#"---- MODULE Spec ----
EXTENDS Naturals, TLC
CONSTANTS A
VARIABLE x
vars == <<x>>
Sym == Permutations(A)
Init == x = [a \in A |-> 0]
Step == \E a \in A : x' = [x EXCEPT ![a] = (x[a] + 1) % 2]
Next == Step \/ UNCHANGED vars
Spec == Init /\ [][Next]_vars /\ WF_vars(Step)
Monotonic == LET ok == \A a \in A : x'[a] >= x[a] IN [][ok]_vars
====
"#;
    let case_bad = CaseDir::new("sym-safety-bad", tla_bad, cfg);
    let (bad_rc, bad_out, bad_err) = case_bad.run(&["-workers", "1"], None);
    assert_eq!(
        bad_rc,
        Some(13),
        "expected action property violation exit 13:\n{bad_out}\n{bad_err}"
    );
    assert!(
        bad_out.contains("Action property Monotonic is violated."),
        "expected action property diagnostic:\n{bad_out}\n{bad_err}"
    );
}

#[test]
fn symmetry_liveness_ok_and_violation_hold_under_serial_and_parallel() {
    let tla_ok = r#"---- MODULE Spec ----
EXTENDS TLC
CONSTANTS P
VARIABLE done
vars == <<done>>
Sym == Permutations(P)
Init == done = {}
Mark(p) == p \notin done /\ done' = done \cup {p}
Next == (\E p \in P : Mark(p)) \/ UNCHANGED vars
Spec == Init /\ [][Next]_vars /\ \A p \in P : WF_vars(Mark(p))
EventuallyAll == <>(done = P)
====
"#;
    let cfg = "SPECIFICATION Spec\nCONSTANTS P = {p1, p2}\nSYMMETRY Sym\nPROPERTY EventuallyAll\n";
    let case_ok = CaseDir::new("sym-live-ok", tla_ok, cfg);
    for workers in ["1", "2"] {
        let (rc, out, err) = case_ok.run(&["-workers", workers], None);
        assert_eq!(rc, Some(0), "workers={workers}:\n{out}\n{err}");
    }

    let tla_bad = r#"---- MODULE Spec ----
EXTENDS TLC
CONSTANTS P
VARIABLE done
vars == <<done>>
Sym == Permutations(P)
Init == done = {}
Mark(p) == p \notin done /\ done' = done \cup {p}
Next == (\E p \in P : Mark(p)) \/ UNCHANGED vars
Spec == Init /\ [][Next]_vars
EventuallyAll == <>(done = P)
====
"#;
    let case_bad = CaseDir::new("sym-live-bad", tla_bad, cfg);
    for workers in ["1", "2"] {
        let (rc, out, err) = case_bad.run(&["-workers", workers], None);
        assert_eq!(rc, Some(13), "workers={workers}:\n{out}\n{err}");
    }
}

#[test]
fn flat_compile_caps_large_subset_quantifiers_and_matches_classic() {
    let tla_split = r#"---- MODULE Spec ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x > 5 /\ \E p \in SUBSET (1..22) : x' = 1
====
"#;
    let cfg = "INIT Init\nNEXT Next\n";
    let case_split = CaseDir::new("flat-split-bound", tla_split, cfg);
    let t0 = Instant::now();
    let (def_rc, def_out, def_err) = case_split.run(&["-workers", "1", "-deadlock"], None);
    let elapsed = t0.elapsed();
    let (cls_rc, cls_out, cls_err) = case_split.run(
        &[
            "-workers",
            "1",
            "-deadlock",
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
        ],
        Some("interp"),
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "SplitBound took {elapsed:?} in default mode"
    );
    assert_eq!(
        def_rc, cls_rc,
        "def:\n{def_out}\n{def_err}\ncls:\n{cls_out}\n{cls_err}"
    );
    assert_eq!(distinct_states(&def_out), distinct_states(&cls_out));

    let tla_forall = r#"---- MODULE Spec ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == /\ x' = x + 1
        /\ x < 2
Inv == (x = 0) \/ (\A s \in SUBSET (1..19) : s # {})
====
"#;
    let cfg_forall = "INIT Init\nNEXT Next\nINVARIANT Inv\n";
    let case_forall = CaseDir::new("flat-forall-subset", tla_forall, cfg_forall);
    let t1 = Instant::now();
    let (def_rc2, def_out2, def_err2) = case_forall.run(&["-workers", "1", "-deadlock"], None);
    let elapsed2 = t1.elapsed();
    let (cls_rc2, cls_out2, cls_err2) = case_forall.run(
        &[
            "-workers",
            "1",
            "-deadlock",
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
        ],
        Some("interp"),
    );
    assert!(
        elapsed2 < Duration::from_secs(5),
        "ForallSubset took {elapsed2:?} in default mode"
    );
    assert_eq!(
        def_rc2, cls_rc2,
        "def:\n{def_out2}\n{def_err2}\ncls:\n{cls_out2}\n{cls_err2}"
    );
    assert_eq!(def_rc2, Some(12));
}

#[test]
fn fa_guard_in_let_preserves_reorder_soundness_and_action_fcn_semantics() {
    let tla_ooo = r#"---- MODULE Spec ----
EXTENDS Naturals
VARIABLES f, x, y
Init == f = [i \in {1, 2} |-> i = 1] /\ x = 0 /\ y = 0
Next ==
    LET k == 1
    IN /\ f[k]
       /\ y' = x' + 1
       /\ x' \in {1, 2}
       /\ f' = f
====
"#;
    let cfg = "INIT Init\nNEXT Next\n";
    let case_ooo = CaseDir::new("fa-let-ooo", tla_ooo, cfg);
    let (rc, out, err) = case_ooo.run(&["-workers", "1", "-deadlock"], None);
    assert_eq!(rc, Some(0), "fa_let_ooo:\n{out}\n{err}");
    assert_eq!(distinct_states(&out), Some(3));

    let tla_action_fa = r#"---- MODULE Spec ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next ==
    LET act == [i \in {1} |-> x' = i]
    IN /\ act[1]
       /\ x' = 1
====
"#;
    let case_act = CaseDir::new("fa-action-lambda", tla_action_fa, cfg);
    let (rc2, out2, err2) = case_act.run(&["-workers", "1", "-deadlock"], None);
    assert_eq!(rc2, Some(0), "fa_action_fa:\n{out2}\n{err2}");
    assert_eq!(distinct_states(&out2), Some(2));
}
