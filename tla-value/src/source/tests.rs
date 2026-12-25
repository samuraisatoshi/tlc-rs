use super::*;
use crate::error::{fail, ErrorClass};

fn set_of_one() -> Value {
    Value::set(vec![Value::Int(1)], false)
}

/// Liga o registro e desliga ao sair do teste, mesmo se o teste falha.
struct Recording;

impl Recording {
    fn on() -> Recording {
        begin();
        Recording
    }
}

impl Drop for Recording {
    fn drop(&mut self) {
        end();
    }
}

#[test]
fn nothing_is_marked_while_the_thread_is_not_recording() {
    let value = set_of_one();
    let value = mark(value, 7);
    assert_eq!(origin_of(&value), None);
}

#[test]
fn a_mark_belongs_to_the_object_and_not_to_an_equal_value() {
    let _recording = Recording::on();
    let marked = mark(set_of_one(), 7);
    assert_eq!(origin_of(&marked), Some(7));
    assert_eq!(
        origin_of(&marked.clone()),
        Some(7),
        "o mesmo objeto compartilhado"
    );
    assert_eq!(
        origin_of(&set_of_one()),
        None,
        "outro objeto com o mesmo conteúdo"
    );
}

#[test]
fn marking_again_replaces_the_origin_of_the_same_object() {
    let _recording = Recording::on();
    let value = mark(set_of_one(), 3);
    let value = mark(value, 9);
    assert_eq!(origin_of(&value), Some(9));
}

#[test]
fn values_without_an_object_of_their_own_cannot_be_marked() {
    let _gate = tla_intern::exclusive();
    let _recording = Recording::on();
    for value in [
        Value::Bool(true),
        Value::Int(4),
        Value::string("a"),
        Value::interval(1, 4),
        Value::Undef,
    ] {
        let value = mark(value, 1);
        assert_eq!(origin_of(&value), None);
    }
}

#[test]
fn the_marks_are_forgotten_when_the_recording_ends() {
    let value = {
        let _recording = Recording::on();
        mark(set_of_one(), 5)
    };
    assert_eq!(origin_of(&value), None);
    let _again = Recording::on();
    assert_eq!(
        origin_of(&value),
        None,
        "a nova reexecução começa sem marcas"
    );
}

#[test]
fn a_marked_value_wraps_the_exception_of_its_operation() {
    let _recording = Recording::on();
    let value = mark(set_of_one(), 7);
    let error = guard(&value, || fail::<i32>("estouro")).unwrap_err();
    assert_eq!(error.class, ErrorClass::Fingerprint);
    assert_eq!(error.message, "estouro");
    assert_eq!(error.origins, vec![7]);
}

#[test]
fn the_wrapping_values_are_listed_from_the_innermost_to_the_outermost() {
    let _recording = Recording::on();
    let inner = mark(set_of_one(), 7);
    let outer = mark(Value::tuple(vec![inner.clone()]), 8);
    let error = guard(&outer, || guard(&inner, || fail::<i32>("estouro"))).unwrap_err();
    assert_eq!(error.origins, vec![7, 8]);
    assert_eq!(error.message, "estouro", "o motivo é o da exceção original");
}

#[test]
fn an_unmarked_value_lets_the_exception_through_as_it_was() {
    let _recording = Recording::on();
    let error = guard(&set_of_one(), || fail::<i32>("estouro")).unwrap_err();
    assert_eq!(error.class, ErrorClass::TlcRuntime);
    assert!(error.origins.is_empty());
}

#[test]
fn an_exception_that_passes_through_unmarked_values_keeps_only_the_marked_ones() {
    let _recording = Recording::on();
    let marked = mark(set_of_one(), 4);
    let plain = Value::tuple(vec![marked.clone()]);
    let error = guard(&plain, || guard(&marked, || fail::<i32>("x"))).unwrap_err();
    assert_eq!(error.origins, vec![4]);
}

#[test]
fn the_stop_and_the_limit_pass_through_without_being_wrapped() {
    let _recording = Recording::on();
    let value = mark(set_of_one(), 7);
    let stop = guard(&value, || Err::<i32, _>(ValueError::stop())).unwrap_err();
    assert_eq!(stop.class, ErrorClass::Stop);
    let limit = guard(&value, || Err::<i32, _>(ValueError::limit())).unwrap_err();
    assert_eq!(limit.class, ErrorClass::LimitReached);
    assert!(limit.origins.is_empty());
}

#[test]
fn a_java_exception_that_is_a_panic_is_wrapped_with_its_message() {
    let _recording = Recording::on();
    let value = mark(set_of_one(), 7);
    let error = guard(&value, || -> VResult<i32> {
        panic!("NullPointerException: valor nulo")
    })
    .unwrap_err();
    assert_eq!(error.class, ErrorClass::Fingerprint);
    assert_eq!(error.message, "valor nulo");
    assert_eq!(error.origins, vec![7]);
}

#[test]
fn a_panic_that_is_not_a_java_exception_is_not_wrapped() {
    let _recording = Recording::on();
    let value = mark(set_of_one(), 7);
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = guard(&value, || -> VResult<i32> { panic!("defeito do código") });
    }));
    assert!(outcome.is_err());
}

#[test]
fn without_a_recording_the_operation_runs_as_it_is() {
    let value = set_of_one();
    let error = guard(&value, || fail::<i32>("estouro")).unwrap_err();
    assert_eq!(error.class, ErrorClass::TlcRuntime);
    assert_eq!(guard(&value, || Ok(3)).unwrap(), 3);
}

// Os ganchos nas operações de `Value`: o que o jar embrulha, com os casos do corpus.

fn fp64() -> crate::fp64::Fp64 {
    crate::fp64::Fp64::from_index(0).expect("o polinômio 0 existe")
}

#[test]
fn the_fingerprint_of_a_marked_set_of_subsets_reports_the_chain_of_marked_values() {
    let _recording = Recording::on();
    // `SUBSET(SUBSET(1..36))` (FingerprintExceptionInit): `SUBSET 1..36` não tem tamanho em `int`.
    let inner = mark(Value::subset(Value::interval(1, 36)), 20);
    let outer = mark(Value::subset(inner), 13);
    let error = outer.fingerprint(&fp64(), 0).unwrap_err();
    assert_eq!(error.class, ErrorClass::Fingerprint);
    assert_eq!(error.origins, vec![20, 13]);
    assert!(
        error
            .message
            .starts_with("Overflow when computing the number of elements in:\nSUBSET (1..36)"),
        "{}",
        error.message
    );
}

#[test]
fn the_same_failure_without_marks_is_an_ordinary_exception() {
    let _recording = Recording::on();
    let outer = Value::subset(Value::subset(Value::interval(1, 36)));
    let error = outer.fingerprint(&fp64(), 0).unwrap_err();
    assert_eq!(error.class, ErrorClass::TlcRuntime);
    assert!(error.origins.is_empty());
}

#[test]
fn the_same_failure_outside_the_recording_is_an_ordinary_exception() {
    let outer = Value::subset(Value::subset(Value::interval(1, 36)));
    let error = outer.fingerprint(&fp64(), 0).unwrap_err();
    assert_eq!(error.class, ErrorClass::TlcRuntime);
}

#[test]
fn a_failing_subset_test_of_a_marked_set_is_wrapped_by_it() {
    let _recording = Recording::on();
    // `(SUBSET (1..3)) \subseteq (1..4)` (EmptySubsetEq): o `{}` não é inteiro.
    let subset = mark(Value::subset(Value::interval(1, 3)), 11);
    let error = subset.is_subset_eq(&Value::interval(1, 4)).unwrap_err();
    assert_eq!(error.class, ErrorClass::Fingerprint);
    assert_eq!(error.origins, vec![11]);
    assert!(
        error
            .message
            .starts_with("Attempted to check if the value:"),
        "{}",
        error.message
    );
}

#[test]
fn a_marked_value_that_does_not_fail_changes_nothing() {
    let _recording = Recording::on();
    let subset = mark(Value::subset(Value::interval(1, 3)), 11);
    let plain = Value::subset(Value::interval(1, 3));
    assert_eq!(
        subset.fingerprint(&fp64(), 0).unwrap(),
        plain.fingerprint(&fp64(), 0).unwrap()
    );
    assert_eq!(subset.size().unwrap(), 8);
}
