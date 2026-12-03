//! O bloco de tradução moderno e o par erro+aviso do validador, medidos no jar pinado.
//! Os arquivos e o comando que os gerou estão em `tests/fixtures/*/README.md`.

use std::path::PathBuf;

fn fixture(dir: &str, name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(dir)
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("lendo {}: {e}", path.display()))
}

/// Sem o bloco antigo o jar escreve o cabeçalho com os dois CRC32 (`trans.java:845-850`) e deixa
/// um espaço depois de `\* END TRANSLATION`.
#[test]
fn a_spec_without_a_block_gets_the_modern_header() {
    let input = fixture("modern-block", "Euclid.tla");
    let expected = fixture("modern-block", "Euclid.jar-output.tla");
    let actual = tla_pcal::generate_module(&input).expect("módulo");
    assert_eq!(actual, expected, "o módulo gerado difere do jar");
}

/// O algoritmo que não parseia: o bloco de erro do `PcalDebug` e, depois dele, o aviso de
/// divergência do `SpecObj`, com o `checksum("")` do AST vazio.
#[test]
fn a_broken_algorithm_prints_the_error_and_then_the_divergence() {
    let input = fixture("parse-error", "Broken.tla");
    let expected = fixture("parse-error", "Broken.jar-output.txt");
    let messages = tla_pcal::validator::messages(&input, "Broken");
    let actual = format!("{}\n", messages.join("\n"));
    assert_eq!(actual, expected, "o par erro+aviso difere do jar");
}
