use super::*;

#[test]
fn an_identifier_keeps_its_text_and_column() {
    let token = Token::new("u_ini", 4, IDENT);
    assert_eq!(token.text, "u_ini");
    assert_eq!(token.column, 4);
    assert_eq!(token.width(), 5);
}

#[test]
fn a_string_counts_two_extra_columns_for_the_quotes() {
    let token = Token::new("abc", 0, STRING);
    assert_eq!(token.width(), 5);
}
