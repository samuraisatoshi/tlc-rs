//! `TLAExpr`: uma expressão do algoritmo, como as linhas de tokens que o `pcal.trans` guarda.
//! O dump é o de `TLAExpr.toString` (o que `-writeAST` grava): `<< "a", "b" >>`, com uma linha
//! por linha da expressão e a barra invertida duplicada.
//!
//! Porte de `pcal/TLAExpr.java` (TLA+ Tools 2.19, rev 5a47802).

use crate::token::{Token, STRING};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Expr {
    pub lines: Vec<Vec<Token>>,
}

impl Expr {
    pub fn new(lines: Vec<Vec<Token>>) -> Expr {
        Expr { lines }
    }

    /// O texto do `toString` do jar.
    pub fn dump(&self) -> String {
        let mut text = String::from("<< ");
        let mut nonempty = false;
        for (index, line) in self.lines.iter().enumerate() {
            if index > 0 {
                text.push('\n');
            }
            for token in line {
                if nonempty {
                    text.push_str(", ");
                }
                nonempty = true;
                text.push_str(&quoted(token));
            }
        }
        text.push_str(" >>");
        text
    }
}

/// O token entre aspas, com a barra invertida duplicada; um `STRING` vira as três partes
/// `"\"", "texto", "\""`.
fn quoted(token: &Token) -> String {
    if token.kind == STRING {
        return format!("\"\\\"\", \"{}\", \"\\\"\"", token.text);
    }
    let escaped = token.text.replace('\\', "\\\\");
    format!("\"{escaped}\"")
}

#[cfg(test)]
mod tests;
