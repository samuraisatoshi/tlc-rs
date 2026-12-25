//! O formato de uma mensagem: o prefixo da classe, o texto do catálogo com os parâmetros no lugar de `%1%`, `%2%`... e o aviso de como desligar os avisos na primeira vez.
//!
//! Derivado de `tlc2/output/MP.java (`getMessage` e `replaceString`)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::catalog;
use crate::sink;

/// A classe de uma mensagem (`MP.NONE`, `ERROR`, `TLCBUG`, `WARNING`, `STATE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageClass {
    None,
    Error,
    TlcBug,
    Warning,
    State,
}

impl MessageClass {
    fn prefix(self) -> &'static str {
        match self {
            MessageClass::None => "",
            MessageClass::Error => "Error: ",
            MessageClass::TlcBug => "TLC Bug: ",
            MessageClass::Warning => "Warning: ",
            MessageClass::State => "State ",
        }
    }
}

/// `MP.getMessage(messageClass, messageCode, parameters)` fora do modo `-tool`: o prefixo da
/// classe, o texto do código com os parâmetros e, num aviso, o lembrete de como desligá-los
/// enquanto nenhum aviso foi impresso.
pub fn get_message(class: MessageClass, code: i32, parameters: &[String]) -> String {
    let mut text = String::from(class.prefix());
    text.push_str(&get_message_bare(class, code, parameters));
    text
}

/// `MP.getMessage0`: o texto do código com os parâmetros, **sem** o prefixo da classe (é o que o
/// modo `-tool` põe entre as linhas do protocolo).
pub fn get_message_bare(class: MessageClass, code: i32, parameters: &[String]) -> String {
    let mut text = get_message_plain(code, parameters);
    if class == MessageClass::Warning && sink::warning_history_is_empty() {
        text.push_str("\n(Use the -nowarning option to disable this warning.)");
    }
    text
}

/// O texto do catálogo com os parâmetros, sem prefixo e sem o lembrete do `-nowarning`: é a
/// chave com que o `MP.printWarning` não repete um aviso.
pub fn get_message_plain(code: i32, parameters: &[String]) -> String {
    replace_parameters(catalog::template(code, parameters), parameters)
}

/// `MP.replaceString`: troca, um a um e na ordem, a primeira ocorrência de `%i%` pelo parâmetro `i`;
/// para num parâmetro que falta ou num marcador que não aparece.
pub fn replace_parameters(mut text: String, parameters: &[String]) -> String {
    for (index, parameter) in parameters.iter().enumerate() {
        let placeholder = format!("%{}%", index + 1);
        match text.find(&placeholder) {
            Some(at) => text.replace_range(at..at + placeholder.len(), parameter),
            None => break,
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ec;

    #[test]
    fn parameters_replace_their_placeholders_in_order_and_stop_at_the_first_miss() {
        let params = vec!["a".to_string(), "b".to_string()];
        assert_eq!(
            replace_parameters("x %1% y %2%".to_string(), &params),
            "x a y b"
        );
        assert_eq!(replace_parameters("x %2%".to_string(), &params), "x %2%");
        let tricky = vec!["%2%".to_string(), "z".to_string()];
        assert_eq!(replace_parameters("%1% %2%".to_string(), &tricky), "z %2%");
    }

    #[test]
    fn the_general_code_concatenates_one_placeholder_per_parameter() {
        let params = vec!["one".to_string(), "two".to_string()];
        assert_eq!(
            get_message(MessageClass::None, ec::GENERAL, &params),
            "onetwo"
        );
    }

    #[test]
    fn an_error_gets_its_prefix() {
        let params = vec!["x".to_string()];
        assert_eq!(
            get_message(MessageClass::Error, ec::TLC_MODULE_OVERFLOW, &params),
            "Error: Overflow when computing x"
        );
    }

    #[test]
    fn temporal_property_violated_formats_zero_one_two_and_three_names() {
        assert_eq!(
            get_message(MessageClass::Error, ec::TLC_TEMPORAL_PROPERTY_VIOLATED, &[]),
            "Error: Temporal properties were violated.\n"
        );
        assert_eq!(
            get_message(
                MessageClass::Error,
                ec::TLC_TEMPORAL_PROPERTY_VIOLATED,
                &["P1".to_string()],
            ),
            "Error: Temporal property P1 was violated.\n"
        );
        assert_eq!(
            get_message(
                MessageClass::Error,
                ec::TLC_TEMPORAL_PROPERTY_VIOLATED,
                &["P1".to_string(), "P2".to_string()],
            ),
            "Error: Temporal properties P1 and P2 were violated.\n"
        );
        assert_eq!(
            get_message(
                MessageClass::Error,
                ec::TLC_TEMPORAL_PROPERTY_VIOLATED,
                &["P1".to_string(), "P2".to_string(), "P3".to_string()],
            ),
            "Error: Temporal properties P1, P2, and P3 were violated.\n"
        );
    }
}
