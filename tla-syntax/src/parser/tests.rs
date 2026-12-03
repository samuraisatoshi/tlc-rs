//! Testes do parser sobre casos que o jar pinado já decidiu: as mensagens e as árvores abaixo são
//! as que o `TreeDump` mediu. A cobertura grande (o corpus, as fixtures e as especificações
//! quebradas) é a do comando `parser-check` do xtask.

use super::generated::kinds::{N_Module, NULL_ID};
use super::operators::Operators;
use super::state::Parser;
use super::{kind_name, parse, ParseOutcome};

fn module(body: &str) -> String {
    format!("---- MODULE M ----\n{body}\n====\n")
}

fn error_of(text: &str) -> String {
    let outcome = parse(text);
    assert!(outcome.tree.is_none(), "{outcome:?}");
    outcome.errors.into_iter().next().expect("um erro")
}

fn tree_of(text: &str) -> ParseOutcome {
    let outcome = parse(text);
    assert!(
        outcome.errors.is_empty() && outcome.exception.is_none(),
        "{outcome:?}"
    );
    outcome
}

#[test]
fn a_module_becomes_an_n_module_node_with_four_children() {
    let outcome = tree_of(&module("VARIABLE x"));
    let tree = outcome.tree.expect("árvore");
    let root = &tree.nodes[tree.root];
    assert_eq!(root.kind, N_Module);
    assert_eq!(kind_name(root.kind), "N_Module");
    assert_eq!(root.image, "N_Module");
    assert_eq!(root.location, [1, 1, 3, 4]);
    assert_eq!((root.zero_len, root.one_len), (Some(4), None));
    assert!(root.kind >= NULL_ID);
}

#[test]
fn extends_lists_the_modules_it_depends_on_in_order() {
    let outcome = tree_of("---- MODULE M ----\nEXTENDS Naturals, Sequences, FiniteSets\n====\n");
    assert_eq!(
        outcome.dependencies,
        ["Naturals", "Sequences", "FiniteSets"]
    );
}

#[test]
fn comments_before_a_token_are_its_pre_comments() {
    let outcome = tree_of(&module("\\* um\n\\* dois\n(* três *) VARIABLE x"));
    let tree = outcome.tree.expect("árvore");
    let keyword = tree
        .nodes
        .iter()
        .find(|n| n.image == "VARIABLE")
        .expect("VARIABLE");
    assert_eq!(keyword.comments, ["\\* um\n", "\\* dois\n", "(* três *)"]);
}

#[test]
fn an_unclosed_bracket_reports_the_token_and_the_residual_stack() {
    let message = error_of(&module("x == (a + b"));
    assert_eq!(
        message,
        "***Parse Error***\nEncountered \"====\" at line 3, column 1 and token \"b\" \n\n\
         Residual stack trace follows:\nExtendableExpr starting at line 2, column 6.\n\
         Expression starting at line 2, column 6.\nDefinition starting at line 2, column 1.\n\
         Module body starting at line 2, column 1.\nModule definition starting at line 1, column 1.\n"
    );
}

#[test]
fn two_expressions_in_a_row_name_both_locations() {
    let message = error_of(&module("x == a b"));
    assert!(message.starts_with("***Parse Error***\nWas expecting \"==== or more Module body\"\n"));
    assert!(
        message.contains("Encountered \"b\" at line 2, column 8 and token \"a\" \n"),
        "{message}"
    );
}

#[test]
fn a_label_that_labels_nothing_is_reported_with_its_location() {
    let message = error_of(&module("x == 1 :: a"));
    assert!(
        message.starts_with("***Parse Error***\n`::' at line 2, col 8 to line 2, col 9 of module M does not follow a label."),
        "{message}"
    );
}

#[test]
fn a_lexical_error_is_reported_with_the_lexer_message() {
    assert_eq!(
        error_of(&module("x == ;")),
        "Lexical error at line 2, column 6.  Encountered: \";\" (59), after : \"\""
    );
}

#[test]
fn a_comment_left_open_across_lines_has_its_own_message() {
    let message = error_of("---- MODULE M ----\nx == 1\n(* aberto\n  ainda aberto");
    assert_eq!(
        message,
        "Lexical {error: EOF reached, possibly open comment starting around line 3"
    );
}

#[test]
fn a_huge_step_number_is_a_number_format_exception() {
    let outcome = parse(&module("THEOREM T == TRUE\n<99999999999>1. TRUE OBVIOUS"));
    let exception = outcome.exception.expect("exceção");
    assert_eq!(exception.class, "java.lang.NumberFormatException");
    assert_eq!(exception.message, "For input string: \"99999999999\"");
}

#[test]
fn a_text_without_a_module_header_is_a_null_pointer_exception() {
    let exception = parse("").exception.expect("exceção");
    assert_eq!(exception.class, "java.lang.NullPointerException");
}

#[test]
fn proofs_nested_one_hundred_deep_are_refused() {
    let steps: String = (0..105)
        .map(|i| format!("{}<{}>1. TRUE\n", "  ".repeat(i), i + 1))
        .collect();
    let message = error_of(&module(&format!("THEOREM T == TRUE\n{steps}OBVIOUS")));
    assert!(
        message.starts_with("***Parse Error***\nProofs nested more than 100deep."),
        "{message}"
    );
}

#[test]
fn synonyms_share_the_operator_object_of_the_original() {
    let operators = Operators::standard();
    let land = operators.get("\\land").expect("\\land");
    let and = operators.get("/\\").expect("/\\");
    assert!(std::sync::Arc::ptr_eq(&land, &and));
    let plus = operators.get("+").expect("+");
    assert!(!std::sync::Arc::ptr_eq(&land, &plus));
    assert!(plus.is_infix() && plus.assoc_left());
    let call = operators.get("[").expect("[");
    assert!(call.is_postfix());
}

#[test]
fn the_mixfix_of_an_infix_minus_is_the_prefix_minus() {
    let operators = Operators::standard();
    let minus = operators.get("-").expect("-");
    let mixed = operators.mixfix(&minus).expect("-.");
    assert!(mixed.is_prefix());
    assert_eq!(mixed.identifier(), "-.");
    let lnot = operators.get("\\lnot").expect("\\lnot");
    assert!(std::sync::Arc::ptr_eq(
        &operators.mixfix(&lnot).expect("prefixo"),
        &lnot
    ));
}

#[test]
fn escapes_in_strings_are_removed_but_the_quotes_stay() {
    let parser = Parser::new("");
    assert_eq!(
        parser.reduce_string("\"a\\nb\\\\c\\\"d\"".to_string()),
        "\"a\nb\\c\"d\""
    );
}
