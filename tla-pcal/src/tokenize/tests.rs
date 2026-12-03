use super::*;

fn dump(source: &str) -> String {
    tokenize_expression(source).expect("tokenizar").dump()
}

#[test]
fn identifiers_numbers_and_operators_are_split_like_the_jar() {
    assert_eq!(dump("u # 0"), "<< \"u\", \"#\", \"0\" >>");
    assert_eq!(dump("1..MaxNum"), "<< \"1\", \"..\", \"MaxNum\" >>");
    assert_eq!(dump("u - v"), "<< \"u\", \"-\", \"v\" >>");
}

#[test]
fn a_string_keeps_the_dump_of_three_parts() {
    assert_eq!(dump("\"text\""), "<< \"\\\"\", \"text\", \"\\\"\" >>");
}

#[test]
fn a_quantifier_and_set_operators_are_one_token_each() {
    assert_eq!(
        dump("\\A i \\in 1..MaxNum : i > 0"),
        "<< \"\\\\A\", \"i\", \"\\\\in\", \"1\", \"..\", \"MaxNum\", \":\", \"i\", \">\", \"0\" >>"
    );
    assert_eq!(
        dump("\\E j \\in Nodes \\ {i} : j # i"),
        "<< \"\\\\E\", \"j\", \"\\\\in\", \"Nodes\", \"\\\\\", \"{\", \"i\", \"}\", \":\", \"j\", \"#\", \"i\" >>"
    );
}

#[test]
fn a_record_and_a_set_of_functions_keep_their_symbols() {
    assert_eq!(
        dump("[token |-> tokarray[i], leftPos |-> ftlft]"),
        "<< \"[\", \"token\", \"|->\", \"tokarray\", \"[\", \"i\", \"]\", \",\", \"leftPos\", \"|->\", \"ftlft\", \"]\" >>"
    );
    assert_eq!(
        dump("[i \\in 1..3 |-> i * 2]"),
        "<< \"[\", \"i\", \"\\\\in\", \"1\", \"..\", \"3\", \"|->\", \"i\", \"*\", \"2\", \"]\" >>"
    );
}

#[test]
fn tuples_and_set_union_are_tokens() {
    assert_eq!(
        dump("<<a, b>>"),
        "<< \"<<\", \"a\", \",\", \"b\", \">>\" >>"
    );
    assert_eq!(
        dump("{1, 2} \\cup {3}"),
        "<< \"{\", \"1\", \",\", \"2\", \"}\", \"\\\\cup\", \"{\", \"3\", \"}\" >>"
    );
}

#[test]
fn comments_are_skipped() {
    assert_eq!(dump("a (* nada *) + 1"), "<< \"a\", \"+\", \"1\" >>");
    assert_eq!(dump("a \\* nada"), "<< \"a\" >>");
}

#[test]
fn a_newline_starts_a_new_line_of_tokens() {
    assert_eq!(dump("a\nb"), "<< \"a\"\n, \"b\" >>");
}
