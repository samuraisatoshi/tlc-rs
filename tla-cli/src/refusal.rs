//! O que o binário recusa, e como: uma mensagem no erro padrão e um código de saída que a tabela do TLC não usa. O ASB só decide "válido" pela frase de sucesso, então nunca se escreve essa frase para um modelo que o binário não verificou por inteiro, e nada que o jar aceita é ignorado em silêncio.

/// O código de saída de uma recusa: o pedido é do jar (uma opção, uma propriedade temporal) e o
/// binário não o executa. Nenhum código da tabela do TLC (0, 1, 10 a 14, 75 a 77, 150, 151 e 255)
/// tem esse significado, e o card de integração (008) distingue "não suportado" de um veredito.
pub const EXIT_REFUSED: i32 = 2;

/// O código de saída de um defeito do binário (um pânico que não é exceção do jar): nunca se
/// confunde com um veredito nem com uma recusa.
pub const EXIT_DEFECT: i32 = 3;

/// O código de saída de uma execução parada por um limite (`--tlcrs-max-*`, card 019): a
/// verificação não terminou, e não é uma recusa nem um defeito. Também fora da tabela do TLC, e
/// diferente de 2 (recusa) e 3 (defeito): quem integra distingue "o limite cortou" de "o modelo
/// falhou".
pub const EXIT_LIMIT: i32 = 4;

/// As linhas de erro de uma recusa de opções.
pub fn unsupported_options(options: &[String]) -> Vec<String> {
    vec![
        format!(
            "Error: tlc-rs does not support {} (TLC 1.8.0 accepts it).",
            options.join(", ")
        ),
        "tlc-rs refuses instead of ignoring: no model checking was done.".to_string(),
    ]
}

/// As linhas de erro de um ponto de checagem que não é deste programa.
pub fn foreign_checkpoint(reason: &str) -> Vec<String> {
    vec![
        format!("Error: tlc-rs does not read this checkpoint: {reason}."),
        "tlc-rs refuses instead of ignoring: no model checking was done.".to_string(),
    ]
}

/// As linhas de erro de uma ajuda que não bate com o selo: o texto não é impresso.
pub fn help_tampered(reason: &str) -> Vec<String> {
    vec![
        format!("Error: tlc-rs did not print its help: {reason}."),
        "The program was changed after it was built. Do not trust what it prints; get it again from a source you trust and compare the SHA-256 of the executable with the one published for the release.".to_string(),
    ]
}

/// As linhas de erro de um defeito do binário.
pub fn defect(message: &str) -> Vec<String> {
    vec![format!("Error: tlc-rs internal error: {message}")]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_refusal_code_is_outside_the_table_of_the_jar() {
        for used in [0, 1, 10, 11, 12, 13, 14, 75, 76, 77, 150, 151, 255] {
            assert_ne!(EXIT_REFUSED, used);
            assert_ne!(EXIT_DEFECT, used);
        }
        assert_ne!(EXIT_REFUSED, EXIT_DEFECT);
        for used in [EXIT_REFUSED, EXIT_DEFECT] {
            assert_ne!(EXIT_LIMIT, used);
        }
    }

    #[test]
    fn the_messages_name_what_was_refused_and_never_contain_the_success_phrase() {
        let options = unsupported_options(&["-workers 2".to_string(), "-lncheck".to_string()]);
        assert!(options[0].contains("-workers 2, -lncheck"));
        for text in options.iter().chain(&defect("x")) {
            assert!(!text.contains("Model checking completed"), "{text}");
        }
    }
}
