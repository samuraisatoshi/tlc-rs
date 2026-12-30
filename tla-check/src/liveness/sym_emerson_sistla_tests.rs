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

#[test]
fn stabilizer_left_cosets_are_invariant_on_s3_and_s4() {
    use super::super::sym_quotient::SymStabilizer;

    let _gate = tla_intern::exclusive();
    tla_intern::reset();
    model::init();
    let p = [mv("p1"), mv("p2"), mv("p3"), mv("p4")];
    model::set_values();

    let perm_from = |img: &[usize]| {
        let mut perm = MVPerm::new();
        for (i, &j) in img.iter().enumerate() {
            if i != j {
                perm.put(&p[i], &p[j]).expect("put");
            }
        }
        perm
    };

    let s3_gens = [perm_from(&[1, 0, 2]), perm_from(&[0, 2, 1])];
    let mut s3_all = vec![MVPerm::new()];
    let mut i = 0;
    while i < s3_all.len() {
        for g in &s3_gens {
            let c = s3_all[i].compose(g);
            if !s3_all.contains(&c) {
                s3_all.push(c);
            }
        }
        i += 1;
    }
    let s3 = SymGroup::from_perms(&s3_all);
    assert!(s3.closed);
    assert_eq!(s3.perms.len(), 6);

    let full_s3 = SymStabilizer::from_fixed_values(&s3, &[]);
    assert_eq!(full_s3.subgroup.len(), 6);
    assert_eq!(full_s3.coset_count, 1);

    let stab_p1_s3 = SymStabilizer::from_fixed_values(&s3, &[Value::Model(p[0])]);
    assert_eq!(stab_p1_s3.subgroup.len(), 2);
    assert_eq!(stab_p1_s3.coset_count, 3);
    for gamma in 0..6 {
        for g in 0..6 {
            for &h in &stab_p1_s3.subgroup {
                let lhs = stab_p1_s3.coset_of[s3.mul[gamma][g]];
                let rhs = stab_p1_s3.coset_of[s3.mul[gamma][s3.mul[g][h]]];
                assert_eq!(lhs, rhs);
            }
        }
    }

    let s4_gens = [perm_from(&[1, 0, 2, 3]), perm_from(&[1, 2, 3, 0])];
    let mut s4_all = vec![MVPerm::new()];
    let mut j = 0;
    while j < s4_all.len() {
        for g in &s4_gens {
            let c = s4_all[j].compose(g);
            if !s4_all.contains(&c) {
                s4_all.push(c);
            }
        }
        j += 1;
    }
    let s4 = SymGroup::from_perms(&s4_all);
    assert!(s4.closed);
    assert_eq!(s4.perms.len(), 24);

    let full_s4 = SymStabilizer::from_fixed_values(&s4, &[]);
    assert_eq!(full_s4.subgroup.len(), 24);
    assert_eq!(full_s4.coset_count, 1);

    let procs = Value::Set(std::sync::Arc::new(tla_value::set_enum::SetEnum::new(
        p.iter().copied().map(Value::Model).collect(),
        false,
    )));
    let set_stab_s4 = SymStabilizer::from_fixed_values(&s4, &[procs]);
    assert_eq!(set_stab_s4.subgroup.len(), 24);
    assert_eq!(set_stab_s4.coset_count, 1);

    let stab_p1_s4 = SymStabilizer::from_fixed_values(&s4, &[Value::Model(p[0])]);
    assert_eq!(stab_p1_s4.subgroup.len(), 6);
    assert_eq!(stab_p1_s4.coset_count, 4);
    for gamma in 0..24 {
        for g in 0..24 {
            for &h in &stab_p1_s4.subgroup {
                let lhs = stab_p1_s4.coset_of[s4.mul[gamma][g]];
                let rhs = stab_p1_s4.coset_of[s4.mul[gamma][s4.mul[g][h]]];
                assert_eq!(lhs, rhs);
            }
        }
    }

    let all_vals: Vec<Value> = p.iter().copied().map(Value::Model).collect();
    let stab_all_s4 = SymStabilizer::from_fixed_values(&s4, &all_vals);
    assert_eq!(stab_all_s4.subgroup.len(), 1);
    assert_eq!(stab_all_s4.coset_count, 24);
}
