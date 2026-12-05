//! Fixtures of CD-TLARS-108 (T03): objects that more than one search thread reads.
//!
//! Three of them must fail on the code before the card and pass after it:
//! - a read of a normalized function, record or set takes no lock (design D3);
//! - two threads that normalize one open shared function never panic (side task ST-0077, design D4).
//!
//! The stress test at the end passes on both. It guards the memory order of the unlocked read:
//! a reader that sees the normalized mark must see the final values.

use std::sync::{Arc, Barrier};

use crate::test_support::{answer_in_time, fcn_of, fresh, ints, record_of, set_of};
use crate::value::Value;

#[test]
fn a_normalized_function_reads_its_values_while_the_values_lock_is_held() {
    let _gate = fresh();
    let value = Value::fcn(ints(&[1, 2, 3]), ints(&[10, 20, 30]), true);
    let fcn = fcn_of(&value);
    let held = fcn.hold_values_for_test();
    let reader = Arc::clone(&fcn);
    let answer = answer_in_time(move || {
        let len = reader.raw_len();
        let second = reader.value_at(1).text().expect("prints");
        let third = reader.with_value(2, |v| v.text()).expect("prints");
        (len, second, third)
    });
    drop(held);
    assert_eq!(
        answer,
        Some((3, "20".to_string(), "30".to_string())),
        "a read of a normalized function waited for the values lock"
    );
}

#[test]
fn a_normalized_record_reads_its_values_while_the_values_lock_is_held() {
    let _gate = fresh();
    let (Value::Str(a), Value::Str(b)) = (Value::string("a"), Value::string("b")) else {
        panic!("a string value")
    };
    let value = Value::record(vec![a, b], ints(&[1, 2]), true);
    let record = record_of(&value);
    let held = record.hold_values_for_test();
    let reader = Arc::clone(&record);
    let answer = answer_in_time(move || {
        let first = reader.value_at(0).text().expect("prints");
        let second = reader.with_value(1, |v| v.text()).expect("prints");
        (first, second)
    });
    drop(held);
    assert_eq!(
        answer,
        Some(("1".to_string(), "2".to_string())),
        "a read of a normalized record waited for the values lock"
    );
}

#[test]
fn a_normalized_set_reads_its_elements_while_the_elements_lock_is_held() {
    let _gate = fresh();
    let value = Value::set(ints(&[1, 2, 3]), true);
    let set = set_of(&value);
    let held = set.hold_elems_for_test();
    let reader = Arc::clone(&set);
    let answer = answer_in_time(move || {
        let len = reader.raw_len();
        let second = reader.raw_at(1).text().expect("prints");
        let member = reader.member(&Value::Int(3)).expect("compares");
        (len, second, member)
    });
    drop(held);
    assert_eq!(
        answer,
        Some((3, "2".to_string(), true)),
        "a read of a normalized set waited for the elements lock"
    );
}

/// ST-0077. After `deepCopy` two functions share one open domain. The pool can normalize both on
/// two threads at the same time. Before the card this panicked (`attempt to subtract with
/// overflow`) or lost a domain element.
#[test]
fn two_threads_that_normalize_one_open_function_never_panic() {
    let _gate = fresh();
    let domain: Vec<i32> = (0..12).rev().collect();
    let values: Vec<i32> = domain.iter().map(|n| n * 10).collect();
    for round in 0..3000 {
        let value = Value::fcn(ints(&domain), ints(&values), false);
        let copy = value.deep_copy().expect("copies");
        let owners = [fcn_of(&value), fcn_of(&copy)];
        let start = Arc::new(Barrier::new(2));
        let handles: Vec<_> = owners
            .iter()
            .map(|owner| {
                let (owner, start) = (Arc::clone(owner), Arc::clone(&start));
                std::thread::spawn(move || {
                    start.wait();
                    owner.normalize()
                })
            })
            .collect();
        for handle in handles {
            handle
                .join()
                .unwrap_or_else(|_| panic!("normalize panicked in round {round}"))
                .unwrap_or_else(|e| panic!("normalize failed in round {round}: {}", e.message));
        }
        let sorted: Vec<String> = (0..12).map(|n| n.to_string()).collect();
        for owner in &owners {
            let seen: Vec<String> = (0..owner.domain_len())
                .map(|i| owner.domain_at(i).text().expect("prints"))
                .collect();
            assert_eq!(seen, sorted, "round {round}");
            assert!(owner.is_normalized(), "round {round}");
        }
    }
}

/// A reader that sees the normalized mark must see the final values. A normalizer runs while
/// three readers poll the mark. This guards the memory order of the unlocked read of design D3.
#[test]
fn a_reader_that_sees_the_normalized_mark_sees_the_final_values() {
    let _gate = fresh();
    let domain: Vec<i32> = (0..64).rev().collect();
    let values: Vec<i32> = domain.iter().map(|n| n * 10).collect();
    for round in 0..300 {
        let value = Value::fcn(ints(&domain), ints(&values), false);
        let fcn = fcn_of(&value);
        let start = Arc::new(Barrier::new(4));
        let readers: Vec<_> = (0..3)
            .map(|_| {
                let (fcn, start) = (Arc::clone(&fcn), Arc::clone(&start));
                std::thread::spawn(move || {
                    start.wait();
                    while !fcn.is_normalized() {
                        std::hint::spin_loop();
                    }
                    (0..64).all(|i| fcn.value_at(i).text().expect("prints") == (i * 10).to_string())
                })
            })
            .collect();
        start.wait();
        fcn.normalize().expect("no duplicate");
        for reader in readers {
            assert!(
                reader.join().expect("the reader did not panic"),
                "a reader saw values that were not final (round {round})"
            );
        }
    }
}

#[test]
fn unshared_copy_never_confuses_distinct_domains_or_record_schemas_under_churn() {
    let _gate = fresh();
    let w1 = Value::model("w1");
    let w2 = Value::model("w2");
    let r1 = Value::model("r1");
    let r2 = Value::model("r2");
    let r3 = Value::model("r3");
    let f_a = tla_intern::intern("slots");
    let f_b = tla_intern::intern("readers");
    let f_c = tla_intern::intern("writers");

    let (tx, rx) = std::sync::mpsc::sync_channel::<(usize, Value, Value)>(64);
    let consumer = std::thread::spawn(move || {
        while let Ok((expected_len, fcn_val, rcd_val)) = rx.recv() {
            let unshared_f = fcn_val.unshared_copy();
            let fcn = fcn_of(&unshared_f);
            assert_eq!(fcn.domain_len(), expected_len);
            assert_eq!(fcn.raw_len(), expected_len);

            let unshared_r = rcd_val.unshared_copy();
            let rcd = record_of(&unshared_r);
            assert_eq!(rcd.len(), expected_len);
        }
    });

    for round in 0..4000usize {
        let (expected_len, fcn, rcd) = match round % 3 {
            0 => (
                2,
                Value::fcn(vec![w1.clone(), w2.clone()], ints(&[-1, -1]), true),
                Value::record(vec![f_a, f_b], ints(&[1, 2]), true),
            ),
            1 => (
                3,
                Value::fcn(
                    vec![r1.clone(), r2.clone(), r3.clone()],
                    ints(&[0, 0, 0]),
                    true,
                ),
                Value::record(vec![f_a, f_b, f_c], ints(&[1, 2, 3]), true),
            ),
            _ => (
                5,
                Value::fcn(
                    vec![w1.clone(), w2.clone(), r1.clone(), r2.clone(), r3.clone()],
                    ints(&[1, 2, 3, 4, 5]),
                    true,
                ),
                Value::record(
                    vec![
                        tla_intern::intern("a"),
                        tla_intern::intern("b"),
                        tla_intern::intern("c"),
                        tla_intern::intern("d"),
                        tla_intern::intern("e"),
                    ],
                    ints(&[1, 2, 3, 4, 5]),
                    true,
                ),
            ),
        };
        fcn.normalize().unwrap();
        rcd.normalize().unwrap();
        tx.send((expected_len, fcn, rcd)).unwrap();
    }
    drop(tx);
    consumer
        .join()
        .expect("consumer thread panicked on ABA domain/record mismatch");
}
