use std::path::PathBuf;
use std::sync::Mutex;

use tla_eval::dump::{layout_probe, LayoutProbe, LayoutProbeRequest};
use tla_flat::{Compiled, Engine, Reference};

static SHAPE_LOCK: Mutex<()> = Mutex::new(());
static LAST_SHAPE: Mutex<Option<(u32, u32)>> = Mutex::new(None);

fn capture_engine(compiled: Compiled) -> Result<Box<dyn Engine>, String> {
    tla_flat::validate(&compiled.next).map_err(|err| err.to_string())?;
    *LAST_SHAPE.lock().unwrap_or_else(|e| e.into_inner()) =
        Some((compiled.next.state_slots, compiled.next.scratch_slots));
    Ok(Box::new(Reference::new(compiled)))
}

fn write_spec(tag: &str, name: &str, tla: &str, cfg: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("tlc_rs_scratch_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    let tla_path = dir.join(format!("{name}.tla"));
    let cfg_path = dir.join(format!("{name}.cfg"));
    std::fs::write(&tla_path, tla).expect("write tla");
    std::fs::write(&cfg_path, cfg).expect("write cfg");
    (tla_path, cfg_path)
}

const SCRATCH_REUSE_SPEC: &str = r#"---- MODULE ScratchReuse ----
EXTENDS Integers, Sequences
VARIABLES f, u, is_rec, s
K == {"a", "b", "c"}
Rec == [x : 0..7, y : 0..7, z : 0..7]
TypeOK ==
    /\ f \in [K -> Rec]
    /\ is_rec \in BOOLEAN
    /\ Len(s) <= 2
Init ==
    /\ f = [k \in K |-> [x |-> 1, y |-> 2, z |-> 3]]
    /\ u = 0
    /\ is_rec = FALSE
    /\ s \in {<<>>, <<1>>, <<1, 2>>}
A1 ==
    /\ f' = [f EXCEPT !["a"] = [@ EXCEPT !.x = (@ + 1) % 8, !.y = (@ + 2) % 8, !.z = (@ + 3) % 8],
                      !["b"] = [@ EXCEPT !.x = (@ + 3) % 8, !.y = (@ + 1) % 8, !.z = (@ + 2) % 8],
                      !["c"] = [@ EXCEPT !.x = (@ + 2) % 8, !.y = (@ + 3) % 8, !.z = (@ + 1) % 8]]
    /\ u' = [x |-> 5, y |-> 6, z |-> 7]
    /\ is_rec' = TRUE
    /\ UNCHANGED s
A2 ==
    /\ f' = [f EXCEPT !["a"] = [x |-> 7, y |-> 7, z |-> 7],
                      !["b"] = [x |-> 6, y |-> 6, z |-> 6],
                      !["c"] = [x |-> 5, y |-> 5, z |-> 5]]
    /\ u' = 3
    /\ is_rec' = FALSE
    /\ UNCHANGED s
A3 ==
    /\ Len(s) < 2
    /\ s' = Append(s, (Len(s) + 1) % 3)
    /\ UNCHANGED <<f, u, is_rec>>
A4 ==
    /\ Len(s) > 0
    /\ s' = Tail(s)
    /\ u' = IF is_rec THEN 0 ELSE u
    /\ is_rec' = FALSE
    /\ UNCHANGED f
A5 ==
    /\ f["a"].x # 9
    /\ f["b"].y # 9
    /\ (IF is_rec THEN u.x >= 0 ELSE u >= 0)
    /\ f' = [f EXCEPT !["a"] = [@ EXCEPT !.x = 4], !["b"] = [@ EXCEPT !.y = 4]]
    /\ u' = u
    /\ is_rec' = is_rec
    /\ s' = IF Len(s) >= 2 THEN Tail(s) \o <<1>> ELSE s
Next == A1 \/ A2 \/ A3 \/ A4 \/ A5
Spec == Init /\ [][Next]_<<f, u, is_rec, s>>
Safe == IF is_rec THEN u.x \in 0..7 ELSE (u >= 0 /\ u <= 7)
====
"#;

const SOFT_VIOLATION_SCRATCH_SPEC: &str = r#"---- MODULE SoftScratch ----
EXTENDS Integers, Sequences
VARIABLES s, x
TypeOK == x \in 0..4 /\ Len(s) <= 2
Init == s \in {<<>>, <<1, 2>>, <<2, 1>>} /\ x = 0
Dirty ==
    /\ x < 3
    /\ s' = <<2, 1>>
    /\ x' = x + 1
CheckBad ==
    /\ x = 3
    /\ s' = <<9, 9>>
    /\ Len(s') = 2
    /\ x' = 4
Next == Dirty \/ CheckBad
Spec == Init /\ [][Next]_<<s, x>>
====
"#;

#[test]
fn disjoint_actions_and_except_clauses_reuse_scratch_without_diffs() {
    let _guard = SHAPE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    *LAST_SHAPE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let (tla, cfg) = write_spec(
        "reuse",
        "ScratchReuse",
        SCRATCH_REUSE_SPEC,
        "SPECIFICATION Spec\nINVARIANT TypeOK Safe\n",
    );
    let out = layout_probe(LayoutProbeRequest {
        tla,
        cfg,
        max_states: 200,
        learn: 500,
        flat: true,
        engine: Some(capture_engine),
        bench: 0,
    });
    let LayoutProbe::Checked { states, flat, .. } = out else {
        panic!("probe did not check: {out:?}");
    };
    let report = flat.expect("flat report");
    assert!(report.compiled, "{:?}", report.refusals);
    assert!(report.diffs.is_empty(), "{:?}", report.diffs);
    let (state_slots, scratch_slots) = LAST_SHAPE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .expect("shape");
    eprintln!(
        "ScratchReuse: states={states} compared={} skipped={} state_slots={state_slots} scratch_slots={scratch_slots}",
        report.compared, report.skipped
    );
    assert!(report.compared >= 100);
    assert_eq!(report.skipped, 0);
    assert!(state_slots > 0);
    assert!(scratch_slots <= 16, "scratch_slots={scratch_slots}");
}

#[test]
fn soft_violation_after_dirty_scratch_traps_cleanly() {
    let _guard = SHAPE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    *LAST_SHAPE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let (tla, cfg) = write_spec(
        "soft",
        "SoftScratch",
        SOFT_VIOLATION_SCRATCH_SPEC,
        "SPECIFICATION Spec\nINVARIANT TypeOK\n",
    );
    let out = layout_probe(LayoutProbeRequest {
        tla,
        cfg,
        max_states: 200,
        learn: 4,
        flat: true,
        engine: Some(capture_engine),
        bench: 0,
    });
    let LayoutProbe::Checked { flat, .. } = out else {
        panic!("probe did not check: {out:?}");
    };
    let report = flat.expect("flat report");
    assert!(report.compiled, "{:?}", report.refusals);
    assert!(report.diffs.is_empty(), "{:?}", report.diffs);
    assert!(report.skipped >= 1, "{report:?}");
}

#[test]
fn elevator_medium_and_large_fit_within_metal_caps() {
    let _guard = SHAPE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../benchmark/tlaplus-examples/specifications/MultiCarElevator");
    for cfg_name in ["ElevatorSafetyMedium.cfg", "ElevatorSafetyLarge.cfg"] {
        *LAST_SHAPE.lock().unwrap_or_else(|e| e.into_inner()) = None;
        let out = layout_probe(LayoutProbeRequest {
            tla: base.join("Elevator.tla"),
            cfg: base.join(cfg_name),
            max_states: 64,
            learn: 0,
            flat: true,
            engine: Some(capture_engine),
            bench: 0,
        });
        let LayoutProbe::Checked { flat, .. } = out else {
            panic!("{cfg_name} did not check: {out:?}");
        };
        let report = flat.expect("flat report");
        assert!(report.compiled, "{cfg_name}: {:?}", report.refusals);
        assert!(report.diffs.is_empty(), "{cfg_name}: {:?}", report.diffs);
        let (state_slots, scratch_slots) = LAST_SHAPE
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .expect("shape");
        eprintln!("{cfg_name}: state_slots={state_slots} scratch_slots={scratch_slots}");
        assert!(
            state_slots <= 128,
            "{cfg_name}: state_slots={state_slots} > 128"
        );
        assert!(
            scratch_slots <= 512,
            "{cfg_name}: scratch_slots={scratch_slots} > 512"
        );
    }
}
