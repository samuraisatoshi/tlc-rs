use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use tla_check::{
    last_report, process, EngineChoice, EngineKind, Outcome, ProcessOptions, ProcessRequest,
};

static TEST_LOCK: Mutex<()> = Mutex::new(());
static SEQ: AtomicU64 = AtomicU64::new(0);

struct Run {
    outcome: Outcome,
    lines: Vec<String>,
    flat_states: u64,
    interpreted_states: u64,
    trapped: u64,
    refusals: Vec<String>,
}

fn run_spec(name: &str, tla: &str, cfg: &str, kind: EngineKind, pool: usize) -> Run {
    let id = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir: PathBuf =
        std::env::temp_dir().join(format!("tlcrs-fsym-{name}-{}-{id}", std::process::id()));
    fs::create_dir_all(&dir).expect("mkdir");
    let tla_path = dir.join(format!("{name}.tla"));
    let cfg_path = dir.join(format!("{name}.cfg"));
    fs::write(&tla_path, tla).expect("write tla");
    fs::write(&cfg_path, cfg).expect("write cfg");
    tla_msg::sink::reset();
    let outcome = process(&ProcessRequest {
        tla: tla_path,
        cfg: cfg_path,
        cfg_display: format!("{name}.cfg"),
        standard_modules: None,
        options: ProcessOptions {
            engine: EngineChoice {
                kind,
                factory: None,
            },
            pool,
            workers: pool,
            pool_explicit: pool > 1,
            fp_index: 0,
            seed: 1,
            ..ProcessOptions::default()
        },
    });
    let _ = fs::remove_dir_all(&dir);
    let lines = tla_msg::sink::take()
        .iter()
        .flat_map(|text| text.lines().map(str::to_string))
        .filter(|line| {
            !line.starts_with("Starting... (")
                && !line.contains(" generated at 20")
                && !line.starts_with("Finished computing initial states")
                && !line.starts_with("Finished in ")
                && !line.starts_with("Parsing file ")
                && !line.starts_with("Semantic processing")
                && !line.starts_with("Model checking completed.")
                && !line.contains("val =")
                && !line.starts_with("  Estimates of the probability")
                && !line.starts_with("  because two distinct states")
                && !line.starts_with("Running breadth-first")
        })
        .collect();
    let report = last_report().unwrap_or_default();
    Run {
        outcome,
        lines,
        flat_states: report.flat_states,
        interpreted_states: report.interpreted_states,
        trapped: report.trapped,
        refusals: report.refusals,
    }
}

fn state_summary(lines: &[String]) -> &str {
    lines
        .iter()
        .find(|line| line.contains("distinct states found"))
        .map(String::as_str)
        .expect("state summary line")
}

#[test]
fn kvs_symmetry_matches_interpreter_sequential_and_parallel() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let tla = r#"---- MODULE SymKvs ----
EXTENDS TLC
CONSTANTS Key, Val, TxId, NoVal
VARIABLES store, tx, snapshotStore, written, missed
Sym == Permutations(TxId)
Store == [Key -> Val \cup {NoVal}]
Init ==
    /\ store = [k \in Key |-> NoVal]
    /\ tx = {}
    /\ snapshotStore = [t \in TxId |-> [k \in Key |-> NoVal]]
    /\ written = [t \in TxId |-> {}]
    /\ missed = [t \in TxId |-> {}]
TypeOK ==
    /\ store \in Store
    /\ tx \subseteq TxId
    /\ snapshotStore \in [TxId -> Store]
    /\ written \in [TxId -> SUBSET Key]
    /\ missed \in [TxId -> SUBSET Key]
OpenTx(t) ==
    /\ t \notin tx
    /\ tx' = tx \cup {t}
    /\ snapshotStore' = [snapshotStore EXCEPT ![t] = store]
    /\ UNCHANGED <<written, missed, store>>
Add(t, k, v) ==
    /\ t \in tx
    /\ snapshotStore[t][k] = NoVal
    /\ snapshotStore' = [snapshotStore EXCEPT ![t][k] = v]
    /\ written' = [written EXCEPT ![t] = @ \cup {k}]
    /\ UNCHANGED <<tx, missed, store>>
CloseTx(t) ==
    /\ t \in tx
    /\ missed[t] \cap written[t] = {}
    /\ store' = [k \in Key |-> IF k \in written[t] THEN snapshotStore[t][k] ELSE store[k]]
    /\ tx' = tx \ {t}
    /\ missed' = [o \in TxId |-> IF o \in tx' THEN missed[o] \cup written[t] ELSE {}]
    /\ snapshotStore' = [snapshotStore EXCEPT ![t] = [k \in Key |-> NoVal]]
    /\ written' = [written EXCEPT ![t] = {}]
Next == \E t \in TxId : OpenTx(t) \/ CloseTx(t) \/ (\E k \in Key, v \in Val : Add(t, k, v))
===="#;
    let cfg = r#"CONSTANTS
    Key = {k1, k2}
    Val = {v1}
    TxId = {t1, t2, t3}
    NoVal = NoVal
SYMMETRY Sym
INIT Init
NEXT Next
INVARIANT TypeOK
CHECK_DEADLOCK FALSE
"#;
    let interp = run_spec("SymKvs", tla, cfg, EngineKind::Interp, 1);
    let flat_seq = run_spec("SymKvs", tla, cfg, EngineKind::Flat, 1);
    let flat_par = run_spec("SymKvs", tla, cfg, EngineKind::Flat, 4);
    assert_eq!(flat_seq.outcome, interp.outcome);
    assert_eq!(flat_par.outcome, interp.outcome);
    assert_eq!(state_summary(&flat_seq.lines), state_summary(&interp.lines));
    assert_eq!(state_summary(&flat_par.lines), state_summary(&interp.lines));
    assert!(flat_seq.flat_states > 0);
    assert_eq!(flat_seq.interpreted_states, 0);
    assert_eq!(flat_seq.trapped, 0);
    assert!(flat_par.flat_states > 0);
    assert_eq!(flat_par.interpreted_states, 0);
    assert_eq!(flat_par.trapped, 0);
}

#[test]
fn symmetry_violation_trace_matches_interpreter_and_metal_refuses() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let tla = r#"---- MODULE SymFail ----
EXTENDS TLC
CONSTANT Nodes
VARIABLES active, owner
Sym == Permutations(Nodes)
TypeOK == active \subseteq Nodes /\ owner \in Nodes
Init == active = {} /\ owner \in Nodes
Next == \E n \in Nodes : n \notin active /\ active' = active \cup {n} /\ owner' = n
Inv == active # Nodes
===="#;
    let cfg = "CONSTANT Nodes = {n1, n2, n3}\nSYMMETRY Sym\nINIT Init\nNEXT Next\nINVARIANT TypeOK\nINVARIANT Inv\nCHECK_DEADLOCK FALSE\n";
    let interp = run_spec("SymFail", tla, cfg, EngineKind::Interp, 1);
    let flat = run_spec("SymFail", tla, cfg, EngineKind::Flat, 1);
    assert_eq!(flat.outcome, interp.outcome);
    assert_eq!(state_summary(&flat.lines), state_summary(&interp.lines));
    assert!(flat
        .lines
        .iter()
        .any(|l| l.contains("Invariant Inv is violated")));
    assert!(flat.flat_states > 0);
    assert_eq!(flat.interpreted_states, 0);

    let metal = run_spec("SymFail", tla, cfg, EngineKind::Metal, 1);
    assert!(
        matches!(metal.outcome, Outcome::Refused(ref msg) if msg.contains("Metal") || msg.contains("symmetry"))
    );
}

#[test]
fn non_closed_symmetry_refuses_flat_and_falls_back_in_auto() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let tla = r#"---- MODULE SymNonClosed ----
EXTENDS TLC
CONSTANTS A, B, C
VARIABLE x
Sym == Permutations({A, B, C})
TypeOK == x \in {A, B}
Init == x = A
Next == x = A /\ x' = B
===="#;
    let cfg = "CONSTANTS A = A B = B C = C\nSYMMETRY Sym\nINIT Init\nNEXT Next\nINVARIANT TypeOK\nCHECK_DEADLOCK FALSE\n";
    let interp = run_spec("SymNonClosed", tla, cfg, EngineKind::Interp, 1);
    let flat = run_spec("SymNonClosed", tla, cfg, EngineKind::Flat, 1);
    assert!(matches!(flat.outcome, Outcome::Refused(ref msg) if msg.contains("symmetry")));
    let auto = run_spec("SymNonClosed", tla, cfg, EngineKind::Auto, 1);
    assert_eq!(auto.outcome, interp.outcome);
    assert_eq!(state_summary(&auto.lines), state_summary(&interp.lines));
    assert_eq!(auto.flat_states, 0);
    assert!(!auto.refusals.is_empty());
}
