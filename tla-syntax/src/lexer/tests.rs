//! Testes do léxico. Cada expectativa vem da leitura de `tla+.jj` e do `getNextToken` gerado;
//! o que o jar de fato emite fica por conta do dump de tokens (card CD-TLARS-002).

use super::*;

const HEAD: &str = "---- MODULE M ----\n";

/// `nome:texto` de cada token do módulo, sem o cabeçalho `---- MODULE M ----` e sem o `====`.
fn body(text: &str) -> Vec<String> {
    let result = tokenize_module(&format!("{HEAD}{text}\n===="));
    assert_eq!(result.end, ModuleEnd::EndModule, "{result:?}");
    let tokens = &result.tokens;
    tokens[3..tokens.len() - 1]
        .iter()
        .map(|token| format!("{}:{}", token.kind.name(), token.image))
        .collect()
}

fn error_of(text: &str) -> LexError {
    match tokenize_module(text).end {
        ModuleEnd::LexicalError(error) => error,
        other => panic!("esperava erro léxico, veio {other:?}"),
    }
}

#[test]
fn text_before_the_module_marker_is_skipped() {
    let result = tokenize_module("lixo ---- sem ---- MODULE Foo ----\nx\n====\nresto ? ignorado");
    let names: Vec<_> = result
        .tokens
        .iter()
        .map(|token| format!("{}:{}", token.kind.name(), token.image))
        .collect();
    assert_eq!(
        names,
        [
            "_BM1:---- MODULE",
            "IDENTIFIER:Foo",
            "SEPARATOR:----",
            "IDENTIFIER:x",
            "END_MODULE:===="
        ]
    );
    assert_eq!(
        result.end,
        ModuleEnd::EndModule,
        "o que vem depois de `====` não é lido"
    );
}

#[test]
fn a_nested_module_closes_before_the_outer_one() {
    let result = tokenize_module("---- MODULE A ----\n---- MODULE B ----\n====\nx\n====\n? fora");
    let kinds: Vec<_> = result.tokens.iter().map(|t| t.kind.name()).collect();
    assert_eq!(
        kinds,
        [
            "_BM1",
            "IDENTIFIER",
            "SEPARATOR",
            "_BM0",
            "IDENTIFIER",
            "SEPARATOR",
            "END_MODULE",
            "IDENTIFIER",
            "END_MODULE"
        ]
    );
    assert_eq!(result.end, ModuleEnd::EndModule);
}

#[test]
fn reserved_words_beat_identifiers_only_when_the_whole_word_matches() {
    assert_eq!(
        body("ACTION ACTIONS ACTIONx EXTENDS"),
        [
            "ACTION:ACTION",
            "ACTION:ACTIONS",
            "IDENTIFIER:ACTIONx",
            "EXTENDS:EXTENDS"
        ]
    );
    assert_eq!(body("IN INx"), ["LETIN:IN", "IDENTIFIER:INx"]);
}

#[test]
fn fairness_prefixes_are_their_own_tokens() {
    assert_eq!(
        body("WF_x SF_vars WF Wx"),
        [
            "WF:WF_",
            "IDENTIFIER:x",
            "SF:SF_",
            "IDENTIFIER:vars",
            "IDENTIFIER:WF",
            "IDENTIFIER:Wx"
        ]
    );
}

#[test]
fn operators_use_the_longest_match_and_the_earliest_rule_on_ties() {
    assert_eq!(
        body("<<a>> <=> <= < |-> \\in \\intersect \\inx [] [x]_v >>_"),
        [
            "LAB:<<",
            "IDENTIFIER:a",
            "RAB:>>",
            "op_82:<=>",
            "op_84:<=",
            "op_85:<",
            "MAPTO:|->",
            "IN:\\in",
            "op_21:\\intersect",
            "IN:\\in",
            "IDENTIFIER:x",
            "CASESEP:[]",
            "LSB:[",
            "IDENTIFIER:x",
            "ARSB:]_",
            "IDENTIFIER:v",
            "ARAB:>>_"
        ]
    );
    assert_eq!(
        body("/\\ \\/ = == #"),
        ["AND:/\\", "OR:\\/", "EQUALS:=", "DEF:==", "op_67:#"]
    );
}

#[test]
fn dashes_make_a_separator_only_from_four_on() {
    assert_eq!(
        body("-- --- ---- -----"),
        [
            "op_73:--",
            "op_73:--",
            "op_77:-",
            "SEPARATOR:----",
            "SEPARATOR:-----"
        ]
    );
}

#[test]
fn numbers_strings_and_identifiers() {
    assert_eq!(
        body("12 12a 0 \\b101 \\o17 \\hFF \"s\\n\" _x"),
        [
            "NUMBER_LITERAL:12",
            "IDENTIFIER:12a",
            "NUMBER_LITERAL:0",
            "NUMBER_LITERAL:\\b101",
            "NUMBER_LITERAL:\\o17",
            "NUMBER_LITERAL:\\hFF",
            "STRING_LITERAL:\"s\\n\"",
            "IDENTIFIER:_x"
        ]
    );
    assert_eq!(
        body("3.14"),
        ["NUMBER_LITERAL:3", "DOT:.", "NUMBER_LITERAL:14"]
    );
}

#[test]
fn proof_steps_are_single_tokens() {
    assert_eq!(
        body("<1>a. <2>3 <+>b <*> x < 3"),
        [
            "ProofStepDotLexeme:<1>a.",
            "ProofStepLexeme:<2>3",
            "ProofImplicitStepLexeme:<+>b",
            "BareLevelLexeme:<*>",
            "IDENTIFIER:x",
            "op_85:<",
            "NUMBER_LITERAL:3"
        ]
    );
}

#[test]
fn comments_are_dropped_and_block_comments_nest() {
    assert_eq!(
        body("a (* um (* dois *) ainda *) b \\* linha\nc (**) d"),
        [
            "IDENTIFIER:a",
            "IDENTIFIER:b",
            "IDENTIFIER:c",
            "IDENTIFIER:d"
        ]
    );
    assert_eq!(body("(*. ponto *) x"), ["IDENTIFIER:x"]);
}

#[test]
fn a_block_comment_nested_one_level_deeper_closes_in_order() {
    assert_eq!(body("(* a (* b (* c *) *) *) x"), ["IDENTIFIER:x"]);
}

#[test]
fn tokens_carry_line_and_column_with_tabs_counted_to_multiples_of_eight() {
    let result = tokenize_module("---- MODULE M ----\nx  y\n\tz\n====");
    let at = |index: usize| {
        let t = &result.tokens[index];
        (t.begin_line, t.begin_column, t.end_line, t.end_column)
    };
    assert_eq!(at(0), (1, 1, 1, 11), "---- MODULE");
    assert_eq!(at(1), (1, 13, 1, 13), "M");
    assert_eq!(at(2), (1, 15, 1, 18), "----");
    assert_eq!(at(3), (2, 1, 2, 1), "x");
    assert_eq!(at(4), (2, 4, 2, 4), "y");
    assert_eq!(at(5), (3, 9, 3, 9), "z depois de uma tabulação");
    assert_eq!(at(6), (4, 1, 4, 4), "====");
}

#[test]
fn the_pragma_mode_keeps_numbers_and_long_identifiers_and_skips_single_letters() {
    let result = tokenize_module("--->12 ab c ---- MODULE M ----\n====");
    let names: Vec<_> = result
        .tokens
        .iter()
        .map(|t| format!("{}:{}", t.kind.name(), t.image))
        .collect();
    assert_eq!(
        &names[..4],
        [
            "BEGIN_PRAGMA:--->",
            "NUMBER:12",
            "IDENTIFIER:ab",
            "_BM2:---- MODULE"
        ],
        "`c` tem um só caractere: a regra SKIP vem antes de IDENTIFIER e vence o empate"
    );
}

#[test]
fn the_end_of_the_text_inside_the_module_ends_with_eof() {
    let result = tokenize_module("---- MODULE M ----\nx");
    assert_eq!(result.end, ModuleEnd::EndOfFile);
    assert_eq!(result.tokens.last().map(|t| t.kind), Some(TokenKind::Eof));
}

#[test]
fn a_stray_character_is_a_lexical_error_with_the_jar_message() {
    let error = error_of(&format!("{HEAD}; x"));
    assert_eq!(
        error.message,
        "Lexical error at line 2, column 1.  Encountered: \";\" (59), after : \"\""
    );
    assert_eq!((error.line, error.column), (2, 1));
}

#[test]
fn a_question_mark_makes_the_lexer_look_at_the_next_character_too() {
    // Há o literal `??`: o gerado lê o segundo caractere antes de desistir, e é ele que o erro
    // acusa, com o `?` já no "depois de".
    let error = error_of(&format!("{HEAD}? x"));
    assert_eq!(
        error.message,
        "Lexical error at line 2, column 2.  Encountered: \" \" (32), after : \"?\""
    );
}

#[test]
fn the_last_character_of_the_text_being_the_stray_one_reads_as_eof() {
    // Quirk do gerado: se não há caractere depois do ofensor, a mensagem diz `<EOF>`.
    let error = error_of(&format!("{HEAD};"));
    assert_eq!(
        error.message,
        "Lexical error at line 2, column 2.  Encountered: <EOF> after : \"\""
    );
}

#[test]
fn form_feed_is_not_whitespace_in_the_module() {
    let error = error_of(&format!("{HEAD}x\u{c} y"));
    assert_eq!(
        error.message,
        "Lexical error at line 2, column 2.  Encountered: \"\\f\" (12), after : \"\""
    );
}

#[test]
fn an_unterminated_string_reports_what_was_read() {
    let error = error_of(&format!("{HEAD}\"abc"));
    assert_eq!(
        error.message,
        "Lexical error at line 2, column 5.  Encountered: <EOF> after : \"\\\"abc\""
    );
}

#[test]
fn a_line_break_inside_a_string_is_the_offending_character() {
    let error = error_of(&format!("{HEAD}\"ab\ncd\""));
    assert_eq!(
        error.message,
        "Lexical error at line 2, column 4.  Encountered: \"\\n\" (10), after : \"\\\"ab\""
    );
}

#[test]
fn comments_left_open_at_the_end_of_the_text_are_errors() {
    let block = error_of(&format!("{HEAD}(* x"));
    assert_eq!(
        block.message,
        "Lexical error at line 2, column 5.  Encountered: <EOF> after : \"\""
    );
    let line = error_of(&format!("{HEAD}\\* hi"));
    assert_eq!(
        line.message,
        "Lexical error at line 2, column 6.  Encountered: <EOF> after : \"\""
    );
    let after_newline = error_of(&format!("{HEAD}(* x\n"));
    assert_eq!(
        after_newline.message,
        "Lexical error at line 3, column 0.  Encountered: <EOF> after : \"\""
    );
}

#[test]
fn a_nested_comment_left_open_ends_quietly_with_eof() {
    // Quirk do gerado: o fim do texto depois de um SPECIAL_TOKEN não é erro, ao contrário do
    // fim do texto depois de um MORE.
    let result = tokenize_module(&format!("{HEAD}(* a (*"));
    assert_eq!(result.end, ModuleEnd::EndOfFile, "{result:?}");
}

#[test]
fn the_nesting_counter_survives_between_comments() {
    // `bracketCount` é estático no gerado e não volta a zero por conta própria: aqui ele fecha
    // certo porque cada abertura aninhada tem o seu fechamento.
    assert_eq!(body("(* (* *) *) (* (* *) *) x"), ["IDENTIFIER:x"]);
}

#[test]
fn an_empty_text_gives_only_the_eof_token_at_zero_zero() {
    let result = tokenize_module("");
    assert_eq!(result.end, ModuleEnd::EndOfFile);
    assert_eq!(result.tokens.len(), 1);
    let eof = &result.tokens[0];
    assert_eq!(eof.kind, TokenKind::Eof);
    assert_eq!(
        (
            eof.begin_line,
            eof.begin_column,
            eof.end_line,
            eof.end_column
        ),
        (0, 0, 0, 0)
    );
}
