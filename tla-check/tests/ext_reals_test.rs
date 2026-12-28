use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use tla_check::{process, ExtOptions, Mode, Outcome, ProcessOptions, ProcessRequest};
use tla_msg::{ec, sink};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn run_spec(name: &str, tla: &str, cfg: &str, mut options: ProcessOptions) -> (Outcome, String) {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let dir: PathBuf = std::env::temp_dir().join(format!("tlcrs-ext-reals-{pid}-{id}"));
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
        .name(format!("reals-test-{name}"))
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            sink::reset();
            let outcome = process(&req);
            let out = sink::take().join("\n");
            (outcome, out)
        })
        .expect("spawn checker thread")
        .join()
        .expect("checker thread panicked");
    let _ = fs::remove_dir_all(&dir);
    res
}

fn ext_opts() -> ProcessOptions {
    ProcessOptions {
        ext: ExtOptions {
            ext: true,
            check_machine_closure: false,
            check_machine_closure_explicit: false,
            ..ExtOptions::default()
        },
        ..Default::default()
    }
}

#[test]
fn classic_mode_keeps_reals_error() {
    let tla = r#"---- MODULE ClassicReals ----
EXTENDS Reals
VARIABLE x
Init == x = 1 / 2
Next == UNCHANGED x
Inv == x = 1 / 2
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\n";
    let (outcome, _) = run_spec("ClassicReals", tla, cfg, ProcessOptions::default());
    assert_ne!(outcome, Outcome::Finished(ec::NO_ERROR));
}

#[test]
fn ext_reals_exact_arith_canonicalization_and_infinity() {
    let tla = r#"---- MODULE ExtRealsExact ----
EXTENDS Reals
VARIABLE x
Init == x = 0
Next == \/ (x = 0 /\ x' = 1 / 3)
        \/ (x = 1 / 3 /\ x' = x + 1 / 6)
        \/ (x = 1 / 2 /\ x' = (1 / 3) * 3)
        \/ (x = 1 /\ x' = 1)
InvType == x \in Real
InvHalf == x = 1 / 2 => (x \notin Int /\ x \notin Nat)
InvOne == x = 1 => (x \in Int /\ x \in Nat)
InvAdd == 1 / 3 + 1 / 6 = 1 / 2
InvMul == (1 / 3) * 3 = 1
InvNat == 3 / 3 \in Nat
InvProm == 2147483647 + 1 - 1 = 2147483647
InvPromInt == 2147483647 + 1 \in Int
InvPromNat == 2147483647 + 1 \in Nat
InvDiv == (-7) \div 3 = -3
InvMod == (-7) % 3 = 2
InvInfLt == x < Infinity
InvInfGt == Infinity > x
InvInfLe == Infinity <= Infinity
InvInfNotReal == Infinity \notin Real
InvInfNotInt == Infinity \notin Int
InvInfNotNat == Infinity \notin Nat
InvEqSym == 1 = (1 / 3) * 3
InvOrdSym == 1 < 3 / 2 /\ 3 / 2 > 1
====
"#;
    let cfg = "\
INIT Init
NEXT Next
INVARIANT InvType
INVARIANT InvHalf
INVARIANT InvOne
INVARIANT InvAdd
INVARIANT InvMul
INVARIANT InvNat
INVARIANT InvProm
INVARIANT InvPromInt
INVARIANT InvPromNat
INVARIANT InvDiv
INVARIANT InvMod
INVARIANT InvInfLt
INVARIANT InvInfGt
INVARIANT InvInfLe
INVARIANT InvInfNotReal
INVARIANT InvInfNotInt
INVARIANT InvInfNotNat
INVARIANT InvEqSym
INVARIANT InvOrdSym
";
    let (outcome, out) = run_spec("ExtRealsExact", tla, cfg, ext_opts());
    assert_eq!(outcome, Outcome::Finished(ec::NO_ERROR), "output:\n{out}");
    assert!(
        out.contains("4 distinct states found"),
        "expected 4 distinct states (canonical 1), got:\n{out}"
    );
}

#[test]
fn ext_reals_core_i128_overflow_fails_closed() {
    let tla = r#"---- MODULE ExtRealsOverflow ----
EXTENDS Reals
VARIABLE x
Init == x = 2 ^ 200
Next == UNCHANGED x
Inv == x > 0
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT Inv\n";
    let (outcome, out) = run_spec("ExtRealsOverflow", tla, cfg, ext_opts());
    assert_ne!(outcome, Outcome::Finished(ec::NO_ERROR), "output:\n{out}");
    assert!(
        out.contains("overflow"),
        "expected fail-closed overflow message, got:\n{out}"
    );
}

#[test]
fn ext_reals_works_across_bfs_parallel_dfid_simulate_symmetry_and_liveness() {
    let tla = r#"---- MODULE ExtRealsModes ----
EXTENDS Reals
VARIABLE x
Init == x = 0
Next == IF x < 1 THEN x' = x + 1 / 3 ELSE UNCHANGED x
Spec == Init /\ [][Next]_x /\ WF_x(Next)
Inv == x \in Real /\ x <= 1
Live == <>(x = 1)
====
"#;
    let cfg_safety = "INIT Init\nNEXT Next\nINVARIANT Inv\n";
    let cfg_live = "SPECIFICATION Spec\nINVARIANT Inv\nPROPERTY Live\n";

    let (bfs_out, bfs_txt) = run_spec("ExtRealsModes", tla, cfg_safety, ext_opts());
    assert_eq!(bfs_out, Outcome::Finished(ec::NO_ERROR), "bfs:\n{bfs_txt}");

    let mut par_opts = ext_opts();
    par_opts.workers = 2;
    let (par_out, par_txt) = run_spec("ExtRealsModes", tla, cfg_safety, par_opts);
    assert_eq!(
        par_out,
        Outcome::Finished(ec::NO_ERROR),
        "parallel:\n{par_txt}"
    );

    let mut dfid_opts = ext_opts();
    dfid_opts.dfid = Some(6);
    let (dfid_out, dfid_txt) = run_spec("ExtRealsModes", tla, cfg_safety, dfid_opts);
    assert_eq!(
        dfid_out,
        Outcome::Finished(ec::NO_ERROR),
        "dfid:\n{dfid_txt}"
    );

    let mut sim_opts = ext_opts();
    sim_opts.mode = Mode::Simulate {
        trace_num: Some(20),
        trace_file: None,
    };
    sim_opts.depth = Some(6);
    let (sim_out, sim_txt) = run_spec("ExtRealsModes", tla, cfg_safety, sim_opts);
    assert_eq!(
        sim_out,
        Outcome::Finished(ec::NO_ERROR),
        "simulate:\n{sim_txt}"
    );

    let (live_out, live_txt) = run_spec("ExtRealsModes", tla, cfg_live, ext_opts());
    assert_eq!(
        live_out,
        Outcome::Finished(ec::NO_ERROR),
        "liveness:\n{live_txt}"
    );

    let sym_tla = r#"---- MODULE ExtRealsSym ----
EXTENDS Reals, TLC
CONSTANT Procs
VARIABLE w
Sym == Permutations(Procs)
Init == w = [p \in Procs |-> 1 / 2]
Next == \E p \in Procs : w[p] = 1 / 2 /\ w' = [w EXCEPT ![p] = 1]
Inv == \A p \in Procs : w[p] \in Real
====
"#;
    let sym_cfg = "CONSTANT Procs = {a, b}\nSYMMETRY Sym\nINIT Init\nNEXT Next\nINVARIANT Inv\n";
    let (sym_out, sym_txt) = run_spec("ExtRealsSym", sym_tla, sym_cfg, ext_opts());
    assert_eq!(
        sym_out,
        Outcome::Finished(ec::NO_ERROR),
        "symmetry:\n{sym_txt}"
    );
    assert!(
        sym_txt.contains("3 distinct states found"),
        "expected 3 symmetric distinct states, got:\n{sym_txt}"
    );
}

#[test]
fn ext_reals_infinity_symmetry_compounds_and_errors() {
    let tla = r#"---- MODULE ExtRealsSymInf ----
EXTENDS Reals
VARIABLE s
Init == s = {1, 1 / 2, Infinity}
Next == UNCHANGED s
InvEq == /\ (1 = Infinity) = FALSE
         /\ (Infinity = 1) = FALSE
         /\ (1 / 2 = Infinity) = FALSE
         /\ (Infinity = 1 / 2) = FALSE
         /\ (1 \in s) /\ (1 / 2 \in s) /\ (Infinity \in s)
         /\ (1 ^ 5000 = 1)
         /\ (0 ^ 5000 = 0)
         /\ ((-1) ^ 5000 = 1)
         /\ ((-1) ^ 5001 = -1)
InvCompound == /\ [a |-> 1 / 3, b |-> 2].a * 3 = 1
               /\ <<1 / 2, 1 / 3>>[1] + 1 / 2 = 1
               /\ ({1 / 2, 2 / 4} = {1 / 2})
====
"#;
    let cfg = "INIT Init\nNEXT Next\nINVARIANT InvEq\nINVARIANT InvCompound\n";
    let (outcome, out) = run_spec("ExtRealsSymInf", tla, cfg, ext_opts());
    assert_eq!(outcome, Outcome::Finished(ec::NO_ERROR), "output:\n{out}");

    for (name, expr) in [
        ("DivZero", "1 / 0 = 0"),
        ("ZeroDivZero", "0 / 0 = 0"),
        ("ZeroPowZero", "0 ^ 0 = 1"),
        ("NegPow", "2 ^ (-1) = 1"),
        ("FracPow", "2 ^ (1 / 2) = 1"),
        ("HugePow", "2 ^ 4097 > 0"),
        ("StrInReal", "\"a\" \\in Real"),
        ("BoolInReal", "TRUE \\in Real"),
    ] {
        let err_tla = format!(
            "---- MODULE Err{name} ----\nEXTENDS Reals\nVARIABLE x\nInit == x = ({expr})\nNext == UNCHANGED x\nInv == TRUE\n====\n"
        );
        let (err_out, _) = run_spec(
            &format!("Err{name}"),
            &err_tla,
            "INIT Init\nNEXT Next\nINVARIANT Inv\n",
            ext_opts(),
        );
        assert_ne!(
            err_out,
            Outcome::Finished(ec::NO_ERROR),
            "{name} should fail closed"
        );
    }
}
