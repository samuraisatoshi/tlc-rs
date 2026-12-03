//! O erro léxico, com a mensagem que o analisador léxico do jar escreve.
//!
//! Derivado de `tla2sany/parser/TokenMgrError.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b),
//! métodos `addEscapes` e `LexicalError` (linhas 31-107). Licença MIT do original: veja NOTICE.

use std::fmt;

/// Um trecho do texto que nenhuma regra do léxico aceita, ou um fim de texto dentro de um
/// comentário. A linha e a coluna são as que o jar informa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub line: u32,
    pub column: u32,
    /// A mensagem completa, igual à de `TokenMgrError.getMessage()`.
    pub message: String,
}

impl LexError {
    /// `offending` é o caractere que não casou; `None` quando o texto acabou.
    pub(super) fn new(line: u32, column: u32, offending: Option<u16>, after: &str) -> LexError {
        let seen = match offending {
            None => "<EOF> ".to_string(),
            Some(unit) => format!("\"{}\" ({unit}), ", escape(&[unit])),
        };
        LexError {
            line,
            column,
            message: format!(
                "Lexical error at line {line}, column {column}.  Encountered: {seen}after : \"{}\"",
                escape(&after.encode_utf16().collect::<Vec<u16>>())
            ),
        }
    }
}

impl fmt::Display for LexError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for LexError {}

/// `TokenMgrError.addEscapes`: o NUL some, os controles e as aspas ganham escape e o que está
/// fora de `0x20..=0x7e` vira `\uXXXX`.
fn escape(units: &[u16]) -> String {
    let mut out = String::new();
    for &unit in units {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stray_character_is_reported_with_its_code_and_what_came_before() {
        let error = LexError::new(3, 7, Some(u16::from(b'?')), "ab");
        assert_eq!(
            error.message,
            "Lexical error at line 3, column 7.  Encountered: \"?\" (63), after : \"ab\""
        );
        assert_eq!((error.line, error.column), (3, 7));
    }

    #[test]
    fn the_end_of_the_text_is_reported_as_eof() {
        let error = LexError::new(1, 5, None, "");
        assert_eq!(
            error.message,
            "Lexical error at line 1, column 5.  Encountered: <EOF> after : \"\""
        );
    }

    #[test]
    fn escapes_follow_the_jar() {
        assert_eq!(
            escape(&[0x09, 0x0A, 0x22, 0x27, 0x5C, 0x00, 0x7F, 0xE9]),
            "\\t\\n\\\"\\'\\\\\\u007f\\u00e9"
        );
    }

    #[test]
    fn a_character_outside_ascii_is_shown_as_a_unicode_escape() {
        let error = LexError::new(2, 1, Some(0xE9), "");
        assert!(
            error.message.contains("\"\\u00e9\" (233)"),
            "{}",
            error.message
        );
    }
}
