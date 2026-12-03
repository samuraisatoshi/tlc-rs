//! As três classificações de caractere de `java.lang.Character` que o formatador usa (`isWhitespace`, `isDigit`, `isLetterOrDigit`), sobre unidades UTF-16.
//!
//! Derivado de `java.lang.Character (o JDK) e tlc2/pprint/Parse.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

//! Em ASCII são exatas. Fora do ASCII usam as classes do Rust, que diferem em casos raros (por
//! exemplo, `isDigit` do Java é só a categoria Nd, e `char::is_numeric` do Rust inclui Nl e No); o
//! texto que chega aqui é o de um valor, com cadeias entre aspas, e esse limite está registrado no
//! vault como desconhecido.

fn to_char(unit: u16) -> Option<char> {
    char::from_u32(u32::from(unit))
}

/// `Character.isWhitespace(char)`: os separadores de espaço do Unicode, menos os que não quebram
/// (U+00A0, U+2007, U+202F), mais os controles de tabulação e de fim de linha.
pub(super) fn is_whitespace(unit: u16) -> bool {
    matches!(
        unit,
        0x09..=0x0D
            | 0x1C..=0x1F
            | 0x20
            | 0x1680
            | 0x2000..=0x2006
            | 0x2008..=0x200A
            | 0x2028
            | 0x2029
            | 0x205F
            | 0x3000
    )
}

/// `Character.isDigit(char)`.
pub(super) fn is_digit(unit: u16) -> bool {
    if unit < 0x80 {
        return (0x30..=0x39).contains(&unit);
    }
    to_char(unit).is_some_and(char::is_numeric)
}

/// `Character.isLetterOrDigit(char)`.
pub(super) fn is_letter_or_digit(unit: u16) -> bool {
    if unit < 0x80 {
        return (u8::try_from(unit).unwrap_or(0)).is_ascii_alphanumeric();
    }
    to_char(unit).is_some_and(char::is_alphanumeric)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_classes_are_exact() {
        assert!(is_whitespace(u16::from(b' ')) && is_whitespace(u16::from(b'\n')));
        assert!(
            !is_whitespace(0xA0),
            "o espaço sem quebra não é espaço para o Java"
        );
        assert!(is_digit(u16::from(b'7')) && !is_digit(u16::from(b'a')));
        assert!(!is_letter_or_digit(u16::from(b'_')));
        assert!(is_letter_or_digit(u16::from(b'Z')) && is_letter_or_digit(u16::from(b'0')));
    }
}
