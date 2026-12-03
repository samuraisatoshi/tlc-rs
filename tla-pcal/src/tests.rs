use super::*;

#[test]
fn whitespace_outside_strings_does_not_count() {
    assert_eq!(
        normalize_ast("[type  |-> \"uniprocess\",\n name |-> \"E\"]"),
        "[type|->\"uniprocess\",name|->\"E\"]"
    );
}

#[test]
fn whitespace_inside_a_string_is_kept() {
    assert_ne!(normalize_ast("\"a b\""), normalize_ast("\"ab\""));
}

#[test]
fn an_escaped_quote_does_not_end_the_string() {
    assert_eq!(normalize_ast("\"a\\\"b\" x"), "\"a\\\"b\"x");
}
