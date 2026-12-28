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
