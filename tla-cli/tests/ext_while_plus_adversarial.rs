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
    let dir = std::env::temp_dir().join(format!("tlcrs-wpadv-{label}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

struct RunResult {
    code: i32,
    stdout: String,
    stderr: String,
}

fn run_ext(dir: &Path, name: &str, tla: &str, cfg: &str) -> RunResult {
    let tla_name = format!("{name}.tla");
    let cfg_name = format!("{name}.cfg");
    fs::write(dir.join(&tla_name), tla).expect("write tla");
    fs::write(dir.join(&cfg_name), cfg).expect("write cfg");
    let mut cmd = Command::new(bin());
    cmd.current_dir(dir).args([
        "--tlcrs-ext",
        "-workers",
        "1",
        "-fp",
        "0",
        "-seed",
        "1",
        "-config",
        &cfg_name,
        &tla_name,
    ]);
    cmd.env_remove("TLCRS_CHECK_MACHINE_CLOSURE");
    cmd.env_remove("TLCRS_EXT");
    let out = cmd.output().expect("run tlc-rs");
    RunResult {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

enum Harness {
    FailBeforeEnv,
    FailAfterEnv,
    SameStepBreak,
}

fn build_spec(
    name: &str,
    harness: Harness,
    fair: bool,
    extra_defs: &str,
    prop: &str,
) -> (String, String) {
    let step_def = match harness {
        Harness::FailBeforeEnv => concat!(
            "Step1 == a = 0 /\\ g = 0 /\\ h = 0 /\\ a' = 0 /\\ g' = 2 /\\ h' = 2\n",
            "Step2 == a = 0 /\\ g = 2 /\\ h = 2 /\\ a' = 2 /\\ g' = 2 /\\ h' = 2\n",
            "BadStep == a = 0 /\\ g = 0 /\\ g' = 2\n",
            "Next == Step1 \\/ Step2 \\/ (a = 2 /\\ UNCHANGED vars)\n",
        ),
        Harness::FailAfterEnv => concat!(
            "Step1 == a = 0 /\\ g = 0 /\\ h = 0 /\\ a' = 2 /\\ g' = 0 /\\ h' = 0\n",
            "Step2 == a = 2 /\\ g = 0 /\\ h = 0 /\\ a' = 2 /\\ g' = 2 /\\ h' = 2\n",
            "BadStep == a = 2 /\\ g = 0 /\\ g' = 2\n",
            "Next == Step1 \\/ Step2 \\/ (a = 2 /\\ g = 2 /\\ UNCHANGED vars)\n",
        ),
        Harness::SameStepBreak => concat!(
            "Step1 == a = 0 /\\ g = 0 /\\ h = 0 /\\ a' = 2 /\\ g' = 2 /\\ h' = 2\n",
            "BadStep == a = 0 /\\ g = 0 /\\ g' = 2\n",
            "Next == Step1 \\/ (a = 2 /\\ UNCHANGED vars)\n",
        ),
    };
    let spec_line = if fair {
        "Spec == Init /\\ [][Next]_vars /\\ WF_vars(Step1) /\\ WF_vars(Next)"
    } else {
        "Spec == Init /\\ [][Next]_vars"
    };
    let tla = format!(
        "---- MODULE {name} ----\n\
         EXTENDS Naturals\n\
         VARIABLES a, g, h\n\
         vars == <<a, g, h>>\n\
         Init == a = 0 /\\ g = 0 /\\ h = 0\n\
         {step_def}\
         {spec_line}\n\
         {extra_defs}\n\
         Prop == {prop}\n\
         ====\n"
    );
    let cfg = "SPECIFICATION Spec\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n".to_string();
    (tla, cfg)
}

#[test]
fn closure_matrix_exact_pass_and_fail_with_and_without_wf() {
    let cases: &[(&str, &str, &str, i32, i32, i32)] = &[
        ("control_box", "", "[](a < 2) -+-> [](g < 2)", 13, 0, 13),
        (
            "not_diamond_rhs",
            "",
            "[](a < 2) -+-> ~<>(g >= 2)",
            13,
            0,
            13,
        ),
        (
            "not_diamond_both",
            "",
            "~<>(a >= 2) -+-> ~<>(g >= 2)",
            13,
            0,
            13,
        ),
        (
            "double_not_box",
            "",
            "[](a < 2) -+-> ~~[](g < 2)",
            13,
            0,
            13,
        ),
        (
            "demorgan_not_disj",
            "",
            "[](a < 2) -+-> ~(~[](g < 2) \\/ ~[](h < 2))",
            13,
            0,
            13,
        ),
        (
            "not_diamond_action",
            "",
            "[](a < 2) -+-> ~<><<BadStep>>_vars",
            13,
            0,
            13,
        ),
        (
            "disj_both_fail",
            "",
            "[](a < 2) -+-> ([](g < 2) \\/ [](h < 2))",
            13,
            0,
            13,
        ),
        (
            "disj_second_holds",
            "",
            "[](a < 2) -+-> ([](g < 2) \\/ [](h < 5))",
            0,
            0,
            0,
        ),
        (
            "disj_not_diamond",
            "",
            "[](a < 2) -+-> (~<>(g >= 2) \\/ ~<>(h >= 2))",
            13,
            0,
            13,
        ),
        (
            "implies_true_init",
            "",
            "[](a < 2) -+-> ((a = 0) => [](g < 2))",
            13,
            0,
            13,
        ),
        (
            "implies_false_init",
            "",
            "[](a < 2) -+-> ((a = 9) => [](g < 2))",
            0,
            0,
            0,
        ),
        (
            "implies_diamond_lhs",
            "",
            "[](a < 2) -+-> (<>(g >= 2) => [](h < 2))",
            13,
            0,
            13,
        ),
        (
            "chained_top_guards_true",
            "",
            "(a = 0) => ((h = 0) => ([](a < 2) -+-> [](g < 2)))",
            13,
            0,
            13,
        ),
        (
            "chained_top_guards_false",
            "",
            "(a = 0) => ((h = 9) => ([](a < 2) -+-> [](g < 2)))",
            0,
            0,
            0,
        ),
        (
            "always_suffix_guard_true",
            "",
            "[]((a = 0) => ([](a < 2) -+-> [](g < 2)))",
            13,
            0,
            13,
        ),
        (
            "always_suffix_guard_false",
            "",
            "[]((a = 9) => ([](a < 2) -+-> [](g < 2)))",
            0,
            0,
            0,
        ),
        (
            "bf_inside_rhs",
            "",
            "[](a < 2) -+-> (\\A k \\in {2, 3} : [](g < k))",
            13,
            0,
            13,
        ),
        (
            "be_inside_rhs_fail",
            "",
            "[](a < 2) -+-> (\\E k \\in {1, 2} : [](g < k))",
            13,
            0,
            13,
        ),
        (
            "be_inside_rhs_pass",
            "",
            "[](a < 2) -+-> (\\E k \\in {1, 5} : [](g < k))",
            0,
            0,
            0,
        ),
        (
            "bf_top_level_pass_after",
            "",
            "\\A k \\in {1, 2} : ([](a < k) -+-> [](g < 2))",
            13,
            0,
            13,
        ),
        (
            "bf_top_level_k3_fails",
            "",
            "\\A k \\in {2, 3} : ([](a < k) -+-> [](g < 2))",
            13,
            13,
            13,
        ),
        (
            "not_be_diamond",
            "",
            "[](a < 2) -+-> ~(\\E k \\in {2, 3} : <>(g >= k))",
            13,
            0,
            13,
        ),
        (
            "param_op_top",
            "Guard(k) == [](a < k) -+-> [](g < k)",
            "Guard(2)",
            13,
            0,
            13,
        ),
        (
            "param_op_rhs",
            "Safe(k) == [](g < k)",
            "[](a < 2) -+-> Safe(2)",
            13,
            0,
            13,
        ),
        (
            "leadto_false",
            "",
            "[](a < 2) -+-> ((g >= 2) ~> FALSE)",
            13,
            0,
            13,
        ),
        (
            "ite_true_branch",
            "",
            "[](a < 2) -+-> (IF a = 0 THEN [](g < 2) ELSE [](h < 5))",
            13,
            0,
            13,
        ),
        (
            "ite_false_branch",
            "",
            "[](a < 2) -+-> (IF a = 9 THEN [](g < 2) ELSE [](h < 5))",
            0,
            0,
            0,
        ),
        ("diamond_false", "", "[](a < 2) -+-> <>FALSE", 13, 13, 13),
        (
            "box_diamond_false",
            "",
            "[](a < 2) -+-> []<>FALSE",
            13,
            13,
            13,
        ),
        (
            "diamond_box_false",
            "",
            "[](a < 2) -+-> <>[]FALSE",
            13,
            13,
            13,
        ),
        (
            "false_arrow_diamond_false",
            "",
            "FALSE -+-> <>FALSE",
            13,
            13,
            13,
        ),
        (
            "false_arrow_diamond_sat",
            "",
            "FALSE -+-> <>(a = 9)",
            0,
            0,
            0,
        ),
        (
            "false_arrow_box_init_fail",
            "",
            "FALSE -+-> [](g < 0)",
            13,
            13,
            13,
        ),
        (
            "false_arrow_box_init_ok",
            "",
            "FALSE -+-> [](g < 5)",
            0,
            0,
            0,
        ),
    ];

    let dir = temp_dir("matrix");
    for (idx, &(label, extra, prop, exp_before, exp_after, exp_same)) in cases.iter().enumerate() {
        for fair in [false, true] {
            for (h_tag, harness, expected) in [
                ("B", Harness::FailBeforeEnv, exp_before),
                ("A", Harness::FailAfterEnv, exp_after),
                ("S", Harness::SameStepBreak, exp_same),
            ] {
                let f_tag = if fair { "F" } else { "U" };
                let mod_name = format!("M{idx}{h_tag}{f_tag}");
                let (tla, cfg) = build_spec(&mod_name, harness, fair, extra, prop);
                let res = run_ext(&dir, &mod_name, &tla, &cfg);
                assert_eq!(
                    res.code, expected,
                    "case={label} harness={h_tag} fair={fair} prop={prop}\nstdout:\n{}\nstderr:\n{}",
                    res.stdout, res.stderr
                );
            }
        }
    }
}

#[test]
fn liveness_disjunct_and_box_diamond_pass_under_wf() {
    let dir = temp_dir("live-ok");
    let cases = [
        ("LiveDisj", "[](a < 2) -+-> ([](g < 2) \\/ <>(a = 2))"),
        ("BoxDiamond", "[](a < 2) -+-> [](<>(a = 2))"),
    ];
    for (name, prop) in cases {
        let (tla, cfg) = build_spec(name, Harness::FailBeforeEnv, true, "", prop);
        let res = run_ext(&dir, name, &tla, &cfg);
        assert_eq!(
            res.code, 0,
            "case={name} prop={prop}\nstdout:\n{}\nstderr:\n{}",
            res.stdout, res.stderr
        );
    }
}

#[test]
fn unsupported_temporal_closures_refused_never_silent_green() {
    let dir = temp_dir("refuse");
    let cases = [
        ("BoxImpliesBox", "[](a < 2) -+-> []((g = 0) => [](g < 2))"),
        ("BoxDisjBox", "[](a < 2) -+-> []((g < 2) \\/ [](h < 2))"),
        (
            "LiveHypImpliesArrow",
            "<>(a = 2) => ([](a < 2) -+-> [](g < 2))",
        ),
        (
            "LeftNestedArrow",
            "([](a < 2) -+-> [](h < 2)) -+-> [](g < 2)",
        ),
        ("NegLeadto", "[](a < 2) -+-> ~((g = 0) ~> (a = 2))"),
        ("BareActionRhs", "[](a < 2) -+-> (g' = g)"),
        ("DiamondTempConj", "[](a < 2) -+-> <>(g = 0 /\\ [](g < 2))"),
        ("NegWf", "[](a < 2) -+-> ~WF_vars(Next)"),
        ("EquivTemporal", "[](a < 2) -+-> ([](g < 2) <=> [](h < 5))"),
        (
            "NestedGuardedBox",
            "[]((a = 0) => [](([](a < 2) -+-> [](g < 2))))",
        ),
    ];
    for (name, prop) in cases {
        for fair in [false, true] {
            let mod_name = if fair {
                format!("{name}F")
            } else {
                format!("{name}U")
            };
            let (tla, cfg) = build_spec(&mod_name, Harness::FailBeforeEnv, fair, "", prop);
            let res = run_ext(&dir, &mod_name, &tla, &cfg);
            assert_ne!(
                res.code, 0,
                "SILENT FALSE GREEN on {name} (fair={fair}) prop={prop}\nstdout:\n{}\nstderr:\n{}",
                res.stdout, res.stderr
            );
            assert!(
                res.stdout.contains("cannot handle the temporal formula")
                    || res.stderr.contains("cannot handle the temporal formula")
                    || res.stdout.contains("Parsing or semantic analysis failed"),
                "expected refusal diagnostic on {name} (fair={fair})\nstdout:\n{}\nstderr:\n{}",
                res.stdout,
                res.stderr
            );
        }
    }
}

#[test]
fn classic_mode_triple_negation_temporal_implication_parity() {
    let dir = temp_dir("classic-neg");
    let (tla, cfg) = build_spec(
        "ClassicNeg",
        Harness::FailAfterEnv,
        false,
        "",
        "(~<>(a >= 2)) => (~<>(g >= 2))",
    );
    fs::write(dir.join("ClassicNeg.tla"), &tla).expect("write tla");
    fs::write(dir.join("ClassicNeg.cfg"), &cfg).expect("write cfg");
    let mut cmd = Command::new(bin());
    cmd.current_dir(&dir).args([
        "-workers",
        "1",
        "-fp",
        "0",
        "-seed",
        "1",
        "-config",
        "ClassicNeg.cfg",
        "ClassicNeg.tla",
    ]);
    cmd.env_remove("TLCRS_CHECK_MACHINE_CLOSURE");
    cmd.env_remove("TLCRS_EXT");
    let out = cmd.output().expect("run classic tlc-rs");
    assert_eq!(
        out.status.code().unwrap_or(-1),
        0,
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn safety_hypothesis_implies_arrow_checked_soundly() {
    let dir = temp_dir("safe-hyp");
    let prop = "[](a < 2) => ([](a < 2) -+-> [](g < 2))";
    let cases = [
        ("SafeHypBU", Harness::FailBeforeEnv, false, 13),
        ("SafeHypBF", Harness::FailBeforeEnv, true, 0),
        ("SafeHypAU", Harness::FailAfterEnv, false, 0),
    ];
    for (name, harness, fair, expected) in cases {
        let (tla, cfg) = build_spec(name, harness, fair, "", prop);
        let res = run_ext(&dir, name, &tla, &cfg);
        assert_eq!(
            res.code, expected,
            "case={name} fair={fair}\nstdout:\n{}\nstderr:\n{}",
            res.stdout, res.stderr
        );
    }
}
