//! O `goto` do jar: mantém o `pc` e, com o alvo `Done`, o bloco de término (card CD-TLARS-085).
//! O comando que gerou cada `*-jar-output.tla` está em `tests/fixtures/goto-done/README.md`.

use std::path::PathBuf;

fn fixture(dir: &str, name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(dir)
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("lendo {}: {e}", path.display()))
}

fn assert_same_module(spec: &str) {
    let input = fixture("goto-done", &format!("{spec}.tla"));
    let expected = fixture("goto-done", &format!("{spec}.jar-output.tla"));
    let actual = tla_pcal::generate_module(&input).expect("módulo");
    assert_eq!(actual, expected, "{spec}: o módulo gerado difere do jar");
}

/// `ParseAlgorithm.getAlgorithm:450-453`: um `goto Done` no corpo do processo mantém o `pc` e
/// põe `omitStutteringWhenDone = false`, então o `Terminating` e o `Termination` voltam.
#[test]
fn a_goto_done_keeps_the_pc_and_the_termination_block() {
    assert_same_module("GotoDone");
}

/// `ParseAlgorithm.getAlgorithm:454-456`: qualquer `goto` põe `omitPC = false`; só o alvo `Done`
/// mexe no stuttering.
#[test]
fn a_goto_keeps_the_pc_without_the_termination_block() {
    assert_same_module("GotoBack");
}
