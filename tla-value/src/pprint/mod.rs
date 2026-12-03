//! O formatador de colunas que o TLC aplica ao texto de um valor (`Values.ppr`, 80 colunas): quebra conjuntos, sequências, funções e registros longos em linhas.
//!
//! Derivado de `tlc2/pprint/PrettyPrint.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

mod format;
mod java_char;
mod parse;

use parse::Tree;

/// O padrão de colunas de `Values.ppr`.
pub const PPR_WIDTH: i32 = 80;

/// Um erro de leitura ou de formatação. O `mypp` o engole e devolve o texto de entrada, então a
/// mensagem do original não é observável e não é guardada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Fail;

/// `PrettyPrint.mypp(value, width)`: o valor formatado, ou o próprio texto se ele não é um valor
/// que o formatador entende (qualquer erro de leitura ou de formatação devolve o texto de entrada).
pub fn mypp(value: &str, width: i32) -> String {
    let text: Vec<u16> = value.encode_utf16().collect();
    let length = text.len() as i32;
    let Ok(tree) = Tree::parse(text) else {
        return value.to_string();
    };
    // `tree.last() < value.length() - 1`: sobrou texto depois do valor.
    if tree.last(tree.root()) < length - 1 {
        return value.to_string();
    }
    match format::format(&tree, tree.root(), width, 0, "") {
        Ok(formatted) => formatted,
        Err(Fail) => value.to_string(),
    }
}

/// `Values.ppr(String)`: `mypp` com 80 colunas.
pub fn ppr(value: &str) -> String {
    mypp(value, PPR_WIDTH)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_value_is_kept_as_is() {
        assert_eq!(ppr("{1, 2, 3}"), "{1, 2, 3}");
        assert_eq!(ppr("<<1, \"a\">>"), "<<1, \"a\">>");
    }

    #[test]
    fn text_that_is_not_a_value_comes_back_unchanged() {
        assert_eq!(ppr("not a value @"), "not a value @");
        assert_eq!(ppr(""), "");
        assert_eq!(ppr("{1, 2} extra"), "{1, 2} extra");
    }

    #[test]
    fn a_long_set_breaks_one_element_per_line_with_the_set_padding() {
        let elements: Vec<String> = (1000..1030).map(|n| n.to_string()).collect();
        let text = format!("{{{}}}", elements.join(", "));
        let formatted = ppr(&text);
        let lines: Vec<&str> = formatted.split('\n').collect();
        assert!(lines.len() > 1);
        assert!(lines[0].starts_with("{ 1000,"), "{formatted}");
        assert!(
            lines[1].starts_with("  1"),
            "a continuação leva o preenchimento do conjunto"
        );
        assert!(formatted.ends_with(" }"));
    }

    #[test]
    fn a_long_record_puts_each_pair_on_its_own_line() {
        let pairs: Vec<String> = (0..12)
            .map(|n| format!("field{n} |-> \"value number {n}\""))
            .collect();
        let formatted = ppr(&format!("[{}]", pairs.join(", ")));
        assert!(formatted.starts_with("[ field0 |->"), "{formatted}");
        assert!(formatted.lines().count() >= 12);
    }
}
