//! As portas do `omitPC` que o `checkBody` do jar não cobre (card CD-TLARS-083).
//! O comando que gerou cada `*-output.tla` está em `tests/fixtures/pc-rule/README.md`.

use std::path::PathBuf;

fn fixture(dir: &str, name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(dir)
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("lendo {}: {e}", path.display()))
}

fn assert_same_module(spec: &str) {
    let input = fixture("pc-rule", &format!("{spec}.tla"));
    let expected = fixture("pc-rule", &format!("{spec}.jar-output.tla"));
    let actual = tla_pcal::generate_module(&input).expect("módulo");
    assert_eq!(actual, expected, "{spec}: o módulo gerado difere do jar");
}

/// `ParseAlgorithm.getAlgorithm:351-356`: o jar põe `omitPC = false` quando o algoritmo declara
/// um procedimento, mesmo que nenhum processo o chame.
#[test]
fn a_declared_procedure_keeps_the_pc() {
    assert_same_module("PcProc");
}

/// `ParseAlgorithm.GetLabel:1018-1028`: o modificador `+` no rótulo põe `omitPC = false`.
#[test]
fn a_plus_modifier_on_a_label_keeps_the_pc() {
    assert_same_module("PcPlus");
}

/// Procedimento chamado no último comando do corpo: o jar supõe que o procedimento é chamado e
/// mantém o `pc` da mesma forma.
#[test]
fn a_call_at_the_end_of_the_body_keeps_the_pc() {
    assert_same_module("PcCall");
}
