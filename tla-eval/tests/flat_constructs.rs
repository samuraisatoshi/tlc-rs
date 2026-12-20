use std::path::PathBuf;
use std::sync::Mutex;

use tla_eval::dump::{layout_probe, LayoutProbe, LayoutProbeRequest};
use tla_flat::{Compiled, Engine, Reference};

static SHAPE_LOCK: Mutex<()> = Mutex::new(());
static LAST_SHAPE: Mutex<Option<(u32, u32, u32)>> = Mutex::new(None);

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn capture_engine(compiled: Compiled) -> Result<Box<dyn Engine>, String> {
    tla_flat::validate(&compiled.next).map_err(|err| err.to_string())?;
    *LAST_SHAPE.lock().unwrap_or_else(|e| e.into_inner()) = Some((
        compiled.next.state_slots,
        compiled.next.scratch_slots,
        compiled.next.regs,
    ));
    Ok(Box::new(Reference::new(compiled)))
}

fn write_spec(tag: &str, name: &str, tla: &str, cfg: &str) -> (TempDir, PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("tlc_rs_ch16_18_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    let tla_path = dir.join(format!("{name}.tla"));
    let cfg_path = dir.join(format!("{name}.cfg"));
    std::fs::write(&tla_path, tla).expect("write tla");
    std::fs::write(&cfg_path, cfg).expect("write cfg");
    (TempDir(dir), tla_path, cfg_path)
}

const FINITE_SET_SPEC: &str = r#"---- MODULE FiniteSetFlat ----
EXTENDS Integers, FiniteSets
VARIABLES s, c, ok
Base == 1..4
TypeOK == s \in SUBSET Base /\ c \in 0..4 /\ ok \in BOOLEAN
Init == s = {} /\ c = 0 /\ ok = TRUE
Add ==
    \E x \in Base :
        /\ s' = s \cup {x}
        /\ c' = Cardinality({y \in s' : y > 1})
        /\ ok' = IsFiniteSet(s') /\ IsFiniteSet(Base)
Next == Add
Spec == Init /\ [][Next]_<<s, c, ok>>
CardBound == Cardinality(s) <= 4 /\ c <= 3 /\ ok
====
"#;

const BOUND_TABLE_SPEC: &str = r#"---- MODULE BoundTableFlat ----
EXTENDS Integers
VARIABLES s, p, r
PairSet == (1..2) \times {"a", "b"}
RecSet == {[k |-> 1, v |-> "a"], [k |-> 2, v |-> "b"]}
TypeOK == s \in SUBSET PairSet /\ p \in PairSet /\ r \in [k : 1..2, v : {"a", "b"}]
Init == s = {} /\ p = <<1, "a">> /\ r = [k |-> 1, v |-> "a"]
Step ==
    /\ \E sub \in SUBSET PairSet :
        /\ s \subseteq sub
        /\ s' = sub
    /\ \E item \in PairSet : p' = item
    /\ \E rec \in RecSet : r' = rec
Next == Step
Spec == Init /\ [][Next]_<<s, p, r>>
====
"#;

const PARAM_LET_SPEC: &str = r#"---- MODULE ParamLetFlat ----
EXTENDS Integers
VARIABLES x, y
TypeOK == x \in 0..10 /\ y \in 0..10
Init == x = 0 /\ y = 0
Base == 1
Helper(n) == n + 10
Lexical ==
    LET F(z) == Base + z
    IN LET b == 2
           Step(v) == x' = v /\ y' = F(b)
       IN /\ x < 5
          /\ Step(x + 1)
Shadow ==
    LET LocalInc(n) == n + 1
    IN /\ x >= 5
       /\ x < 9
       /\ x' = LocalInc(x)
       /\ y' = 3
Next == Lexical \/ Shadow
Spec == Init /\ [][Next]_<<x, y>>
Safe == y = 0 \/ y = 3
====
"#;

const UNION_AND_SUBSET_SPEC: &str = r#"---- MODULE UnionSubsetFlat ----
EXTENDS Integers
VARIABLES msgs, out
MsgA == [type : {"a"}, v : 1..2]
MsgB == [type : {"b"}, w : {"x", "y"}]
Message == MsgA \cup MsgB
TypeOK == out \in 0..4
Init == msgs = {} /\ out = 0
SendA ==
    /\ msgs' = msgs \cup {[type |-> "a", v |-> 1]}
    /\ out' = IF [type |-> "a", v |-> 1] \in msgs' THEN 1 ELSE 0
SendB ==
    /\ msgs' = msgs \cup {[type |-> "b", w |-> "y"]}
    /\ out' = IF \E m \in msgs' : m \in MsgB THEN 2 ELSE 0
Check ==
    /\ \E m \in msgs : m \in Message
    /\ msgs \in SUBSET Message
    /\ out' = 3
    /\ UNCHANGED msgs
Next == SendA \/ SendB \/ Check
Spec == Init /\ [][Next]_<<msgs, out>>
Safe == \A m \in msgs : m \in Message
====
"#;

fn check_inline(tag: &str, name: &str, tla: &str, cfg: &str, max_states: usize, learn: usize) {
    let _guard = SHAPE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    *LAST_SHAPE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let (_tmp, tla_path, cfg_path) = write_spec(tag, name, tla, cfg);
    let out = layout_probe(LayoutProbeRequest {
        tla: tla_path,
        cfg: cfg_path,
        max_states,
        learn,
        flat: true,
        engine: Some(capture_engine),
        bench: 0,
    });
    let LayoutProbe::Checked { states, flat, .. } = out else {
        panic!("{name} did not check: {out:?}");
    };
    let report = flat.expect("flat report");
    assert!(report.compiled, "{name}: {:?}", report.refusals);
    assert!(report.diffs.is_empty(), "{name}: {:?}", report.diffs);
    assert_eq!(report.compared, states, "{name}: compared != states");
    let (state_slots, scratch_slots, regs) = LAST_SHAPE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .expect("shape");
    eprintln!("{name}: states={states} state={state_slots} scratch={scratch_slots} regs={regs}");
}

#[test]
fn finite_sets_cardinality_and_is_finite_set_match_interpreter() {
    check_inline(
        "finitesets",
        "FiniteSetFlat",
        FINITE_SET_SPEC,
        "SPECIFICATION Spec\nINVARIANT TypeOK CardBound\n",
        200,
        0,
    );
}

#[test]
fn bound_table_composite_constants_match_interpreter() {
    check_inline(
        "bound_table",
        "BoundTableFlat",
        BOUND_TABLE_SPEC,
        "SPECIFICATION Spec\nINVARIANT TypeOK\n",
        200,
        0,
    );
}

#[test]
fn parameterized_let_preserves_lexical_scope_and_action_routing() {
    check_inline(
        "param_let",
        "ParamLetFlat",
        PARAM_LET_SPEC,
        "SPECIFICATION Spec\nINVARIANT TypeOK Safe\n",
        50,
        0,
    );
}

#[test]
fn union_membership_and_subset_membership_match_interpreter() {
    check_inline(
        "union_subset",
        "UnionSubsetFlat",
        UNION_AND_SUBSET_SPEC,
        "SPECIFICATION Spec\nINVARIANT TypeOK Safe\n",
        200,
        200,
    );
}

#[test]
fn bosco_compiles_without_refusals_or_diffs() {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../benchmark/tlaplus-examples/specifications/bosco");
    if !base.join("bosco.tla").exists() {
        return;
    }
    let _guard = SHAPE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    *LAST_SHAPE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let out = layout_probe(LayoutProbeRequest {
        tla: base.join("bosco.tla"),
        cfg: base.join("bosco.cfg"),
        max_states: 64,
        learn: 0,
        flat: true,
        engine: Some(capture_engine),
        bench: 0,
    });
    let LayoutProbe::Checked { flat, .. } = out else {
        panic!("bosco did not check: {out:?}");
    };
    let report = flat.expect("flat report");
    assert!(report.compiled, "bosco refusals: {:?}", report.refusals);
    assert!(report.diffs.is_empty(), "bosco diffs: {:?}", report.diffs);
    let (state_slots, scratch_slots, regs) = LAST_SHAPE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .expect("shape");
    eprintln!("bosco: state={state_slots} scratch={scratch_slots} regs={regs}");
}
