//! O gerador do módulo TLA+ do `pcal.trans` (cardtask CD-TLARS-010-T12).
//!
//! O jar reescreve o arquivo de entrada: o texto fora do bloco `BEGIN/END TRANSLATION` fica
//! como está (medido: igual em 88/88 specs do corpus) e só o corpo do bloco é gerado.

mod body;
mod branch;
mod changed;
#[cfg(test)]
mod corpus_tests;
mod explode;
mod expr;
mod fairness;
mod procedure;
mod process;
mod rename;
mod stmt;
mod subscript;
mod writer;

use crate::crc;
use crate::parse;

/// O marcador do começo do bloco de tradução.
pub const BEGIN: &str = "\\* BEGIN TRANSLATION";
/// O marcador do fim do bloco.
pub const END: &str = "\\* END TRANSLATION";
/// O `\* END TRANSLATION ` do bloco moderno: o jar escreve o prefixo e mais um espaço.
const END_MODERN: &str = "\\* END TRANSLATION ";

/// O nome do arquivo no formato do bloco novo (sem chksum) ainda não é gerado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenerateError {
    /// A spec não tem algoritmo que o parser entenda: a mensagem é a do parser.
    Parse(String),
    /// O texto não tem a linha `BEGIN TRANSLATION`: o jar escreve o bloco moderno.
    NoBlock,
    /// Tem o `BEGIN` e não tem o `END`: o jar para com essa mensagem.
    NoEnd,
    /// O construto ainda não tem gerador (a cardtask T13 cobre o resto).
    Unsupported(&'static str),
    /// `PcalTLAGen.GenAssign`: a atribuição a uma variável fora da lista que o jar montou.
    UndeclaredAssignment {
        var: String,
        line: usize,
        col: usize,
    },
}

impl std::fmt::Display for GenerateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GenerateError::Parse(message) => write!(f, "parse: {message}"),
            GenerateError::NoBlock => write!(f, "sem bloco BEGIN/END TRANSLATION"),
            GenerateError::NoEnd => write!(f, "No line containing `END TRANSLATION"),
            GenerateError::Unsupported(what) => write!(f, "sem gerador para {what}"),
            GenerateError::UndeclaredAssignment { var, .. } => {
                write!(f, "atribuição a variável não declarada {var}")
            }
        }
    }
}

/// `PcalTLAGen.GenAssign` sobre o texto do módulo: o bloco do erro, quando o gerador recusa uma
/// atribuição a variável que o algoritmo não declara. Qualquer outra falha do gerador não vira
/// mensagem: o jar não tem equivalente medido para ela.
pub fn undeclared_assignment(text: &str) -> Option<String> {
    match generate_module(text) {
        Err(GenerateError::UndeclaredAssignment { var, line, col }) => {
            Some(crate::error::error_at(
                &format!("Assignment to undeclared variable {var}"),
                line,
                col,
            ))
        }
        _ => None,
    }
}

/// O arquivo inteiro reescrito: a entrada com o corpo do bloco gerado de novo. Sem o bloco
/// antigo, o jar escreve o bloco moderno com os dois CRC32 (`trans.java:845-850`, `:990-1010`).
pub fn generate_module(text: &str) -> Result<String, GenerateError> {
    let parsed = parse::parse_module(text).map_err(GenerateError::Parse)?;
    let (ast, renamed) = rename::fix(&parsed.ast);
    let body = body::generate(&ast, parsed.fair)?;
    let mut inner = String::new();
    for line in &renamed {
        inner.push_str(line);
        inner.push('\n');
    }
    inner.push_str(&body);
    let (prefix, suffix) = match split_block(text) {
        Ok(parts) => parts,
        Err(GenerateError::NoBlock) => modern_block(text, &ast, &inner)?,
        Err(other) => return Err(other),
    };
    Ok(format!("{prefix}{inner}{suffix}"))
}

/// O texto até a linha do `BEGIN` (inclusive) e do `END` (inclusive) até o fim.
fn split_block(text: &str) -> Result<(String, String), GenerateError> {
    let lines: Vec<&str> = text.split('\n').collect();
    let begin = lines
        .iter()
        .position(|line| line.trim_start().starts_with(BEGIN))
        .ok_or(GenerateError::NoBlock)?;
    let end = lines
        .iter()
        .position(|line| line.trim_start().starts_with(END))
        .ok_or(GenerateError::NoEnd)?;
    if end <= begin {
        return Err(GenerateError::NoEnd);
    }
    let prefix = format!("{}\n", lines[..=begin].join("\n"));
    let suffix = lines[end..].join("\n");
    Ok((prefix, suffix))
}

/// `trans.performTranslation` sem bloco antigo: os dois marcadores entram depois da linha do `*)`
/// que fecha o comentário do algoritmo, com os CRC32 no lugar dos `ffffffff` do template.
fn modern_block(
    text: &str,
    ast: &crate::ast::Ast,
    inner: &str,
) -> Result<(String, String), GenerateError> {
    let close = closing_comment_line(&parse::untab(text)).ok_or(GenerateError::Unsupported(
        "/**/) fecha o comentário do algoritmo",
    ))?;
    let header = format!(
        "{BEGIN} (chksum(pcal) = \"{}\" /\\ chksum(tla) = \"{}\")",
        crc::checksum(&ast.dump()),
        checksum_lines(inner)
    );
    let lines: Vec<&str> = text.split('\n').collect();
    let prefix = format!("{}\n{header}\n", lines[..=close].join("\n"));
    let suffix = format!("{END_MODERN}\n{}", lines[close + 1..].join("\n"));
    Ok((prefix, suffix))
}

/// `Validator.checksum(Vector)`: as linhas da tradução concatenadas, sem quebra de linha.
fn checksum_lines(text: &str) -> String {
    let mut parts: Vec<&str> = text.split('\n').collect();
    parts.pop();
    crc::checksum(&parts.concat())
}

/// A linha (0-based) do `*)` que fecha o comentário que contém o algoritmo: o jar conta os
/// `(*`/`*)` a partir do fim de `--algorithm`, com profundidade 1 (`trans.java:766-820`).
fn closing_comment_line(untabbed: &str) -> Option<usize> {
    let chars: Vec<char> = untabbed.chars().collect();
    let (start, _) = parse::algorithm_start(untabbed).ok()?;
    let mut depth = 1usize;
    let mut at = start;
    while at + 1 < chars.len() {
        match (chars[at], chars[at + 1]) {
            ('(', '*') => {
                depth += 1;
                at += 2;
            }
            ('*', ')') => {
                depth -= 1;
                at += 2;
                if depth == 0 {
                    return Some(chars[..at].iter().filter(|ch| **ch == '\n').count());
                }
            }
            _ => at += 1,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_without_the_block_is_refused() {
        assert_eq!(
            split_block("---- MODULE A ----\n").unwrap_err(),
            GenerateError::NoBlock
        );
        let text = "a\n\\* BEGIN TRANSLATION - x\nbody\n\\* END TRANSLATION - y\nz\n";
        let (prefix, suffix) = split_block(text).expect("bloco");
        assert_eq!(prefix, "a\n\\* BEGIN TRANSLATION - x\n");
        assert_eq!(suffix, "\\* END TRANSLATION - y\nz\n");
    }

    /// O jar acha o `BEGIN` e depois procura o `END` **depois** dele: sem `END` à frente ele para
    /// com `No line containing \`END TRANSLATION` (`trans.java:700-706`).
    #[test]
    fn an_end_before_the_begin_is_refused() {
        let text = "\\* END TRANSLATION\na\n\\* BEGIN TRANSLATION\n";
        assert_eq!(split_block(text).unwrap_err(), GenerateError::NoEnd);
    }
}
