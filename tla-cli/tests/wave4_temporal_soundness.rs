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
    let dir = std::env::temp_dir().join(format!("tlcrs-w4-4b-{label}-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

struct RunResult {
    code: i32,
    stdout: String,
    stderr: String,
}

fn run_tlc(dir: &Path, spec: &str, cfg: &str, workers: &str, extra: &[&str]) -> RunResult {
    let mut cmd = Command::new(bin());
    cmd.current_dir(dir).args(extra).args([
        "-workers", workers, "-fp", "0", "-seed", "1", "-config", cfg, spec,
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

fn write_case(dir: &Path, name: &str, tla: &str, cfg: &str) {
    fs::write(dir.join(format!("{name}.tla")), tla).expect("write tla");
    fs::write(dir.join(format!("{name}.cfg")), cfg).expect("write cfg");
}

#[test]
fn mc_causal_diag_reports_single_culprit_and_conflicting_pair() {
    let single_tla = concat!(
        "---- MODULE McSingle ----\n",
        "EXTENDS Naturals\n",
        "VARIABLE x\n",
        "Init == x = 0\n",
        "Next == x' = 1 - x\n",
        "Spec == Init /\\ [][Next]_x /\\ <>(x = 0) /\\ <>(x = 99)\n",
        "====\n",
    );
    let cfg = "SPECIFICATION Spec\nCHECK_DEADLOCK FALSE\n";
    let dir = temp_dir("mc-single");
    write_case(&dir, "McSingle", single_tla, cfg);
    for workers in ["1", "2"] {
        let r = run_tlc(
            &dir,
            "McSingle.tla",
            "McSingle.cfg",
            workers,
            &["--tlcrs-check-machine-closure"],
        );
        assert_eq!(r.code, 13, "w{workers}\n{}\n{}", r.stdout, r.stderr);
        assert!(
            r.stdout.contains("cause=individual_unsatisfiable"),
            "w{workers}\n{}",
            r.stdout
        );
        assert!(r.stdout.contains("line 6"), "w{workers}\n{}", r.stdout);
    }
    let llm = run_tlc(
        &dir,
        "McSingle.tla",
        "McSingle.cfg",
        "1",
        &["--tlcrs-check-machine-closure", "--tlcrs-llm=stdout"],
    );
    assert_eq!(llm.code, 13, "llm\n{}", llm.stdout);
    assert!(
        llm.stdout.contains("WHY\tMachine closure violated:"),
        "llm\n{}",
        llm.stdout
    );
    assert!(
        llm.stdout.contains("cause=individual_unsatisfiable"),
        "llm\n{}",
        llm.stdout
    );
    let _ = fs::remove_dir_all(&dir);

    let pair_tla = concat!(
        "---- MODULE McPair ----\n",
        "EXTENDS Naturals\n",
        "VARIABLE x\n",
        "Init == x = 0\n",
        "A == x = 0 /\\ x' = 1\n",
        "B == x = 1 /\\ x' = 0\n",
        "Next == A \\/ B\n",
        "Spec == Init /\\ [][Next]_x /\\ <>[](x = 0) /\\ <>[](x = 1) /\\ []<>(x = 0)\n",
        "====\n",
    );
    let dir2 = temp_dir("mc-pair");
    write_case(&dir2, "McPair", pair_tla, cfg);
    let json = run_tlc(
        &dir2,
        "McPair.tla",
        "McPair.cfg",
        "1",
        &["--tlcrs-check-machine-closure", "--tlcrs-trace-json=stdout"],
    );
    assert_eq!(json.code, 13, "json\n{}\n{}", json.stdout, json.stderr);
    assert!(
        json.stdout.contains("conflicting_assumptions"),
        "json\n{}",
        json.stdout
    );
    let _ = fs::remove_dir_all(&dir2);
}

#[test]
fn general_precondition_p_in_implies_box_action_and_classic_parity() {
    let tla_ok = concat!(
        "---- MODULE GenPOk ----\n",
        "EXTENDS Naturals\n",
        "VARIABLE x\n",
        "Init == x = 0\n",
        "Start == x = 0 /\\ x' = 1\n",
        "Loop == x = 1 /\\ x' = 1\n",
        "Next == Start \\/ Loop\n",
        "Spec == Init /\\ [][Next]_x\n",
        "Prop == (<><<Start>>_x) => [][Next]_x\n",
        "====\n",
    );
    let tla_bad = concat!(
        "---- MODULE GenPBad ----\n",
        "EXTENDS Naturals\n",
        "VARIABLE x\n",
        "Init == x = 0\n",
        "Start == x = 0 /\\ x' = 1\n",
        "Jump == x = 1 /\\ x' = 2\n",
        "Next == Start \\/ Jump\n",
        "OnlyOne == x = 0 /\\ x' = 1\n",
        "Spec == Init /\\ [][Next]_x\n",
        "Prop == (<><<Start>>_x) => [][OnlyOne]_x\n",
        "====\n",
    );
    let tla_box = concat!(
        "---- MODULE GenPBox ----\n",
        "EXTENDS Naturals\n",
        "VARIABLE x\n",
        "Init == x = 0\n",
        "Step == x < 2 /\\ x' = x + 1\n",
        "Spec == Init /\\ [][Step]_x\n",
        "Prop == []((<><<Step>>_x) => [][x' >= x]_x)\n",
        "====\n",
    );
    let tla_leadto = concat!(
        "---- MODULE GenPLeadTo ----\n",
        "EXTENDS Naturals\n",
        "VARIABLE x\n",
        "Init == x = 0\n",
        "Inc == x = 0 /\\ x' = 1\n",
        "Done == x = 1 /\\ x' = 1\n",
        "Next == Inc \\/ Done\n",
        "Spec == Init /\\ [][Next]_x /\\ WF_x(Inc)\n",
        "Prop == (x = 0) ~> <><<Inc>>_x\n",
        "====\n",
    );
    let cfg = "SPECIFICATION Spec\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n";

    let dir_ok = temp_dir("genp-ok");
    write_case(&dir_ok, "GenPOk", tla_ok, cfg);
    let off = run_tlc(
        &dir_ok,
        "GenPOk.tla",
        "GenPOk.cfg",
        "1",
        &[
            "--tlcrs-ext=off",
            "--tlcrs-check-machine-closure=off",
            "--tlcrs-audit=off",
        ],
    );
    assert_ne!(off.code, 0, "off\n{}", off.stdout);
    let on = run_tlc(&dir_ok, "GenPOk.tla", "GenPOk.cfg", "1", &["--tlcrs-ext"]);
    assert_eq!(on.code, 0, "on\n{}\n{}", on.stdout, on.stderr);
    let _ = fs::remove_dir_all(&dir_ok);

    let dir_bad = temp_dir("genp-bad");
    write_case(&dir_bad, "GenPBad", tla_bad, cfg);
    for workers in ["1", "2"] {
        let r = run_tlc(
            &dir_bad,
            "GenPBad.tla",
            "GenPBad.cfg",
            workers,
            &["--tlcrs-ext"],
        );
        assert_eq!(r.code, 13, "bad w{workers}\n{}\n{}", r.stdout, r.stderr);
    }
    let _ = fs::remove_dir_all(&dir_bad);

    let dir_box = temp_dir("genp-box");
    write_case(&dir_box, "GenPBox", tla_box, cfg);
    let rb = run_tlc(
        &dir_box,
        "GenPBox.tla",
        "GenPBox.cfg",
        "1",
        &["--tlcrs-ext"],
    );
    assert_eq!(rb.code, 0, "box\n{}\n{}", rb.stdout, rb.stderr);
    let _ = fs::remove_dir_all(&dir_box);

    let dir_lt = temp_dir("genp-lt");
    write_case(&dir_lt, "GenPLeadTo", tla_leadto, cfg);
    let rl = run_tlc(
        &dir_lt,
        "GenPLeadTo.tla",
        "GenPLeadTo.cfg",
        "1",
        &["--tlcrs-ext"],
    );
    assert_eq!(rl.code, 0, "leadto\n{}\n{}", rl.stdout, rl.stderr);
    let _ = fs::remove_dir_all(&dir_lt);
}

#[test]
fn modular_while_plus_hypothesis_implication_ok_and_fail() {
    let tla_ok = concat!(
        "---- MODULE AgOk ----\n",
        "EXTENDS Naturals\n",
        "VARIABLE x\n",
        "Init == x = 0\n",
        "Next == (x < 3 /\\ x' = x + 1) \\/ (x = 3 /\\ x' = 3)\n",
        "Spec == Init /\\ [][Next]_x\n",
        "Prop == [](x < 2) -+-> [](x < 3) => (([](x < 2) -+-> [](x < 3)))\n",
        "PropSafe == (([](x < 10) -+-> [](x < 10))) => [](x >= 0)\n",
        "====\n",
    );
    let tla_env_ok = concat!(
        "---- MODULE AgEnvOk ----\n",
        "EXTENDS Naturals\n",
        "VARIABLE x\n",
        "Init == x = 0\n",
        "Next == x' = 0 \\/ x' = 1\n",
        "Spec == Init /\\ [][Next]_x\n",
        "Prop == [][x' = x]_x => ([](x = 0) -+-> [](x = 0))\n",
        "====\n",
    );
    let tla_bad = concat!(
        "---- MODULE AgBad ----\n",
        "EXTENDS Naturals\n",
        "VARIABLE x\n",
        "Init == x = 0\n",
        "Next == (x < 2 /\\ x' = x + 1) \\/ (x = 2 /\\ x' = 2)\n",
        "Spec == Init /\\ [][Next]_x\n",
        "Prop == ([](x >= 0) -+-> [](x >= 0)) => [](x < 2)\n",
        "====\n",
    );

    let dir_ok = temp_dir("ag-ok");
    write_case(
        &dir_ok,
        "AgOk",
        tla_ok,
        "SPECIFICATION Spec\nPROPERTY Prop\nPROPERTY PropSafe\nCHECK_DEADLOCK FALSE\n",
    );
    let r = run_tlc(&dir_ok, "AgOk.tla", "AgOk.cfg", "1", &["--tlcrs-ext"]);
    assert_eq!(r.code, 0, "ag ok\n{}\n{}", r.stdout, r.stderr);
    let _ = fs::remove_dir_all(&dir_ok);

    let dir_env = temp_dir("ag-env");
    write_case(
        &dir_env,
        "AgEnvOk",
        tla_env_ok,
        "SPECIFICATION Spec\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n",
    );
    let re = run_tlc(
        &dir_env,
        "AgEnvOk.tla",
        "AgEnvOk.cfg",
        "1",
        &["--tlcrs-ext"],
    );
    assert_eq!(re.code, 0, "ag env\n{}\n{}", re.stdout, re.stderr);
    let _ = fs::remove_dir_all(&dir_env);

    let dir_bad = temp_dir("ag-bad");
    write_case(
        &dir_bad,
        "AgBad",
        tla_bad,
        "SPECIFICATION Spec\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n",
    );
    let rb = run_tlc(&dir_bad, "AgBad.tla", "AgBad.cfg", "1", &["--tlcrs-ext"]);
    assert_eq!(rb.code, 13, "ag bad\n{}\n{}", rb.stdout, rb.stderr);
    let _ = fs::remove_dir_all(&dir_bad);
}

#[test]
fn mc_causal_diag_works_under_symmetry() {
    let tla = concat!(
        "---- MODULE McSym ----\n",
        "EXTENDS Naturals, TLC\n",
        "CONSTANT Procs\n",
        "VARIABLE owner\n",
        "Init == owner \\in Procs\n",
        "Next == owner' = owner\n",
        "Sym == Permutations(Procs)\n",
        "Spec == Init /\\ [][Next]_owner /\\ <>(owner = \"a\" /\\ owner = \"b\")\n",
        "====\n",
    );
    let cfg =
        "CONSTANTS\n  Procs = {a, b}\nSPECIFICATION Spec\nSYMMETRY Sym\nCHECK_DEADLOCK FALSE\n";
    let dir = temp_dir("mc-sym");
    write_case(&dir, "McSym", tla, cfg);
    let r = run_tlc(
        &dir,
        "McSym.tla",
        "McSym.cfg",
        "1",
        &["--tlcrs-ext", "--tlcrs-check-machine-closure"],
    );
    assert_eq!(r.code, 13, "sym\n{}\n{}", r.stdout, r.stderr);
    assert!(
        r.stdout.contains("cause=individual_unsatisfiable"),
        "sym\n{}",
        r.stdout
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn temporal_precondition_p_in_implies_box_action_ok_and_bad() {
    let cfg = "SPECIFICATION Spec\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n";
    let cases = [
        (
            "TempEvOk",
            "---- MODULE TempEvOk ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nStep == x < 2 /\\ x' = x + 1\nLoop == x = 2 /\\ x' = 2\nNext == Step \\/ Loop\nSpec == Init /\\ [][Next]_x /\\ WF_x(Step)\nProp == (<>(x = 2)) => [][x' >= x]_x\n====\n",
            0,
        ),
        (
            "TempEvBad",
            "---- MODULE TempEvBad ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nStep == x < 2 /\\ x' = x + 1\nReset == x = 2 /\\ x' = 0\nNext == Step \\/ Reset\nSpec == Init /\\ [][Next]_x /\\ WF_x(Step)\nProp == (<>(x = 2)) => [][x' >= x]_x\n====\n",
            13,
        ),
        (
            "TempBoxOk",
            "---- MODULE TempBoxOk ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x < 3 /\\ x' = x + 1\nSpec == Init /\\ [][Next]_x\nProp == ([](x < 5)) => [][x' >= x]_x\n====\n",
            0,
        ),
        (
            "TempWfBad",
            "---- MODULE TempWfBad ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nInc == x = 0 /\\ x' = 1\nDec == x = 1 /\\ x' = 0\nNext == Inc \\/ Dec\nSpec == Init /\\ [][Next]_x /\\ WF_x(Inc)\nProp == WF_x(Inc) => [][x' >= x]_x\n====\n",
            13,
        ),
    ];
    for (name, tla, expected) in cases {
        let dir = temp_dir(name);
        write_case(&dir, name, tla, cfg);
        let r = run_tlc(
            &dir,
            &format!("{name}.tla"),
            &format!("{name}.cfg"),
            "1",
            &["--tlcrs-ext"],
        );
        assert_eq!(r.code, expected, "{name}\n{}\n{}", r.stdout, r.stderr);
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn two_component_modular_ag_matches_monolithic_check() {
    let base = concat!(
        "EXTENDS Naturals\n",
        "VARIABLES a, b\n",
        "Init == a = 0 /\\ b = 0\n",
        "M1 == (a < 2 /\\ b < 2 /\\ a' = a + 1 /\\ b' = b) \\/ (a = 2 /\\ a' = a /\\ b' = b)\n",
        "M2 == (b < 2 /\\ a < 2 /\\ b' = b + 1 /\\ a' = a) \\/ (b = 2 /\\ b' = b /\\ a' = a)\n",
        "Spec == Init /\\ [][M1 \\/ M2]_<<a, b>>\n",
        "C1 == [](b <= 2) -+-> [](a <= 2)\n",
        "C2 == [](a <= 2) -+-> [](b <= 2)\n",
    );
    let tla_ok =
        format!("---- MODULE ModAgOk ----\n{base}Prop == (C1 /\\ C2) => [](a + b <= 4)\n====\n");
    let tla_bad =
        format!("---- MODULE ModAgBad ----\n{base}Prop == (C1 /\\ C2) => [](a + b < 3)\n====\n");
    let cfg = "SPECIFICATION Spec\nPROPERTY Prop\nCHECK_DEADLOCK FALSE\n";
    let dir_ok = temp_dir("mod-ag-ok");
    write_case(&dir_ok, "ModAgOk", &tla_ok, cfg);
    let ok = run_tlc(&dir_ok, "ModAgOk.tla", "ModAgOk.cfg", "1", &["--tlcrs-ext"]);
    assert_eq!(ok.code, 0, "ok\n{}\n{}", ok.stdout, ok.stderr);
    let _ = fs::remove_dir_all(&dir_ok);

    let dir_bad = temp_dir("mod-ag-bad");
    write_case(&dir_bad, "ModAgBad", &tla_bad, cfg);
    let bad = run_tlc(
        &dir_bad,
        "ModAgBad.tla",
        "ModAgBad.cfg",
        "1",
        &["--tlcrs-ext"],
    );
    assert_eq!(bad.code, 13, "bad\n{}\n{}", bad.stdout, bad.stderr);
    let _ = fs::remove_dir_all(&dir_bad);
}
