use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct CaseDir {
    dir: PathBuf,
}

impl CaseDir {
    fn new(label: &str, tla: &str, cfg: &str) -> CaseDir {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("v091-pr3-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create test folder");
        fs::write(dir.join("Spec.tla"), tla).expect("write tla");
        fs::write(dir.join("Spec.cfg"), cfg).expect("write cfg");
        CaseDir { dir }
    }

    fn run(&self, extra_args: &[&str], engine: Option<&str>) -> (Option<i32>, String, String) {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_tlc-rs"));
        cmd.current_dir(&self.dir).args([
            "-workers",
            "1",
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

    fn run_classic(&self) -> (Option<i32>, String, String) {
        self.run(
            &[
                "--tlcrs-ext=off",
                "--tlcrs-check-machine-closure=off",
                "--tlcrs-audit=off",
            ],
            Some("interp"),
        )
    }
}

impl Drop for CaseDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn level_arg_op_in_leads_to_passes_without_tautology_error() {
    let tla = "\
---- MODULE Spec ----
EXTENDS Integers
VARIABLE x
Init == x = 0
Next == x' = (x + 1) % 2
Spec == Init /\\ [][Next]_x /\\ WF_x(Next)
Op(L) == L /\\ FALSE
Prop == Op(x = 0) ~> (x = 9)
====
";
    let cfg = "SPECIFICATION Spec\nPROPERTY Prop\n";
    let case = CaseDir::new("level-arg", tla, cfg);
    let (code, stdout, stderr) = case.run(&[], None);
    assert_eq!(code, Some(0), "stdout:\n{stdout}\nstderr:\n{stderr}");
    let (classic, c_out, c_err) = case.run_classic();
    assert_eq!(classic, Some(0), "stdout:\n{c_out}\nstderr:\n{c_err}");
}
#[test]
fn eager_leads_and_box_leads_short_circuit_false_guard() {
    let eager_tla = "\
---- MODULE Spec ----
EXTENDS Integers, Sequences
VARIABLES x, b
Init == x = 0 /\\ b = FALSE
Next == x < 2 /\\ x' = x + 1 /\\ b' = FALSE
Spec == Init /\\ [][Next]_<<x, b>>
Prop == []b ~> (Head(<<>>) = x)
====
";
    let cfg = "SPECIFICATION Spec\nPROPERTY Prop\n";
    let case = CaseDir::new("eager-leads", eager_tla, cfg);
    let (code, stdout, stderr) = case.run(&[], None);
    assert_eq!(code, Some(11), "stdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(
        !stdout.contains("unexpected exception"),
        "stdout:\n{stdout}"
    );

    let box_tla = "\
---- MODULE Spec ----
EXTENDS Integers
VARIABLE x
Init == x = 0
Next == FALSE
Spec == Init /\\ [][Next]_x
Prop == []((x = 99) ~> (<<1>>[x + 2] = 1))
====
";
    let box_case = CaseDir::new("box-leads", box_tla, cfg);
    let (code, stdout, stderr) = box_case.run(&[], None);
    assert_eq!(code, Some(11), "stdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(
        !stdout.contains("unexpected exception"),
        "stdout:\n{stdout}"
    );
}

#[test]
fn if_prop_lazy_guard_and_runtime_error_abort() {
    let safe_tla = "\
---- MODULE Spec ----
EXTENDS Integers
VARIABLE x
Init == x = 0
Next == FALSE
Spec == Init /\\ [][Next]_x
Prop == IF x = 1 THEN <>(<<1>>[x + 2] = 1) ELSE TRUE
====
";
    let cfg = "SPECIFICATION Spec\nPROPERTY Prop\n";
    let safe_case = CaseDir::new("if-prop-safe", safe_tla, cfg);
    let (code, stdout, stderr) = safe_case.run(&[], None);
    assert_eq!(code, Some(11), "stdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(
        !stdout.contains("unexpected exception"),
        "stdout:\n{stdout}"
    );

    let err_tla = "\
---- MODULE Spec ----
EXTENDS Integers
VARIABLE x
Init == x = 0
Next == x < 3 /\\ x' = x + 1
Spec == Init /\\ [][Next]_x
Prop == IF x = 0 THEN <>(x = 9) /\\ [](x < 2 \\/ <<1>>[x] = 1) ELSE FALSE
====
";
    let err_case = CaseDir::new("if-prop-err", err_tla, cfg);
    let (code, stdout, stderr) = err_case.run(&[], None);
    assert_eq!(code, Some(255), "stdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(
        !stdout.contains("Temporal property Prop was violated"),
        "stdout:\n{stdout}"
    );
}

#[test]
fn unchanged_let_label_and_enabled_resolve_variables() {
    let tla = "\
---- MODULE Spec ----
EXTENDS Integers
VARIABLE x
Init == x = 0
StepLet == UNCHANGED (LET v == x IN v)
StepLabel == UNCHANGED (L :: x)
Next == (ENABLED StepLet) /\\ (StepLet \\/ StepLabel)
Spec == Init /\\ [][Next]_x
====
";
    let cfg = "SPECIFICATION Spec\n";
    let case = CaseDir::new("unchanged-let", tla, cfg);
    let (code, stdout, stderr) = case.run(&[], None);
    assert_eq!(code, Some(0), "stdout:\n{stdout}\nstderr:\n{stderr}");
    let (classic, c_out, c_err) = case.run_classic();
    assert_eq!(classic, Some(0), "stdout:\n{c_out}\nstderr:\n{c_err}");
}

#[test]
fn box_box_labeled_box_and_labelled_false_classify_as_safety_or_trivial() {
    let box_tla = "\
---- MODULE Spec ----
EXTENDS Integers
VARIABLE x
Init == x = 0
Next == x' = <<1, 2>>[x + 1]
Spec == Init /\\ [][Next]_x
Prop == [][] (x < 1)
====
";
    let cfg = "SPECIFICATION Spec\nPROPERTY Prop\n";
    let box_case = CaseDir::new("box-box", box_tla, cfg);
    let (code, stdout, stderr) = box_case.run(&[], None);
    assert_eq!(code, Some(12), "stdout:\n{stdout}\nstderr:\n{stderr}");

    let lbl_tla = "\
---- MODULE Spec ----
EXTENDS Integers
VARIABLE x
Init == x = 0
Next == x' = <<1, 2>>[x + 1]
Spec == Init /\\ [][Next]_x
Prop == L :: [](x < 1)
====
";
    let lbl_case = CaseDir::new("labeled-box", lbl_tla, cfg);
    let (code, stdout, stderr) = lbl_case.run(&[], None);
    assert_eq!(code, Some(75), "stdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(
        stdout.contains("Implied-temporal checking"),
        "stdout:\n{stdout}"
    );
    assert!(
        !stdout.contains("Invariant Prop is violated"),
        "stdout:\n{stdout}"
    );

    let false_tla = "\
---- MODULE Spec ----
VARIABLE x
Spec == L :: FALSE
====
";
    let false_case = CaseDir::new("labelled-false", false_tla, "SPECIFICATION Spec\n");
    let (code, stdout, stderr) = false_case.run(&[], None);
    assert_eq!(code, Some(151), "stdout:\n{stdout}\nstderr:\n{stderr}");
}

#[test]
fn empty_range_next_action_reports_deadlock_not_missing_next() {
    let tla = "\
---- MODULE Spec ----
VARIABLE x
Init == x = 0
Next == \\E f \\in [STRING -> {}] : x' = 1
====
";
    let cfg = "INIT Init\nNEXT Next\n";
    let case = CaseDir::new("empty-range-next", tla, cfg);
    let (code, stdout, stderr) = case.run(&[], None);
    assert_eq!(code, Some(11), "stdout:\n{stdout}\nstderr:\n{stderr}");
}

#[test]
fn spec_implies_temporal_exists_accepts_positive_polarity_and_rejects_negative() {
    let tla = "\
---- MODULE Spec ----
EXTENDS Integers
VARIABLE x
Init == x = 0
Next == x' = 1 - x
Spec == Init /\\ [][Next]_x
Inner == \\EE h : h = x /\\ [][h' = x']_h
PropImplies == Spec => Inner
PropNeg == ~Inner
PropBox == []Inner
PropDisj == (x = 99) \\/ Inner
====
";
    let ok_case = CaseDir::new(
        "ee-pol-implies",
        tla,
        "SPECIFICATION Spec\nPROPERTY PropImplies\n",
    );
    let (code, stdout, stderr) = ok_case.run(&[], None);
    assert_eq!(code, Some(0), "stdout:\n{stdout}\nstderr:\n{stderr}");
    let (classic, c_out, c_err) = ok_case.run_classic();
    assert_eq!(classic, Some(255), "stdout:\n{c_out}\nstderr:\n{c_err}");

    for (label, prop) in [
        ("ee-pol-neg", "PropNeg"),
        ("ee-pol-box", "PropBox"),
        ("ee-pol-disj", "PropDisj"),
    ] {
        let bad = CaseDir::new(
            label,
            tla,
            &format!("SPECIFICATION Spec\nPROPERTY {prop}\n"),
        );
        let (code, stdout, stderr) = bad.run(&[], None);
        assert_eq!(
            code,
            Some(255),
            "{prop} stdout:\n{stdout}\nstderr:\n{stderr}"
        );
    }
}

#[test]
fn while_plus_follows_specifying_systems_safety_closure_semantics() {
    let tla = "\
---- MODULE Spec ----
EXTENDS Integers
VARIABLE x
Init == x = 0
Next == (x < 2 /\\ x' = x + 1) \\/ (x = 2 /\\ UNCHANGED x)
Spec == Init /\\ [][Next]_x /\\ WF_x(Next)
FalseEv9 == FALSE -+-> <>(x = 9)
TrueEv1 == TRUE -+-> <>(x = 1)
TrueEv9 == TRUE -+-> <>(x = 9)
====
";
    let c1 = CaseDir::new(
        "wp-false-ev9",
        tla,
        "SPECIFICATION Spec\nPROPERTY FalseEv9\n",
    );
    let (code, stdout, stderr) = c1.run(&[], None);
    assert_eq!(code, Some(0), "stdout:\n{stdout}\nstderr:\n{stderr}");

    let c2 = CaseDir::new("wp-true-ev1", tla, "SPECIFICATION Spec\nPROPERTY TrueEv1\n");
    let (code, stdout, stderr) = c2.run(&[], None);
    assert_eq!(code, Some(0), "stdout:\n{stdout}\nstderr:\n{stderr}");

    let c3 = CaseDir::new("wp-true-ev9", tla, "SPECIFICATION Spec\nPROPERTY TrueEv9\n");
    let (code, stdout, stderr) = c3.run(&[], None);
    assert_eq!(code, Some(13), "stdout:\n{stdout}\nstderr:\n{stderr}");
}
