use std::collections::HashSet;

use tla_sema::graph::Nid;

use super::conjunct_reorder::{schedule_def_use, ConjunctDeps};
use super::conjunct_reorder_guard::is_impure_op_name;

fn deps(defs: &[u32], uses: &[u32]) -> ConjunctDeps {
    deps_may(defs, defs, uses)
}

fn deps_may(defs: &[u32], may_defs: &[u32], uses: &[u32]) -> ConjunctDeps {
    ConjunctDeps {
        defs: defs.iter().copied().map(Nid).collect(),
        may_defs: may_defs.iter().copied().map(Nid).collect(),
        uses: uses.iter().copied().map(Nid).collect(),
        has_partial: false,
        has_guard: false,
        safe_guard_drain: false,
    }
}

#[test]
fn already_ordered_returns_none() {
    let items = vec![deps(&[1], &[]), deps(&[], &[1])];
    assert_eq!(schedule_def_use(&items, &HashSet::new()), None);
}

#[test]
fn guard_before_def_is_reordered() {
    let items = vec![deps(&[], &[1]), deps(&[1], &[])];
    assert_eq!(schedule_def_use(&items, &HashSet::new()), Some(vec![1, 0]));
}

#[test]
fn three_stage_chain_resolves_in_dependency_order() {
    let items = vec![deps(&[3], &[2]), deps(&[2], &[1]), deps(&[1], &[])];
    assert_eq!(
        schedule_def_use(&items, &HashSet::new()),
        Some(vec![2, 1, 0])
    );
}

#[test]
fn cyclic_deps_keep_every_conjunct_without_dropping() {
    let items = vec![deps(&[1], &[2]), deps(&[2], &[1])];
    assert_eq!(schedule_def_use(&items, &HashSet::new()), None);
    let with_ready = vec![deps(&[1], &[2]), deps(&[2], &[1]), deps(&[3], &[])];
    assert_eq!(schedule_def_use(&with_ready, &HashSet::new()), None);
}

#[test]
fn prebound_var_satisfies_use_without_reordering() {
    let items = vec![deps(&[], &[1]), deps(&[2], &[])];
    let bound: HashSet<Nid> = [Nid(1)].into_iter().collect();
    assert_eq!(schedule_def_use(&items, &bound), None);
}

#[test]
fn non_enumerable_guard_waits_for_definition() {
    let items = vec![deps(&[], &[1]), deps(&[1], &[])];
    assert_eq!(schedule_def_use(&items, &HashSet::new()), Some(vec![1, 0]));
}

#[test]
fn impure_names_include_random_family() {
    for name in [
        "Print",
        "PrintT",
        "TLCSet",
        "TLCGet",
        "Assert",
        "RandomElement",
        "RandomSubset",
        "RandomSetOfSubsets",
        "RandomSubsetSet",
        "JavaTime",
        "TLCEval",
    ] {
        assert!(is_impure_op_name(name), "{name}");
    }
    assert!(!is_impure_op_name("Next"));
}

#[test]
fn schedule_does_not_hoist_def_over_earlier_may_def() {
    let items = vec![deps_may(&[], &[2], &[]), deps(&[1], &[2]), deps(&[2], &[])];
    assert_eq!(schedule_def_use(&items, &HashSet::new()), None);
    let blocked = vec![deps_may(&[], &[2], &[9]), deps(&[2], &[])];
    assert_eq!(schedule_def_use(&blocked, &HashSet::new()), None);
    let disj_may = vec![deps_may(&[], &[2], &[9]), deps(&[2], &[]), deps(&[9], &[])];
    assert_eq!(
        schedule_def_use(&disj_may, &HashSet::new()),
        Some(vec![2, 0, 1])
    );
}

#[test]
fn schedule_does_not_hoist_zero_def_guard_ahead_of_unscheduled() {
    let items = vec![deps_may(&[], &[], &[1]), deps(&[], &[]), deps(&[1], &[])];
    assert_eq!(
        schedule_def_use(&items, &HashSet::new()),
        Some(vec![2, 0, 1])
    );
    let mut partial = deps(&[9], &[]);
    partial.has_partial = true;
    let mut guard = deps(&[], &[1]);
    guard.has_guard = true;
    let blocked_partial = vec![guard, partial, deps(&[1], &[])];
    assert_eq!(
        schedule_def_use(&blocked_partial, &HashSet::new()),
        Some(vec![2, 0, 1])
    );
}

#[test]
fn schedule_does_not_hoist_partial_past_may_bound_guard() {
    let mut partial = deps(&[2], &[]);
    partial.has_partial = true;
    let items = vec![
        deps_may(&[], &[3], &[]),
        deps(&[], &[3]),
        deps(&[3], &[2]),
        partial,
    ];
    assert_eq!(schedule_def_use(&items, &HashSet::new()), None);
}

fn deps_safe(
    defs: &[u32],
    uses: &[u32],
    has_partial: bool,
    safe_guard_drain: bool,
) -> ConjunctDeps {
    ConjunctDeps {
        defs: defs.iter().copied().map(Nid).collect(),
        may_defs: defs.iter().copied().map(Nid).collect(),
        uses: uses.iter().copied().map(Nid).collect(),
        has_partial,
        has_guard: false,
        safe_guard_drain,
    }
}

#[test]
fn multi_hop_ledger_ooo_drains_safe_ready_guards() {
    let items = vec![
        deps_safe(&[], &[], false, true),
        deps_safe(&[], &[], false, true),
        deps_safe(&[], &[3], false, true),
        deps_safe(&[], &[2], false, true),
        deps_safe(&[], &[1], false, true),
        deps_safe(&[3], &[1, 2], true, false),
        deps_safe(&[2], &[], false, false),
        deps_safe(&[1], &[], true, false),
        deps_safe(&[4], &[], true, false),
        deps_safe(&[5], &[4], true, false),
    ];
    assert_eq!(
        schedule_def_use(&items, &HashSet::new()),
        Some(vec![0, 1, 6, 3, 7, 4, 5, 2, 8, 9])
    );
}

#[test]
fn unsafe_or_already_bound_guard_is_not_drained_ahead_of_first() {
    let unsafe_guard = vec![
        deps_safe(&[], &[3], false, true),
        deps_safe(&[], &[2], false, false),
        deps_safe(&[3], &[1, 2], true, false),
        deps_safe(&[2], &[], false, false),
        deps_safe(&[1], &[], true, false),
    ];
    assert_eq!(
        schedule_def_use(&unsafe_guard, &HashSet::new()),
        Some(vec![3, 0, 1, 2, 4])
    );

    let bound: HashSet<Nid> = [Nid(2)].into_iter().collect();
    let already_bound_guard = vec![
        deps_safe(&[], &[3], false, true),
        deps_safe(&[], &[2], false, true),
        deps_safe(&[3], &[1, 2], true, false),
        deps_safe(&[1], &[], true, false),
    ];
    assert_eq!(schedule_def_use(&already_bound_guard, &bound), None);
}

#[test]
fn static_conj_may_reorder_flags_ordered_ooo_and_formal_param_cases() {
    use crate::context::Context;
    use crate::lock::lock;
    use crate::obj::Obj;
    use crate::spec::{construct, SpecSource};
    use crate::state::StateMut;
    use std::fs;
    use std::sync::atomic::{AtomicU32, Ordering};
    use tla_value::Fp64;

    static SEQ: AtomicU32 = AtomicU32::new(0);
    let gate = tla_intern::exclusive();
    tla_intern::reset();
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-reorder-flag-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).expect("mkdir");
    let tla = "---- MODULE M ----\nEXTENDS Naturals\nVARIABLES x, y\nOrdered == x' = x + 1 /\\ y' = x' + 1\nOoo == x' > 0 /\\ x' = 1\nParamDom(S) == x' \\in S /\\ x' = 1\nHelper(e) == e > 0 /\\ x' = 1\nInit == x = 0 /\\ y = 0\nNext == (Ordered \\/ Ooo \\/ ParamDom({1, 2}) \\/ Helper(x')) /\\ y' = y\n====\n";
    fs::write(dir.join("M.tla"), tla).expect("write");
    let source = SpecSource {
        spec_dir: dir.clone(),
        root_name: "M".to_string(),
        config_text: "INIT Init\nNEXT Next\n".to_string(),
        standard_modules: None,
    };
    let tool = construct(&source, Fp64::from_index(0).expect("fp64")).expect("construct");
    tool.set_ext_mode(true);
    let find_body = |name: &str| {
        let tok = tla_intern::intern(name);
        let obj = lock(&tool.spec)
            .unprocessed_defns
            .get(&tok)
            .cloned()
            .expect(name);
        let Obj::Node(def) = obj else {
            panic!("not node")
        };
        tool.sema.op_def(def).body
    };
    let ordered_body = find_body("Ordered");
    let ooo_body = find_body("Ooo");
    let param_body = find_body("ParamDom");
    let helper_body = find_body("Helper");
    assert!(!tool
        .info(ordered_body)
        .expect("ordered info")
        .conj_may_reorder());
    assert!(tool.info(ooo_body).expect("ooo info").conj_may_reorder());
    assert!(tool
        .info(param_body)
        .expect("param info")
        .conj_may_reorder());
    assert!(!tool
        .info(helper_body)
        .expect("helper info")
        .conj_may_reorder());
    let helper_def = {
        let Obj::Node(def) = lock(&tool.spec)
            .unprocessed_defns
            .get(&tla_intern::intern("Helper"))
            .cloned()
            .expect("helper")
        else {
            panic!("not node")
        };
        def
    };
    let formal = tool
        .sema
        .op_def(helper_def)
        .params
        .as_ref()
        .expect("params")[0];
    let x_prime = tool
        .sema
        .op_appl(tool.sema.op_appl(ooo_body).operands[0])
        .operands[0];
    let lazy_x_prime = crate::values::LazyValue::new(&tool, x_prime, Context::empty(), false);
    let sym_ctx = Context::empty().cons(formal, Obj::Value(lazy_x_prime));
    assert!(sym_ctx.has_symbolic());
    let s1 = crate::state::State::Mut(std::sync::Arc::new(StateMut::empty()));
    let reordered = tool.reorder_conjuncts(helper_body, &sym_ctx, &s1);
    let h_ops = &tool.sema.op_appl(helper_body).operands;
    assert_eq!(reordered, Some(vec![h_ops[1], h_ops[0]]));
    drop(gate);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn issue_220_static_later_defs_and_prime_level_symbolic_tracking() {
    use crate::context::Context;
    use crate::lock::lock;
    use crate::obj::Obj;
    use crate::spec::{construct, SpecSource};
    use crate::state::StateMut;
    use crate::values::{FcnLambdaValue, FcnParams, PredVars, SetPredValue};
    use std::fs;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;
    use tla_value::{Fp64, Value};

    static SEQ: AtomicU32 = AtomicU32::new(0);
    let gate = tla_intern::exclusive();
    tla_intern::reset();
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-220-static-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).expect("mkdir");
    let tla = "---- MODULE M220 ----\nEXTENDS Naturals\nVARIABLES x, y, z\nOuterBound == /\\ y' = x' + 1\n              /\\ z' = x' + 2\nLaterDef == /\\ y' = x' + 1\n            /\\ x' = 2\nStateSet == {m \\in {1, 2} : x = m}\nStateFcn == [m \\in {1, 2} |-> x + m]\nInit == x = 0 /\\ y = 0 /\\ z = 0\nNext == /\\ x' = 1\n        /\\ OuterBound\n        /\\ LaterDef\n====\n";
    fs::write(dir.join("M220.tla"), tla).expect("write");
    let source = SpecSource {
        spec_dir: dir.clone(),
        root_name: "M220".to_string(),
        config_text: "INIT Init\nNEXT Next\n".to_string(),
        standard_modules: None,
    };
    let tool = construct(&source, Fp64::from_index(0).expect("fp64")).expect("construct");
    tool.set_ext_mode(true);
    let find_body = |name: &str| {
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
    };
    assert!(!tool
        .info(find_body("OuterBound"))
        .expect("outer bound info")
        .conj_may_reorder());
    assert!(tool
        .info(find_body("LaterDef"))
        .expect("later def info")
        .conj_may_reorder());

    let s0 = crate::state::State::Mut(Arc::new(StateMut::empty()));
    let state_set_body = find_body("StateSet");
    let sp = SetPredValue::new(
        &tool,
        PredVars::One(tla_sema::graph::Nid::NULL),
        Value::Int(1),
        state_set_body,
        state_set_body,
        Context::empty(),
        &s0,
        None,
        0,
    );
    assert!(!SetPredValue::of(&sp).expect("sp").may_have_prime());
    let sp_ctx = Context::empty().cons(state_set_body, Obj::Value(sp));
    assert!(!sp_ctx.has_symbolic());

    let state_fcn_body = find_body("StateFcn");
    let fl = FcnLambdaValue::new(
        &tool,
        FcnParams::new(vec![], vec![], vec![]),
        state_fcn_body,
        Context::empty(),
        &s0,
        None,
        0,
    );
    assert!(!FcnLambdaValue::of(&fl).expect("fl").may_have_prime());
    let fl_ctx = Context::empty().cons(state_fcn_body, Obj::Value(fl));
    assert!(!fl_ctx.has_symbolic());

    drop(gate);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn issue_220_let_primed_set_and_instance_aliasing_stay_sound() {
    use crate::action::Action;
    use crate::context::Context;
    use crate::lock::lock;
    use crate::obj::Obj;
    use crate::spec::{construct, SpecSource};
    use crate::state::{State, StateMut};
    use std::fs;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;
    use tla_value::Fp64;

    static SEQ: AtomicU32 = AtomicU32::new(0);
    let gate = tla_intern::exclusive();
    tla_intern::reset();
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-220-sound-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).expect("mkdir");
    let base = "---- MODULE Base220 ----\nEXTENDS Naturals\nVARIABLES a, b\nAliasStep == a' > 0 /\\ b' = 1\nOrderedStep == a' = 1 /\\ b' = a' + 1\n====\n";
    let main = "---- MODULE Main220 ----\nEXTENDS Naturals\nVARIABLES x, y\nHelper(e) == e # {} /\\ x' = 1\nLetPrimed == LET s == {m \\in {1, 2} : x' = m} IN Helper(s) /\\ y' = y\nAliased == INSTANCE Base220 WITH a <- x, b <- x\nDistinct == INSTANCE Base220 WITH a <- x, b <- y\nAliasedWrap == Aliased!AliasStep /\\ y' = y\nDistinctWrap == Distinct!OrderedStep\nInit == x = 0 /\\ y = 0\nNext == LetPrimed \\/ AliasedWrap \\/ DistinctWrap\n====\n";
    fs::write(dir.join("Base220.tla"), base).expect("write base");
    fs::write(dir.join("Main220.tla"), main).expect("write main");
    let source = SpecSource {
        spec_dir: dir.clone(),
        root_name: "Main220".to_string(),
        config_text: "INIT Init\nNEXT Next\n".to_string(),
        standard_modules: None,
    };
    let tool = construct(&source, Fp64::from_index(0).expect("fp64")).expect("construct");
    tool.set_ext_mode(true);
    let find_body = |name: &str| {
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
    };
    let let_node = find_body("LetPrimed");
    let aliased_wrap = find_body("AliasedWrap");
    let distinct_wrap = find_body("DistinctWrap");
    let s0 = State::Mut(Arc::new(StateMut::from_values(vec![
        tla_value::Value::Int(0),
        tla_value::Value::Int(0),
    ])));

    let let_succs = tool
        .get_next_states_of_action(&Action::unnamed(let_node, Context::empty()), &s0)
        .expect("let succs");
    assert_eq!(let_succs.len(), 1);

    let aliased_succs = tool
        .get_next_states_of_action(&Action::unnamed(aliased_wrap, Context::empty()), &s0)
        .expect("aliased succs");
    assert_eq!(aliased_succs.len(), 1);

    if let tla_sema::graph::Data::SubstIn(subst) = &tool.sema.node(distinct_wrap).data {
        let c_distinct = tool.apply_substs(&subst.substs, &Context::empty(), false);
        assert!(!c_distinct.has_symbolic());
    }
    let distinct_succs = tool
        .get_next_states_of_action(&Action::unnamed(distinct_wrap, Context::empty()), &s0)
        .expect("distinct succs");
    assert_eq!(distinct_succs.len(), 1);

    let x_tok = tla_intern::intern("x");
    let y_tok = tla_intern::intern("y");
    assert!(matches!(
        aliased_succs[0].lookup(x_tok),
        Some(tla_value::Value::Int(1))
    ));
    assert!(matches!(
        distinct_succs[0].lookup(x_tok),
        Some(tla_value::Value::Int(1))
    ));
    assert!(matches!(
        distinct_succs[0].lookup(y_tok),
        Some(tla_value::Value::Int(2))
    ));

    drop(gate);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn issue_220_deep_let_choose_helper_stays_fast_path() {
    use crate::lock::lock;
    use crate::obj::Obj;
    use crate::spec::{construct, SpecSource};
    use std::fs;
    use std::sync::atomic::{AtomicU32, Ordering};
    use tla_value::Fp64;

    static SEQ: AtomicU32 = AtomicU32::new(0);
    let gate = tla_intern::exclusive();
    tla_intern::reset();
    let dir = std::env::temp_dir().join(format!(
        "tlcrs-220-depth-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).expect("mkdir");
    let tla = "---- MODULE BaseDepth220 ----\nEXTENDS Integers, FiniteSets\nCONSTANTS Nodes, MaxVal\nVARIABLES val, epoch, log, ready, tag\nInit == /\\ val = [n \\in Nodes |-> 0]\n        /\\ epoch = [n \\in Nodes |-> 0]\n        /\\ log = [n \\in Nodes |-> {}]\n        /\\ ready = [n \\in Nodes |-> FALSE]\n        /\\ tag = [n \\in Nodes |-> 0]\nCommitStep(n, v) == /\\ val' = [val EXCEPT ![n] = v]\n                    /\\ epoch' = [epoch EXCEPT ![n] = @ + 1]\nFinishStep(n) ==\n    LET active == {m \\in Nodes : val'[m] > 0}\n        snap   == [m \\in Nodes |-> val'[m] + epoch'[m]]\n        best   == CHOOSE m \\in Nodes : \\A k \\in Nodes : snap[m] >= snap[k]\n    IN /\\ log' = [log EXCEPT ![n] = @ \\cup {val'[n]}]\n       /\\ ready' = [ready EXCEPT ![n] = (Cardinality(active) >= 2 /\\ snap[best] >= 2)]\n       /\\ tag' = [tag EXCEPT ![n] = IF snap[n] > MaxVal THEN MaxVal ELSE snap[n]]\nAdvance(n) ==\n    \\E v \\in 1..MaxVal :\n        /\\ val[n] < v\n        /\\ epoch[n] < MaxVal\n        /\\ CommitStep(n, v)\n        /\\ FinishStep(n)\nNext == \\E n \\in Nodes : Advance(n)\n====\n";
    fs::write(dir.join("BaseDepth220.tla"), tla).expect("write");
    let source = SpecSource {
        spec_dir: dir.clone(),
        root_name: "BaseDepth220".to_string(),
        config_text: "CONSTANTS\n  Nodes = {1, 2}\n  MaxVal = 2\nINIT Init\nNEXT Next\n"
            .to_string(),
        standard_modules: None,
    };
    let tool = construct(&source, Fp64::from_index(0).expect("fp64")).expect("construct");
    tool.set_ext_mode(true);
    let find_body = |name: &str| {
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
    };
    let finish_let = find_body("FinishStep");
    let finish_body = match &tool.sema.node(finish_let).data {
        tla_sema::graph::Data::LetIn(let_in) => let_in.body,
        _ => panic!("expected LetIn"),
    };
    let advance_exists = find_body("Advance");
    let advance_conj = tool.sema.op_appl(advance_exists).operands[0];
    assert!(!tool
        .info(finish_body)
        .expect("finish info")
        .conj_may_reorder());
    assert!(!tool
        .info(advance_conj)
        .expect("advance info")
        .conj_may_reorder());
    drop(gate);
    let _ = fs::remove_dir_all(&dir);
}
