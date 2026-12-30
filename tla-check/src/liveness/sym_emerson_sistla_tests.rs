use tla_value::model;
use tla_value::{MVPerm, Value};

use super::SymGroup;

fn mv(name: &str) -> tla_value::model::ModelValue {
    match model::make(name) {
        Value::Model(m) => m,
        _ => panic!("expected model value"),
    }
}

#[test]
fn sym_group_satisfies_group_axioms_on_non_abelian_s3() {
    let _gate = tla_intern::exclusive();
    tla_intern::reset();
    model::init();
    let a = mv("a");
    let b = mv("b");
    let c = mv("c");
    model::set_values();

    let mut swap_ab = MVPerm::new();
    swap_ab.put(&a, &b).expect("put");
    swap_ab.put(&b, &a).expect("put");

    let mut swap_bc = MVPerm::new();
    swap_bc.put(&b, &c).expect("put");
    swap_bc.put(&c, &b).expect("put");

    let mut cycle = MVPerm::new();
    cycle.put(&a, &b).expect("put");
    cycle.put(&b, &c).expect("put");
    cycle.put(&c, &a).expect("put");

    let mut cycle_inv = MVPerm::new();
    cycle_inv.put(&a, &c).expect("put");
    cycle_inv.put(&c, &b).expect("put");
    cycle_inv.put(&b, &a).expect("put");

    let mut swap_ac = MVPerm::new();
    swap_ac.put(&a, &c).expect("put");
    swap_ac.put(&c, &a).expect("put");

    let group = SymGroup::from_perms(&[swap_ab, swap_bc, cycle, cycle_inv, swap_ac]);
    assert_eq!(group.perms.len(), 6);
    assert!(group.perms[0].is_identity());

    for g in 0..6 {
        assert_eq!(group.mul[0][g], g);
        assert_eq!(group.mul[g][0], g);
        assert_eq!(group.mul[g][group.inv[g]], 0);
        assert_eq!(group.mul[group.inv[g]][g], 0);
        for h in 0..6 {
            let expected = group.perms[g].compose(&group.perms[h]);
            assert_eq!(group.perms[group.mul[g][h]], expected);
        }
    }

    let mut found_non_comm = false;
    for g in 0..6 {
        for h in 0..6 {
            if group.mul[g][h] != group.mul[h][g] {
                found_non_comm = true;
            }
        }
    }
    assert!(found_non_comm);
}

#[test]
fn orbit_buckets_separate_distinct_orbits_on_sym_fp_collision() {
    use std::collections::HashMap;
    use std::sync::Arc;
    use tla_eval::state::StateMut;

    let _gate = tla_intern::exclusive();
    tla_intern::reset();
    model::init();
    let a = mv("a");
    let b = mv("b");
    model::set_values();

    let mut swap = MVPerm::new();
    swap.put(&a, &b).expect("put");
    swap.put(&b, &a).expect("put");
    let group = SymGroup::from_perms(&[swap]);

    let mut buckets: HashMap<u64, Vec<usize>> = HashMap::new();
    let mut reps: Vec<Arc<StateMut>> = Vec::new();
    let s_aa = Arc::new(StateMut::from_values(vec![
        Value::Model(a),
        Value::Model(a),
    ]));
    let s_ab = Arc::new(StateMut::from_values(vec![
        Value::Model(a),
        Value::Model(b),
    ]));
    let s_ba = Arc::new(StateMut::from_values(vec![
        Value::Model(b),
        Value::Model(a),
    ]));

    let collided_fp = 42u64;
    let (idx0, perm0) =
        super::resolve_orbit(&group, &mut buckets, &mut reps, collided_fp, &s_aa).expect("s_aa");
    let (idx1, perm1) =
        super::resolve_orbit(&group, &mut buckets, &mut reps, collided_fp, &s_ab).expect("s_ab");
    let (idx2, perm2) =
        super::resolve_orbit(&group, &mut buckets, &mut reps, collided_fp, &s_ba).expect("s_ba");

    assert_eq!((idx0, perm0), (0, 0));
    assert_eq!((idx1, perm1), (1, 0));
    assert_eq!(idx2, 1);
    assert_ne!(perm2, 0);
    assert_eq!(reps.len(), 2);
    assert_eq!(buckets.get(&collided_fp).map(Vec::len), Some(2));
}
