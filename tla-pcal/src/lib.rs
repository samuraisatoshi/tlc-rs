//! O front-end PCal (PlusCal), derivado de `pcal` do TLA+ Tools 2.19 / v1.7.4 (commit 5a47802).
//! Licença MIT do original: veja NOTICE.
//!
//! A régua é o que o `pcal.trans` do jar escreve: o AST (`-writeAST`), os rótulos
//! (`-reportLabels`) e o módulo traduzido (o texto que ele deixa no arquivo de entrada).
//! O golden de 93 specs está em `golden/pcal/` e o do módulo em `golden/pcal-gen/`.

#![forbid(unsafe_code)]

pub mod ast;
pub mod crc;
pub mod error;
pub mod expr;
pub mod generate;
pub mod parse;
pub mod print;
pub mod reader;
pub mod report;
pub mod token;
pub mod tokenize;
pub mod trans;
pub mod validator;

pub use generate::{generate_module, GenerateError};
pub use trans::{translate, TranslateOutcome};

/// O AST sem espaço fora das cadeias: o layout do `-writeAST` é do impressor do jar, não é a
/// estrutura. A comparação é da sequência de tokens; dentro das aspas nada muda.
pub fn normalize_ast(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_string = false;
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if in_string {
            out.push(ch);
            if ch == '\\' {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        if ch == '"' {
            in_string = true;
            out.push(ch);
        } else if !ch.is_whitespace() {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests;
