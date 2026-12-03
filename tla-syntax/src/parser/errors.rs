//! O texto do erro de sintaxe, como `msgStackToString` e `ParseException.getShortMessage` o
//! montam: a linha "Was expecting", o "Encountered" com tantos tokens quanto a maior sequência
//! esperada e a pilha residual de produções.
//!
//! Derivado de `javacc/tla+.jj` (linhas 731-762) e de `tla2sany/parser/ParseException.java` do
//! TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use super::fail::ParseExc;
use super::state::Parser;

const EOF_IMAGE: &str = "<EOF>";
const RESIDUAL_STACK_ENTRIES: usize = 5;

/// `ParseException.add_escapes`: escapes de Java sobre as unidades UTF-16 do texto.
pub(crate) fn add_escapes(text: &str) -> String {
    let mut out = String::new();
    for unit in text.encode_utf16() {
        match unit {
            0 => {}
            0x08 => out.push_str("\\b"),
            0x09 => out.push_str("\\t"),
            0x0A => out.push_str("\\n"),
            0x0C => out.push_str("\\f"),
            0x0D => out.push_str("\\r"),
            0x22 => out.push_str("\\\""),
            0x27 => out.push_str("\\'"),
            0x5C => out.push_str("\\\\"),
            0x20..=0x7E => out.push(char::from(unit as u8)),
            _ => out.push_str(&format!("\\u{unit:04x}")),
        }
    }
    out
}

impl Parser {
    /// A imagem do token atual para `add_escapes(currentToken.image)`. Antes do primeiro token a
    /// imagem é nula e `add_escapes` falha em `str.length()`, com a mensagem da JVM.
    fn current_image(&self, token: i32) -> String {
        let image = self.ts.borrow().tokens[token as usize].image.clone();
        image.unwrap_or_else(|| {
            panic!(
                "NullPointerException: Cannot invoke \"String.length()\" because \"str\" is null"
            )
        })
    }

    /// `getShortMessage()`: a mensagem simples, ou o "Encountered ..." da exceção especial.
    fn short_message(&self, exception: &ParseExc) -> String {
        let Some(special) = &exception.special else {
            return exception.message.clone();
        };
        let max_size = special.expected.iter().map(Vec::len).max().unwrap_or(0);
        let mut text = String::from("Encountered \"");
        let first = special.current + 1;
        for i in 0..max_size {
            let token = first + i as i32;
            if i != 0 {
                text.push(' ');
            }
            if self.tk_kind(token) == 0 {
                text.push_str(EOF_IMAGE);
                break;
            }
            text.push_str(&self.tk_image(token));
        }
        text.push_str(&format!(
            "\" at line {}, column {} and token \"{}\" ",
            self.tk_begin_line(first),
            self.tk_begin_column(first),
            add_escapes(&self.current_image(special.current))
        ));
        text
    }

    /// `msgStackToString(e)`: o texto que `parse()` imprime para um erro de sintaxe.
    pub(crate) fn msg_stack_to_string(&self, exception: &ParseExc) -> String {
        let mut text = String::from("***Parse Error***\n");
        let expecting = self.expecting();
        if !expecting.is_empty() {
            text.push_str(&format!("Was expecting \"{expecting}\"\n"));
        }
        text.push_str(&self.short_message(exception));
        text.push_str("\n\nResidual stack trace follows:\n");
        let stack = self.msg_stack.borrow();
        for (name, token) in stack.iter().rev().take(RESIDUAL_STACK_ENTRIES) {
            text.push_str(&format!(
                "{name} starting at line {}, column {}.\n",
                self.tk_begin_line(*token),
                self.tk_begin_column(*token)
            ));
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_follow_the_jar() {
        assert_eq!(add_escapes("a\"b\\c\n\t'\u{0}"), "a\\\"b\\\\c\\n\\t\\'");
        assert_eq!(add_escapes("é"), "\\u00e9");
        assert_eq!(add_escapes("𝕏"), "\\ud835\\udd4f");
    }
}
