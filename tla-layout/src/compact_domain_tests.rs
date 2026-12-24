use tla_intern::intern;
use tla_value::{state_fingerprint, Fp64, Value};

use crate::compact_domain::{analyze_sorted_ints, should_compact_sorted_ints};
use crate::{FiniteType, Kind, LayoutError, StateLayout, StateShape};

fn fp64() -> Fp64 {
    Fp64::from_index(0).expect("polynomial 0")
}

fn fresh() -> tla_intern::Exclusive {
    let gate = tla_intern::exclusive();
    tla_intern::reset();
    tla_value::model::init();
    gate
}

#[test]
fn sparsity_thresholds_keep_dense_ranges_unboxed_and_compact_sparse_sets() {
    let dense_small: Vec<i32> = (0..10).collect();
    assert!(!should_compact_sorted_ints(&dense_small));

    let dense_wide: Vec<i32> = (0..100).collect();
    assert!(!should_compact_sorted_ints(&dense_wide));

    let sparse_epochs = [0, 1_000, 1_000_000];
    let stats = analyze_sorted_ints(&sparse_epochs);
    assert!(stats.compacted);
    assert_eq!(stats.cardinality, 3);
    assert_eq!(stats.span, 1_000_001);

    let sparse_ports = [80, 443, 8080, 65_000];
    assert!(should_compact_sorted_ints(&sparse_ports));

    let single = [1_000_000];
    assert!(!should_compact_sorted_ints(&single));
}

#[test]
fn from_set_and_state_shape_compact_sparse_ints_with_exact_roundtrip_and_fp() {
    let _gate = fresh();
    let sparse_vals = [0, 1_000, 1_000_000];
    let sparse_set = Value::set(sparse_vals.iter().copied().map(Value::Int).collect(), false);
    let ty = FiniteType::from_set(&sparse_set).expect("from_set");
    assert!(
        matches!(ty.kind(), Kind::Enum(_)),
        "expected Kind::Enum, got {ty}"
    );
    assert_eq!(ty.slots(), 1);

    let (epoch_var, port_var, active_var) = (intern("epoch"), intern("port"), intern("active"));
    let mut shape = StateShape::new(vec![epoch_var, port_var, active_var]);
    let samples = [
        vec![
            Value::Int(0),
            Value::Int(80),
            Value::set(vec![Value::Int(0)], false),
        ],
        vec![
            Value::Int(1_000),
            Value::Int(443),
            Value::set(vec![Value::Int(0), Value::Int(1_000)], false),
        ],
        vec![
            Value::Int(1_000_000),
            Value::Int(65_000),
            Value::set(vec![Value::Int(1_000_000)], false),
        ],
    ];
    for sample in &samples {
        shape.observe(sample).expect("observe");
    }
    let layout = shape.into_layout().expect("layout");
    assert!(matches!(layout.vars()[0].ty.kind(), Kind::Enum(_)));
    assert!(matches!(layout.vars()[1].ty.kind(), Kind::Enum(_)));

    for sample in &samples {
        let mut slots = vec![0u64; layout.slots()];
        layout.encode(sample, &mut slots).expect("encode");
        let decoded = layout.decode(&slots).expect("decode");
        for (a, b) in decoded.iter().zip(sample.iter()) {
            assert!(a.equals(b).expect("eq"));
        }
        assert_eq!(
            layout.fingerprint(&fp64(), &slots).expect("flat fp"),
            state_fingerprint(&fp64(), sample).expect("ref fp")
        );
        assert_eq!(
            layout.fingerprint(&fp64(), &slots).expect("flat fp"),
            layout.fingerprint_reference(&fp64(), &slots).expect("ref2")
        );
    }

    let mut oob = vec![0u64; layout.slots()];
    let bad = vec![Value::Int(500), Value::Int(80), Value::set(vec![], true)];
    assert!(matches!(
        layout.encode(&bad, &mut oob),
        Err(LayoutError::Outside(_))
    ));
}

#[test]
fn sparse_int_function_range_preserves_bit_identical_fingerprints() {
    let _gate = fresh();
    let nodes = [Value::model("n1"), Value::model("n2")];
    let epochs = Value::set(
        vec![Value::Int(0), Value::Int(10_000), Value::Int(100_000)],
        false,
    );
    let range_ty = FiniteType::from_set(&epochs).expect("range");
    assert!(matches!(range_ty.kind(), Kind::Enum(_)));
    let fcn_ty = FiniteType::fcn(
        crate::Domain::Keys(std::sync::Arc::new(
            crate::Universe::new(nodes.to_vec()).expect("universe"),
        )),
        range_ty,
    )
    .expect("fcn");
    let layout = StateLayout::new(vec![(intern("f"), fcn_ty)]).expect("layout");
    let val = Value::fcn(
        nodes.to_vec(),
        vec![Value::Int(10_000), Value::Int(100_000)],
        true,
    );
    let mut slots = vec![0u64; layout.slots()];
    layout
        .encode(std::slice::from_ref(&val), &mut slots)
        .expect("encode");
    assert_eq!(
        layout.fingerprint(&fp64(), &slots).expect("flat fp"),
        state_fingerprint(&fp64(), std::slice::from_ref(&val)).expect("ref fp")
    );
    let back = layout.decode(&slots).expect("decode");
    assert!(back[0].equals(&val).expect("eq"));
}
