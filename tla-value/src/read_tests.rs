//! Fixtures of CD-TLARS-104: a read of a normalized function or record takes no lock on the shared lists.
//!
//! The two `hold_*` helpers are the only lines that know where a shared list lives.

use std::sync::Arc;

use crate::fcn_rcd::FcnRcd;
use crate::record::Record;
use crate::test_support::{answer_in_time, fcn_of, fresh, ints, record_of};
use crate::value::Value;

fn hold_domain(fcn: &FcnRcd) -> impl Sized + '_ {
    fcn.hold_domain_for_test()
}

fn hold_names(record: &Record) -> impl Sized + '_ {
    record.hold_names_for_test()
}

fn domain_text(fcn: &FcnRcd) -> Vec<String> {
    (0..fcn.domain_len())
        .map(|i| fcn.domain_at(i).text().expect("prints"))
        .collect()
}

fn values_text(fcn: &FcnRcd) -> Vec<String> {
    (0..fcn.raw_len())
        .map(|i| fcn.value_at(i).text().expect("prints"))
        .collect()
}

#[test]
fn a_normalized_function_reads_its_domain_while_the_list_is_held() {
    let _gate = fresh();
    let value = Value::fcn(ints(&[1, 2, 3]), ints(&[10, 20, 30]), true);
    let fcn = fcn_of(&value);
    let held = hold_domain(&fcn);
    let reader = Arc::clone(&fcn);
    let answer = answer_in_time(move || {
        let len = reader.domain_len();
        let first = reader.with_domain(0, |d| d.text()).expect("prints");
        let second = reader.domain_at(1).text().expect("prints");
        (len, first, second)
    });
    drop(held);
    assert_eq!(
        answer,
        Some((3, "1".to_string(), "2".to_string())),
        "a read of a normalized domain waited for the lock"
    );
}

#[test]
fn a_normalized_record_reads_its_names_while_the_list_is_held() {
    let _gate = fresh();
    let (Value::Str(a), Value::Str(b)) = (Value::string("a"), Value::string("b")) else {
        panic!("a string value")
    };
    let value = Value::record(vec![a, b], ints(&[1, 2]), true);
    let record = record_of(&value);
    let held = hold_names(&record);
    let reader = Arc::clone(&record);
    let answer = answer_in_time(move || (reader.len(), reader.name_at(1)));
    drop(held);
    assert_eq!(
        answer,
        Some((2, b)),
        "a read of a normalized record waited for the lock"
    );
}

#[test]
fn an_open_function_reads_the_same_before_and_after_it_is_normalized() {
    let _gate = fresh();
    let value = Value::fcn(ints(&[2, 1]), ints(&[20, 10]), false);
    let fcn = fcn_of(&value);
    assert_eq!(domain_text(&fcn), ["2", "1"]);
    assert_eq!(values_text(&fcn), ["20", "10"]);
    fcn.normalize().expect("no duplicate");
    assert_eq!(domain_text(&fcn), ["1", "2"]);
    assert_eq!(values_text(&fcn), ["10", "20"]);
    assert!(fcn.is_normalized());
}

/// The jar shares the domain array of `deepCopy` and sorts it in place (`FcnRcdValue.normalize`).
/// The other copy then has a sorted domain and its own unsorted values. The port keeps that.
#[test]
fn a_copy_of_an_open_function_sees_the_domain_that_the_other_one_sorts() {
    let _gate = fresh();
    let original = Value::fcn(ints(&[3, 1, 2]), ints(&[30, 10, 20]), false);
    let copy = original.deep_copy().expect("copies");
    let (first, second) = (fcn_of(&original), fcn_of(&copy));
    first.normalize().expect("no duplicate");
    assert_eq!(domain_text(&second), ["1", "2", "3"]);
    assert_eq!(values_text(&second), ["30", "10", "20"]);
    assert!(!second.is_normalized());
    second.normalize().expect("no duplicate");
    assert_eq!(domain_text(&second), ["1", "2", "3"]);
    assert_eq!(values_text(&second), ["30", "10", "20"]);
    assert_eq!(values_text(&first), ["10", "20", "30"]);
}

#[test]
fn a_function_with_a_repeated_domain_element_keeps_its_error_text() {
    let _gate = fresh();
    let value = Value::fcn(ints(&[2, 1, 2]), ints(&[1, 2, 3]), false);
    let fcn = fcn_of(&value);
    let error = fcn.normalize().expect_err("a repeated element");
    assert!(
        error
            .message
            .ends_with("\noccurs multiple times in the function domain."),
        "{}",
        error.message
    );
    assert!(!fcn.is_normalized());
}
