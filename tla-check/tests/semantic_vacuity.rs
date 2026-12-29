use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use tla_check::{process, ExtOptions, Mode, Outcome, ProcessOptions, ProcessRequest, VacuityMode};
use tla_msg::{ec, sink};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn run_spec(
    name: &str,
    tla: &str,
    cfg: &str,
    mut options: ProcessOptions,
) -> (Outcome, String, String) {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let dir: PathBuf = std::env::temp_dir().join(format!("tlcrs-vacuity-{pid}-{id}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let tla_path = dir.join(format!("{name}.tla"));
    let cfg_path = dir.join(format!("{name}.cfg"));
    fs::write(&tla_path, tla).expect("write tla");
    fs::write(&cfg_path, cfg).expect("write cfg");
    options.check_deadlock = false;

    let req = ProcessRequest {
        tla: tla_path,
        cfg: cfg_path,
        cfg_display: format!("{name}.cfg"),
        standard_modules: None,
        options,
    };
    let res = std::thread::Builder::new()
        .name(format!("vac-test-{name}"))
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            sink::reset();
            let outcome = process(&req);
            let mut stdout = Vec::new();
            let mut stderr = Vec::new();
            for (stream, line) in sink::take_records() {
                match stream {
                    sink::Stream::Out => stdout.push(line),
                    sink::Stream::Err => stderr.push(line),
                }
            }
            (outcome, stdout.join("\n"), stderr.join("\n"))
        })
        .expect("spawn checker thread")
        .join()
        .expect("checker thread panicked");
    let _ = fs::remove_dir_all(&dir);
    res
}

fn opts(mode: VacuityMode, workers: usize) -> ProcessOptions {
    ProcessOptions {
        workers,
        pool: workers,
        pool_explicit: workers > 1,
        ext: ExtOptions {
            ext: true,
            check_machine_closure: false,
            vacuity: mode,
            ..ExtOptions::default()
        },
        ..Default::default()
    }
}

#[test]
fn vacuous_invariant_implication_warn_strict_and_off() {
    let tla = r#"---- MODULE VacInv ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = IF x < 2 THEN x + 1 ELSE 0
Inv == (x = 99) => (x > 100)
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\n";

    let (off_out, _, off_err) = run_spec("VacInv", tla, cfg, opts(VacuityMode::Off, 1));
    assert_eq!(off_out, Outcome::Finished(ec::NO_ERROR));
    assert!(!off_err.contains("VACUOUS_"), "{off_err}");

    let (warn_out, warn_stdout, warn_err) =
        run_spec("VacInv", tla, cfg, opts(VacuityMode::Warn, 1));
    assert_eq!(warn_out, Outcome::Finished(ec::NO_ERROR));
    assert!(
        warn_stdout.contains("No error has been found"),
        "{warn_stdout}"
    );
    assert!(
        warn_err.contains("Warning: [VACUOUS_INVARIANT_ANTECEDENT] Inv:"),
        "{warn_err}"
    );

    let (strict_out, strict_stdout, strict_err) =
        run_spec("VacInv", tla, cfg, opts(VacuityMode::Strict, 1));
    assert_eq!(strict_out, Outcome::Vacuity);
    assert!(
        !strict_stdout.contains("No error has been found"),
        "{strict_stdout}"
    );
    assert!(
        strict_err.contains("Error: [VACUOUS_INVARIANT_ANTECEDENT] Inv:"),
        "{strict_err}"
    );
}

#[test]
fn witnessed_invariant_implication_passes_strict() {
    let tla = r#"---- MODULE WitInv ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = IF x < 2 THEN x + 1 ELSE 0
Inv == (x = 2) => (x >= 2)
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\n";
    let (out, stdout, stderr) = run_spec("WitInv", tla, cfg, opts(VacuityMode::Strict, 1));
    assert_eq!(out, Outcome::Finished(ec::NO_ERROR));
    assert!(stdout.contains("No error has been found"), "{stdout}");
    assert!(!stderr.contains("VACUOUS_"), "{stderr}");
}

#[test]
fn quantified_invariant_detects_vacuous_and_witnessed() {
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\n";
    let vac_tla = r#"---- MODULE QVac ----
EXTENDS Naturals
VARIABLE pc
Procs == {1, 2}
Init == pc = [p \in Procs |-> "idle"]
Next == \E p \in Procs : pc' = [pc EXCEPT ![p] = "wait"]
Inv == \A p \in Procs : (pc[p] = "cs") => (pc[p] # "idle")
====
"#;
    let (vac_out, _, vac_err) = run_spec("QVac", vac_tla, cfg, opts(VacuityMode::Strict, 1));
    assert_eq!(vac_out, Outcome::Vacuity);
    assert!(
        vac_err.contains("Error: [VACUOUS_INVARIANT_ANTECEDENT] Inv:"),
        "{vac_err}"
    );

    let wit_tla = r#"---- MODULE QWit ----
EXTENDS Naturals
VARIABLE pc
Procs == {1, 2}
Init == pc = [p \in Procs |-> "idle"]
Next == \E p \in Procs : pc' = [pc EXCEPT ![p] = "cs"]
Inv == \A p \in Procs : (pc[p] = "cs") => (pc[p] # "idle")
====
"#;
    let (wit_out, _, wit_err) = run_spec("QWit", wit_tla, cfg, opts(VacuityMode::Strict, 1));
    assert_eq!(wit_out, Outcome::Finished(ec::NO_ERROR));
    assert!(!wit_err.contains("VACUOUS_"), "{wit_err}");
}

#[test]
fn chained_implication_guards_inner_antecedent() {
    let tla = r#"---- MODULE ChainedVac ----
EXTENDS Naturals
VARIABLE m
Init == m = 0
Next == m' = IF m = 0 THEN 1 ELSE 0
Inv == (m = 1) => ((m = 2) => (m > 0))
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\n";
    let (out, _, err) = run_spec("ChainedVac", tla, cfg, opts(VacuityMode::Strict, 1));
    assert_eq!(out, Outcome::Vacuity);
    assert!(err.contains("col 21 to line 6, col 25"), "{err}");
    assert!(!err.contains("col 9 to line 6, col 13"), "{err}");
}

#[test]
fn leadsto_antecedent_vacuous_and_witnessed() {
    let cfg = "SPECIFICATION Spec\nPROPERTY Liveness\n";
    let vac_tla = r#"---- MODULE VacLead ----
VARIABLES req, ack
Init == req = FALSE /\ ack = FALSE
Next == ack' = ~ack /\ UNCHANGED req
Spec == Init /\ [][Next]_<<req, ack>> /\ WF_<<req, ack>>(Next)
Liveness == (req = TRUE) ~> (ack = TRUE)
====
"#;
    let (vac_out, _, vac_err) = run_spec("VacLead", vac_tla, cfg, opts(VacuityMode::Strict, 1));
    assert_eq!(vac_out, Outcome::Vacuity);
    assert!(
        vac_err.contains("Error: [VACUOUS_LEADSTO_ANTECEDENT] Liveness:"),
        "{vac_err}"
    );

    let wit_tla = r#"---- MODULE WitLead ----
VARIABLES req, ack
Init == req = FALSE /\ ack = FALSE
Req == req = FALSE /\ req' = TRUE /\ UNCHANGED ack
Ack == req = TRUE /\ ack = FALSE /\ ack' = TRUE /\ UNCHANGED req
Next == Req \/ Ack
Spec == Init /\ [][Next]_<<req, ack>> /\ WF_<<req, ack>>(Req) /\ WF_<<req, ack>>(Ack)
Liveness == (req = TRUE) ~> (ack = TRUE)
====
"#;
    let (wit_out, _, wit_err) = run_spec("WitLead", wit_tla, cfg, opts(VacuityMode::Strict, 1));
    assert_eq!(wit_out, Outcome::Finished(ec::NO_ERROR));
    assert!(!wit_err.contains("VACUOUS_"), "{wit_err}");
}

#[test]
fn dead_fairness_wf_and_sf_detected() {
    let cfg = "SPECIFICATION Spec\n";
    let wf_tla = r#"---- MODULE DeadWf ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Live == x' = 1 - x
Dead == x = 99 /\ x' = 0
Next == Live \/ Dead
Spec == Init /\ [][Next]_x /\ WF_x(Live) /\ WF_x(Dead)
====
"#;
    let (wf_out, _, wf_err) = run_spec("DeadWf", wf_tla, cfg, opts(VacuityMode::Strict, 1));
    assert_eq!(wf_out, Outcome::Vacuity);
    assert!(
        wf_err.contains("VACUOUS_FAIRNESS_NEVER_ENABLED"),
        "{wf_err}"
    );

    let sf_tla = r#"---- MODULE DeadSf ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Live == x' = 1 - x
Dead == x = 99 /\ x' = 0
Next == Live \/ Dead
Spec == Init /\ [][Next]_x /\ WF_x(Live) /\ SF_x(Dead)
====
"#;
    let (sf_out, _, sf_err) = run_spec("DeadSf", sf_tla, cfg, opts(VacuityMode::Strict, 1));
    assert_eq!(sf_out, Outcome::Vacuity);
    assert!(
        sf_err.contains("VACUOUS_FAIRNESS_NEVER_ENABLED"),
        "{sf_err}"
    );
}

#[test]
fn parallel_workers_agree_on_vacuity() {
    let vac_tla = r#"---- MODULE ParVac ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = (x + 1) % 6
Inv == (x = 99) => (x < 10)
====
"#;
    let wit_tla = r#"---- MODULE ParWit ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = (x + 1) % 6
Inv == (x = 5) => (x < 10)
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\n";
    for w in [1usize, 2, 4] {
        let (vac_out, _, vac_err) = run_spec("ParVac", vac_tla, cfg, opts(VacuityMode::Strict, w));
        assert_eq!(vac_out, Outcome::Vacuity, "workers={w}");
        assert!(
            vac_err.contains("VACUOUS_INVARIANT_ANTECEDENT"),
            "{vac_err}"
        );

        let (wit_out, _, wit_err) = run_spec("ParWit", wit_tla, cfg, opts(VacuityMode::Strict, w));
        assert_eq!(wit_out, Outcome::Finished(ec::NO_ERROR), "workers={w}");
        assert!(!wit_err.contains("VACUOUS_"), "{wit_err}");
    }
}

#[test]
fn invariant_violation_suppresses_vacuity_report() {
    let tla = r#"---- MODULE ErrFirst ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = x + 1
BadInv == x < 2
VacInv == (x = 99) => (x > 100)
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT BadInv\nINVARIANT VacInv\n";
    let (out, _, err) = run_spec("ErrFirst", tla, cfg, opts(VacuityMode::Strict, 1));
    assert_eq!(out, Outcome::Finished(ec::TLC_INVARIANT_VIOLATED_BEHAVIOR));
    assert!(!err.contains("VACUOUS_"), "{err}");
}

#[test]
fn simulate_and_dfid_are_refused_with_vacuity() {
    let tla = r#"---- MODULE RefVac ----
EXTENDS Naturals
VARIABLE x
Init == x = 0
Next == x' = 1 - x
Inv == (x = 9) => (x > 0)
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\n";

    let mut sim_opts = opts(VacuityMode::Strict, 1);
    sim_opts.mode = Mode::Simulate {
        trace_num: Some(1),
        trace_file: None,
    };
    let (sim_out, _, _) = run_spec("RefVac", tla, cfg, sim_opts);
    assert!(matches!(sim_out, Outcome::Refused(_)), "{sim_out:?}");

    let mut dfid_opts = opts(VacuityMode::Strict, 1);
    dfid_opts.dfid = Some(3);
    let (dfid_out, _, _) = run_spec("RefVac", tla, cfg, dfid_opts);
    assert!(matches!(dfid_out, Outcome::Refused(_)), "{dfid_out:?}");
}
