use std::fs;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use tla_value::{Fp64, Value};

use crate::action::Action;
use crate::context::Context;
use crate::lock::lock;
use crate::obj::Obj;
use crate::spec::{construct, SpecSource};
use crate::state::{State, StateMut};
use crate::tool::Tool;

fn build_spec(prefix: &str, tla: &str, cfg: &str) -> (Tool, std::path::PathBuf) {
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-reorder-lvl-{}-{}-{}",
        prefix,
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).expect("mkdir");
    fs::write(dir.join("M.tla"), tla).expect("write tla");
    let source = SpecSource {
        spec_dir: dir.clone(),
        root_name: "M".to_string(),
        config_text: cfg.to_string(),
        standard_modules: None,
    };
    let tool = construct(&source, Fp64::from_index(0).expect("fp64")).expect("construct");
    tool.set_ext_mode(true);
    (tool, dir)
}

fn find_body(tool: &Tool, name: &str) -> tla_sema::graph::Nid {
    let tok = tla_intern::intern(name);
    let Obj::Node(def) = lock(&tool.spec)
        .unprocessed_defns
        .get(&tok)
        .cloned()
        .expect(name)
    else {
        panic!("not node");
    };
    tool.sema.op_def(def).body
}

#[test]
fn state_level_recursive_helper_and_let_chain_stay_on_fast_path() {
    let gate = tla_intern::exclusive();
    tla_intern::reset();
    let tla = concat!(
        "---- MODULE M ----\n",
        "EXTENDS Integers, Sequences\n",
        "VARIABLES flag, s\n",
        "RECURSIVE SumSeq(_)\n",
        "SumSeq(seq) == IF seq = <<>> THEN 0 ELSE Head(seq) + SumSeq(Tail(seq))\n",
        "Recover ==\n",
        "    /\\ flag\n",
        "    /\\ SumSeq(s) >= 0\n",
        "    /\\ LET a == SumSeq(s)\n",
        "           b == a + a\n",
        "           c == b + b\n",
        "           d == c + c\n",
        "           e == d + d\n",
        "           f == e + e\n",
        "       IN s' = [s EXCEPT ![1] = (f - f) + SumSeq(s)]\n",
        "    /\\ flag' = FALSE\n",
        "Init == flag = FALSE /\\ s = <<1, 2>>\n",
        "Next == Recover\n",
        "====\n",
    );
    let (tool, dir) = build_spec("rec-state", tla, "INIT Init\nNEXT Next\n");
    let recover_body = find_body(&tool, "Recover");
    assert!(!tool.has_action_override());
    assert!(!tool
        .info(recover_body)
        .expect("recover info")
        .conj_may_reorder());
    let s0 = State::Mut(Arc::new(StateMut::from_values(vec![
        Value::Bool(true),
        Value::tuple(vec![Value::Int(1), Value::Int(2)]),
    ])));
    let succs = tool
        .get_next_states_of_action(&Action::unnamed(recover_body, Context::empty()), &s0)
        .expect("succs");
    assert_eq!(succs.len(), 1);
    assert!(matches!(
        succs[0].lookup(tla_intern::intern("flag")),
        Some(Value::Bool(false))
    ));
    drop(gate);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn action_level_recursive_helper_still_bails_conservatively() {
    let gate = tla_intern::exclusive();
    tla_intern::reset();
    let tla = "---- MODULE M ----\n\
EXTENDS Integers\n\
VARIABLES x, y\n\
RECURSIVE RecAct(_)\n\
RecAct(n) == IF n = 0 THEN x' = 1 ELSE RecAct(n - 1)\n\
ActStep == /\\ y' = x' + 1\n\
           /\\ RecAct(1)\n\
Init == x = 0 /\\ y = 0\n\
Next == ActStep\n\
====\n";
    let (tool, dir) = build_spec("rec-act", tla, "INIT Init\nNEXT Next\n");
    let act_body = find_body(&tool, "ActStep");
    assert!(tool.info(act_body).expect("act info").conj_may_reorder());
    drop(gate);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn action_level_let_dag_memoizes_and_reorders_without_exponential_blowup() {
    let gate = tla_intern::exclusive();
    tla_intern::reset();
    let mut big_defs = String::from("l0 == x' + 1\n");
    for i in 1..=26 {
        big_defs.push_str(&format!("        l{i} == l{p} + l{p}\n", p = i - 1));
    }
    let mut small_defs = String::from("s0 == x' + 1\n");
    for i in 1..=10 {
        small_defs.push_str(&format!("        s{i} == s{p} + s{p}\n", p = i - 1));
    }
    let tla = format!(
        concat!(
            "---- MODULE M ----\n",
            "EXTENDS Integers\n",
            "VARIABLES x, y\n",
            "OrderedDag ==\n",
            "    /\\ x' = 1\n",
            "    /\\ LET {big_defs}",
            "       IN y' = IF FALSE THEN l26 ELSE x'\n",
            "OooDag ==\n",
            "    /\\ LET {small_defs}",
            "       IN y' = IF FALSE THEN s10 ELSE x'\n",
            "    /\\ x' = 1\n",
            "Init == x = 0 /\\ y = 0\n",
            "Next == OrderedDag \\/ OooDag\n",
            "====\n",
        ),
        big_defs = big_defs,
        small_defs = small_defs
    );
    let (tool, dir) = build_spec("dag", &tla, "INIT Init\nNEXT Next\n");
    let ordered_body = find_body(&tool, "OrderedDag");
    let ooo_body = find_body(&tool, "OooDag");
    assert!(!tool
        .info(ordered_body)
        .expect("ordered info")
        .conj_may_reorder());
    assert!(tool.info(ooo_body).expect("ooo info").conj_may_reorder());
    let s0 = State::Mut(Arc::new(StateMut::from_values(vec![
        Value::Int(0),
        Value::Int(0),
    ])));
    let succs = tool
        .get_next_states_of_action(&Action::unnamed(ooo_body, Context::empty()), &s0)
        .expect("ooo succs");
    assert_eq!(succs.len(), 1);
    assert!(matches!(
        succs[0].lookup(tla_intern::intern("y")),
        Some(Value::Int(1))
    ));
    drop(gate);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cfg_action_override_disables_static_level_shortcut_soundly() {
    let gate = tla_intern::exclusive();
    tla_intern::reset();
    let tla = "---- MODULE M ----\n\
EXTENDS Integers\n\
VARIABLES x\n\
Stub == x = 0\n\
RealAct == x' = 1\n\
Step == x' > 0 /\\ Stub\n\
Init == x = 0\n\
Next == Step\n\
====\n";
    let cfg = "CONSTANT Stub <- RealAct\nINIT Init\nNEXT Next\n";
    let (tool, dir) = build_spec("cfg-ovr", tla, cfg);
    assert!(tool.has_action_override());
    let step_body = find_body(&tool, "Step");
    assert!(tool.info(step_body).expect("step info").conj_may_reorder());
    let s0 = State::Mut(Arc::new(StateMut::from_values(vec![Value::Int(0)])));
    let succs = tool
        .get_next_states_of_action(&Action::unnamed(step_body, Context::empty()), &s0)
        .expect("override succs");
    assert_eq!(succs.len(), 1);
    assert!(matches!(
        succs[0].lookup(tla_intern::intern("x")),
        Some(Value::Int(1))
    ));
    drop(gate);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn prime_operator_over_distinct_state_args_collects_both_uses() {
    let gate = tla_intern::exclusive();
    tla_intern::reset();
    let tla = "---- MODULE M ----\n\
EXTENDS Integers\n\
VARIABLES x, y, z\n\
Inc(a) == a + 1\n\
Step == /\\ y' = (Inc(x) + Inc(z))'\n\
        /\\ x' = 1\n\
        /\\ z' = 2\n\
Init == x = 0 /\\ y = 0 /\\ z = 0\n\
Next == Step\n\
====\n";
    let (tool, dir) = build_spec("prime-args", tla, "INIT Init\nNEXT Next\n");
    let step_body = find_body(&tool, "Step");
    assert!(tool.info(step_body).expect("step info").conj_may_reorder());
    let s0 = State::Mut(Arc::new(StateMut::from_values(vec![
        Value::Int(0),
        Value::Int(0),
        Value::Int(0),
    ])));
    let succs = tool
        .get_next_states_of_action(&Action::unnamed(step_body, Context::empty()), &s0)
        .expect("prime args succs");
    assert_eq!(succs.len(), 1);
    assert!(matches!(
        succs[0].lookup(tla_intern::intern("y")),
        Some(Value::Int(5))
    ));
    drop(gate);
    let _ = fs::remove_dir_all(&dir);
}
