//! Testes dos conjuntos preguiçosos com valores medidos no jar (as fixtures `lazy_*` da régua de valores têm o resto).

use crate::value::Value;

fn fresh() -> tla_intern::Exclusive {
    let gate = tla_intern::exclusive();
    tla_intern::reset();
    crate::model::init();
    gate
}

fn ints(numbers: &[i32]) -> Vec<Value> {
    numbers.iter().map(|n| Value::Int(*n)).collect()
}

fn listed(value: &Value) -> Vec<String> {
    let mut elements = value.elements().expect("sem erro").expect("enumerável");
    let mut shown = Vec::new();
    while let Some(element) = elements.next_element().expect("sem erro") {
        shown.push(element.text().expect("imprime"));
    }
    shown
}

#[test]
fn the_powerset_comes_out_by_size_and_then_by_position() {
    let _gate = fresh();
    let powerset = Value::subset(Value::set(ints(&[3, 1, 2]), false));
    assert_eq!(
        listed(&powerset),
        [
            "{}",
            "{1}",
            "{2}",
            "{3}",
            "{1, 2}",
            "{1, 3}",
            "{2, 3}",
            "{1, 2, 3}"
        ]
    );
    assert_eq!(powerset.size().unwrap(), 8);
}

#[test]
fn the_last_domain_element_varies_fastest_in_a_set_of_functions() {
    let _gate = fresh();
    // "a" é internado antes de "b", e por isso vem antes na ordem dos elementos
    let (a, b) = (Value::string("a"), Value::string("b"));
    let functions = Value::set_of_fcns(
        Value::set(ints(&[2, 1]), false),
        Value::set(vec![b, a], false),
    );
    assert_eq!(
        listed(&functions),
        [
            r#"<<"a", "a">>"#,
            r#"<<"a", "b">>"#,
            r#"<<"b", "a">>"#,
            r#"<<"b", "b">>"#
        ]
    );
}

#[test]
fn the_last_field_varies_fastest_in_a_set_of_records() {
    let _gate = fresh();
    let records = Value::set_of_rcds(
        vec![tla_intern::intern("z"), tla_intern::intern("k")],
        vec![
            Value::set(ints(&[1, 2]), false),
            Value::set(ints(&[3, 4]), false),
        ],
        true,
    )
    .expect("sem nomes repetidos");
    assert_eq!(
        listed(&records),
        [
            "[z |-> 1, k |-> 3]",
            "[z |-> 1, k |-> 4]",
            "[z |-> 2, k |-> 3]",
            "[z |-> 2, k |-> 4]"
        ]
    );
}

#[test]
fn a_set_of_records_with_a_repeated_field_name_is_an_error() {
    let _gate = fresh();
    let x = tla_intern::intern("x");
    let error = Value::set_of_rcds(
        vec![x, x],
        vec![Value::set(vec![], true), Value::set(vec![], true)],
        false,
    )
    .expect_err("nome repetido");
    assert_eq!(
        error.message,
        "Field name x occurs multiple times in set of records."
    );
}

#[test]
fn the_union_of_enumerated_sets_is_computed_at_once() {
    let _gate = fresh();
    let inner = vec![
        Value::set(ints(&[2, 1]), false),
        Value::set(ints(&[3, 2]), false),
    ];
    let union = Value::union_of(Value::set(inner, false)).expect("sem erro");
    assert!(matches!(union, Value::Set(_)));
    assert_eq!(union.text().unwrap(), "{1, 2, 3}");
}

#[test]
fn enumerating_a_cup_of_something_that_is_not_a_set_is_an_error() {
    let _gate = fresh();
    let cup = Value::cup(Value::tuple(ints(&[1])), Value::set(ints(&[1]), false));
    let error = cup.elements().expect_err("não se enumera");
    assert_eq!(
        error.message,
        "Attempted to enumerate S \\cup T when S:\n<<1>>\nand T:\n{1}\nare not both enumerable"
    );
}

#[test]
fn the_size_of_the_powerset_overflows_at_31_elements() {
    let _gate = fresh();
    let powerset = Value::subset(Value::interval(1, 31));
    let error = powerset.size().expect_err("estoura");
    assert_eq!(error.code, 2178);
    assert_eq!(
        error.message,
        "Overflow when computing the number of elements in:\nSUBSET 1..31"
    );
    assert!(Value::subset(Value::interval(1, 30)).size().is_ok());
}
