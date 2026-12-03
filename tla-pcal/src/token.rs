//! `TLAToken`: um token de uma expressão TLA+ dentro do algoritmo PlusCal.
//!
//! Porte de `pcal/TLAToken.java` (TLA+ Tools 2.19, rev 5a47802).

pub const BUILTIN: u8 = 1;
pub const NUMBER: u8 = 2;
pub const STRING: u8 = 3;
pub const IDENT: u8 = 4;
pub const ADDED: u8 = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// O texto do token. Para `STRING`, o texto sem as aspas.
    pub text: String,
    /// A coluna do primeiro caractere na expressão.
    pub column: usize,
    pub kind: u8,
}

impl Token {
    pub fn new(text: impl Into<String>, column: usize, kind: u8) -> Token {
        Token {
            text: text.into(),
            column,
            kind,
        }
    }

    /// `getWidth()`: a largura no texto de entrada; a aspa conta dois a mais no `STRING`.
    pub fn width(&self) -> usize {
        if self.kind == STRING {
            self.text.chars().count() + 2
        } else {
            self.text.chars().count()
        }
    }
}

#[cfg(test)]
mod tests;
