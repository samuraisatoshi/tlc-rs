use super::*;

/// O dump tem o layout do jar; estes testes conferem a sequência de tokens.
fn flat(text: &str) -> String {
    crate::normalize_ast(text)
}

const SOURCE: &str = concat!(
    "--algorithm T {\n",
    "  variables x = 0 ;\n",
    "  { a : x := x + 1 }\n",
    "}\n"
);

#[test]
fn a_minimal_algorithm_is_parsed() {
    let (ast, fair) = parse_algorithm(SOURCE).expect("parse");
    assert!(!fair);
    assert_eq!(ast.name, "T");
    assert_eq!(ast.decls.len(), 1);
    assert_eq!(ast.decls[0].var, "x");
    assert_eq!(ast.decls[0].eq_or_in, "=");
    assert_eq!(ast.body.len(), 1);
    assert_eq!(ast.body[0].label, "a");
}

#[test]
fn text_without_an_algorithm_is_an_error() {
    assert!(parse_algorithm("---- MODULE T ----\n====").is_err());
}

#[test]
fn a_while_with_a_label_inside_goes_to_lab_do() {
    let source = "--algorithm T { variables x = 0 ; { a : while (x # 0) { b : x := x - 1 } } }";
    let (ast, _) = parse_algorithm(source).expect("parse");
    let dump = flat(&ast.dump());
    assert!(dump.contains(&flat(r#"type|->"while""#)), "{dump}");
    assert!(dump.contains(&flat(r#"labDo|-><<[label|->"b""#)), "{dump}");
}

/// A macro não vira nó: o corpo entra na chamada e o rótulo da chamada vai para o primeiro
/// comando da expansão.
#[test]
fn a_macro_call_is_replaced_by_its_body() {
    let source = concat!(
        "--algorithm T {\n",
        "  variables x, y ;\n",
        "  macro inc(a) { x := x + a }\n",
        "  { L : inc(2) }\n",
        "}\n"
    );
    let (ast, _) = parse_algorithm(source).expect("parse");
    let dump = flat(&ast.dump());
    assert!(!dump.contains("inc"), "{dump}");
    assert!(
        dump.contains(&flat(r#"rhs|-><< "x", "+", "2" >>"#)),
        "{dump}"
    );
    assert!(dump.contains(&flat(r#"label|->"L""#)), "{dump}");
}

/// Com mais de um token de cada lado, o jar põe parênteses no argumento.
#[test]
fn a_multi_token_argument_gets_parentheses() {
    let source = concat!(
        "--algorithm T {\n",
        "  variables x, y ;\n",
        "  macro twice(a) { x := 2 * a }\n",
        "  { twice(y + 1) }\n",
        "}\n"
    );
    let (ast, _) = parse_algorithm(source).expect("parse");
    let dump = flat(&ast.dump());
    assert!(
        dump.contains(&flat(r#"rhs|-><< "2", "*", "(", "y", "+", "1", ")" >>"#)),
        "{dump}"
    );
}

/// Macro que chama macro: o corpo já sai expandido e o argumento de fora entra depois.
#[test]
fn a_macro_may_call_an_earlier_macro() {
    let source = concat!(
        "--algorithm T {\n",
        "  variables x, y ;\n",
        "  macro inner(a) { x := 2 * a }\n",
        "  macro outer(b) { inner(b + 1) }\n",
        "  { outer(y) }\n",
        "}\n"
    );
    let (ast, _) = parse_algorithm(source).expect("parse");
    let dump = flat(&ast.dump());
    assert!(
        dump.contains(&flat(r#"rhs|-><< "2", "*", "(", "y", "+", "1", ")" >>"#)),
        "{dump}"
    );
}

/// Rótulo de registro não é parâmetro: '[msg |-> msg]' troca só o valor.
#[test]
fn a_record_label_is_not_substituted() {
    let source = concat!(
        "--algorithm T {\n",
        "  variables x, v ;\n",
        "  macro put(msg) { x := [msg |-> msg] }\n",
        "  { put(v) }\n",
        "}\n"
    );
    let (ast, _) = parse_algorithm(source).expect("parse");
    let dump = flat(&ast.dump());
    assert!(
        dump.contains(&flat(r#"rhs|-><< "[", "msg", "|->", "v", "]" >>"#)),
        "{dump}"
    );
}

/// Argumento com mais de um token na posição da variável: o resto vira índice.
#[test]
fn a_multi_token_argument_as_the_assigned_variable_becomes_an_index() {
    let source = concat!(
        "--algorithm T {\n",
        "  variables A ;\n",
        "  macro set(a) { a := 1 }\n",
        "  { set(A[i]) }\n",
        "}\n"
    );
    let (ast, _) = parse_algorithm(source).expect("parse");
    let dump = flat(&ast.dump());
    assert!(
        dump.contains(&flat(r#"[var|->"A",sub|-><< "[", "i", "]" >>]"#)),
        "{dump}"
    );
}

#[test]
fn an_undefined_macro_is_an_error() {
    let source = "--algorithm T { variables x ; macro m() { skip } { n() } }";
    let error = parse_algorithm(source).expect_err("macro indefinida");
    assert!(error.contains("'n'"), "{error}");
}

/// `GetProcess`: o ';' depois de `end process` é opcional no jar. Sem `end algorithm`, o erro que
/// sai é o do `GobbleThis("end")` do fim do algoritmo, não um ';' que o jar não pede ali.
#[test]
fn a_missing_end_algorithm_after_a_process_is_the_end_error() {
    let source = "--algorithm T\nprocess P \\in {1}\nbegin\n  a : skip ;\nend process\n*)\n";
    let error = parse_algorithm(source).expect_err("parse");
    assert_eq!(
        error,
        crate::error::parsing_error("Expected \"end\" but found \"*\"", 6, 1)
    );
}

/// `ExpandMacroCall`: a macro chamada com o número errado de argumentos é erro do parser, com a
/// posição do nome da macro e o `at` no fim da linha (medido no jar pinado sobre o mesmo texto).
#[test]
fn a_macro_call_with_the_wrong_arity_is_the_jar_error() {
    let source = concat!(
        "--algorithm M\n",
        "variables x = 0, y = 1 ;\n",
        "macro Send(m)\n",
        "begin\n",
        "  x := m\n",
        "end macro ;\n",
        "begin\n",
        "  a : Send(x, y) ;\n",
        "end algorithm\n"
    );
    let error = parse_algorithm(source).expect_err("parse");
    assert_eq!(
        error,
        crate::error::unrecoverable(
            "Macro Send called with wrong number of arguments at \n    line 8, column 7"
        )
    );
}
