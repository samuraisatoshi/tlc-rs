use crate::fp64::Fp64;
use crate::model;
use crate::ordinal_sym::OrdinalSymmetry;
use crate::value::Value;

fn int_set(items: &[i32]) -> Value {
    Value::set(items.iter().copied().map(Value::Int).collect(), false)
}

fn vals_eq(a: &[Value], b: &[Value]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b.iter())
            .all(|(x, y)| x.equals(y).unwrap_or(false))
}

#[test]
fn ordinal_symmetry_is_idempotent_and_preserves_order() {
    let _gate = crate::test_support::fresh();
    let dom = int_set(&[1, 2, 3, 4, 5]);
    let ord = OrdinalSymmetry::from_domain(&dom).expect("ordinal");
    let fp64 = Fp64::from_index(0).expect("fp64");

    let s1 = vec![Some(Value::Int(2)), Some(Value::Int(5))];
    let s2 = vec![Some(Value::Int(1)), Some(Value::Int(4))];
    let s3 = vec![Some(Value::Int(3)), Some(Value::Int(5))];

    let c1 = ord.canonicalize_slots(&s1).expect("canon s1");
    let c2 = ord.canonicalize_slots(&s2).expect("canon s2");
    let c3 = ord.canonicalize_slots(&s3).expect("canon s3");
    assert!(vals_eq(&c1, &[Value::Int(1), Value::Int(2)]));
    assert!(vals_eq(&c2, &c1));
    assert!(vals_eq(&c3, &c1));

    let c1_twice = ord
        .canonicalize_slots(&c1.iter().cloned().map(Some).collect::<Vec<_>>())
        .expect("idempotent");
    assert!(vals_eq(&c1_twice, &c1));

    let f1 = ord.fingerprint_slots(&fp64, &s1).expect("fp1");
    let f2 = ord.fingerprint_slots(&fp64, &s2).expect("fp2");
    let f3 = ord.fingerprint_slots(&fp64, &s3).expect("fp3");
    assert_eq!(f1, f2);
    assert_eq!(f2, f3);

    let rev = vec![Some(Value::Int(5)), Some(Value::Int(2))];
    let crev = ord.canonicalize_slots(&rev).expect("canon rev");
    assert!(vals_eq(&crev, &[Value::Int(2), Value::Int(1)]));
    assert_ne!(ord.fingerprint_slots(&fp64, &rev).expect("fp rev"), f1);
}

#[test]
fn ordinal_symmetry_rewrites_nested_structures_and_keeps_other_values() {
    let _gate = crate::test_support::fresh();
    let dom = int_set(&[1, 2, 3, 4]);
    let ord = OrdinalSymmetry::from_domain(&dom).expect("ordinal");
    let nested = vec![
        Some(Value::tuple(vec![Value::Int(4), Value::Int(2)])),
        Some(int_set(&[4, 2, 99])),
        Some(Value::string("tag")),
    ];
    let canon = ord.canonicalize_slots(&nested).expect("canon");
    assert!(canon[0]
        .equals(&Value::tuple(vec![Value::Int(2), Value::Int(1)]))
        .expect("eq0"));
    assert!(canon[1].equals(&int_set(&[2, 1, 99])).expect("eq1"));
    assert!(canon[2].equals(&Value::string("tag")).expect("eq2"));
}

#[test]
fn ordinal_symmetry_supports_model_value_domains() {
    let _gate = crate::test_support::fresh();
    let m1 = model::make("m1");
    let m2 = model::make("m2");
    let m3 = model::make("m3");
    model::set_values();
    let dom = Value::set(vec![m1, m2.clone(), m3.clone()], false);
    let ord = OrdinalSymmetry::from_domain(&dom).expect("model ordinal");
    let s1 = vec![Some(m2.clone()), Some(m3)];
    let s2 = vec![Some(model::make("m1")), Some(m2)];
    let c1 = ord.canonicalize_slots(&s1).expect("c1");
    let c2 = ord.canonicalize_slots(&s2).expect("c2");
    assert!(vals_eq(&c1, &c2));
}

#[test]
fn ordinal_symmetry_rejects_empty_and_mixed_domains() {
    let _gate = crate::test_support::fresh();
    assert!(OrdinalSymmetry::from_domain(&int_set(&[])).is_err());
    let mixed = Value::set(vec![Value::Int(1), Value::string("a")], false);
    assert!(OrdinalSymmetry::from_domain(&mixed).is_err());
}
