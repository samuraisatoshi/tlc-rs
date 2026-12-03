use super::*;
use crate::token::{Token, BUILTIN, IDENT, STRING};

fn line(texts: &[&str]) -> Vec<Token> {
    texts
        .iter()
        .map(|text| Token::new(*text, 0, BUILTIN))
        .collect()
}

#[test]
fn one_line_of_tokens_is_the_dump_of_the_jar() {
    let expr = Expr::new(vec![line(&["u", "#", "0"])]);
    assert_eq!(expr.dump(), "<< \"u\", \"#\", \"0\" >>");
}

#[test]
fn each_line_of_the_expression_starts_a_new_line_in_the_dump() {
    let expr = Expr::new(vec![line(&["a"]), line(&["b", "c"])]);
    assert_eq!(expr.dump(), "<< \"a\"\n, \"b\", \"c\" >>");
}

#[test]
fn a_backslash_is_doubled_in_the_dump() {
    let expr = Expr::new(vec![line(&["\\in"])]);
    assert_eq!(expr.dump(), "<< \"\\\\in\" >>");
    let conjunction = Expr::new(vec![line(&["/\\"])]);
    assert_eq!(conjunction.dump(), "<< \"/\\\\\" >>");
}

#[test]
fn a_string_token_becomes_three_quoted_parts() {
    let mut tokens = line(&[]);
    tokens.push(Token::new("x", 0, STRING));
    let expr = Expr::new(vec![tokens]);
    assert_eq!(expr.dump(), "<< \"\\\"\", \"x\", \"\\\"\" >>");
}

#[test]
fn an_empty_expression_is_empty_inside_the_brackets() {
    assert_eq!(Expr::new(vec![]).dump(), "<<  >>");
}

#[test]
fn an_identifier_token_in_the_dump_is_just_quoted() {
    let expr = Expr::new(vec![vec![Token::new("u_ini", 0, IDENT)]]);
    assert_eq!(expr.dump(), "<< \"u_ini\" >>");
}
