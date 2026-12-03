//! Golden sintético do processo com parâmetro, medido no `pcal.trans` do jar pinado.
//! Os arquivos e o comando que os gerou estão em `tests/fixtures/process-param/README.md`.

use std::path::PathBuf;

fn fixture(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/process-param")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("lendo {}: {e}", path.display()))
}

/// O que o jar escreveu depois de `ast == ` no `AST.tla` do `-writeAST`.
fn golden_ast(text: &str) -> &str {
    let header = "ast == ";
    let start = text.find(header).expect("cabeçalho do -writeAST") + header.len();
    let rest = &text[start..];
    let end = rest.find("==========================").expect("fim do AST");
    &rest[..end]
}

/// O bloco de erro do jar, sem a linha de versão e sem o código de saída que o fixture anota.
fn jar_error(text: &str) -> &str {
    let start = text.find("Unrecoverable error:").expect("bloco de erro");
    let rest = &text[start..];
    let end = rest.find("exit=").expect("fim do bloco");
    rest[..end].trim_end()
}

fn assert_same_ast(spec: &str) {
    let golden = fixture(&spec.replace(".tla", ".ast.tla"));
    let (ast, fair) = tla_pcal::parse::parse_algorithm(&fixture(spec)).expect("parse");
    assert!(!fair, "{spec}");
    assert_eq!(
        tla_pcal::normalize_ast(&ast.dump()),
        tla_pcal::normalize_ast(golden_ast(&golden)),
        "{spec} difere do AST do jar"
    );
}

#[test]
fn process_with_a_parameter_in_c_syntax_matches_the_jar() {
    assert_same_ast("ProcessInC.tla");
}

#[test]
fn process_with_a_value_in_c_syntax_matches_the_jar() {
    assert_same_ast("ProcessEqC.tla");
}

#[test]
fn process_with_a_parameter_in_p_syntax_matches_the_jar() {
    assert_same_ast("ProcessInP.tla");
}

#[test]
fn process_with_a_value_in_p_syntax_matches_the_jar() {
    assert_same_ast("ProcessEqP.tla");
}

/// Em p-syntax o parêntese não existe: o jar o toma pelo nome e cobra '=' ou '\in' no token
/// seguinte, com a posição desse token (`ParseAlgorithm.java:730-732`, `GobbleEqualOrIf`).
#[test]
fn parentheses_around_the_parameter_in_p_syntax_are_rejected_like_the_jar() {
    for spec in ["ProcessIn.tla", "ProcessEq.tla"] {
        let jar = fixture(&spec.replace(".tla", ".jar-output.txt"));
        let error = tla_pcal::parse::parse_algorithm(&fixture(spec)).expect_err("o jar rejeita");
        assert_eq!(error, format!("\n{}\n\n", jar_error(&jar)), "{spec}");
    }
}

/// Em c-syntax o parêntese é obrigatório: o port aceitava a forma sem ele, o jar não.
#[test]
fn a_missing_parenthesis_in_c_syntax_is_rejected_like_the_jar() {
    let jar = fixture("ProcessNoParenC.jar-output.txt");
    let error = tla_pcal::parse::parse_algorithm(&fixture("ProcessNoParenC.tla"))
        .expect_err("o jar rejeita");
    assert_eq!(error, format!("\n{}\n\n", jar_error(&jar)));
}
