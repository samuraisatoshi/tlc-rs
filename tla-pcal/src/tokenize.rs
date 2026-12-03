//! `Tokenize.TokenizeExpr`: divide uma expressão TLA+ de um algoritmo PlusCal nas linhas de
//! tokens que o `pcal.trans` guarda no AST.
//!
//! O jar usa um autômato de ~40 estados (`Tokenize.java`, herdado do `tla2tex`). Aqui a regra é a
//! mesma naquilo que o corpus usa: identificador, número (decimal, `\b`, `\o`, `\h`), texto entre
//! aspas, comentário de linha (`\*`) e de bloco (`(* *)`), e o operador de maior comprimento.
//!
//! A régua é o dump do jar: cada expressão de `golden/pcal/` é uma lista de tokens.

use crate::expr::Expr;
use crate::token::{Token, BUILTIN, IDENT, NUMBER, STRING};

/// Os operadores de mais de um caractere, do mais longo para o mais curto.
const OPERATORS: &[&str] = &[
    "-+->", "<=>", "::=", "|->", "<=>", "=<>", "\\leq", "=>", "=<", "<=", ">=", "<<", ">>", "[]",
    "<>", "..", ":=", "@@", ":>", "<:", "/\\", "\\/", "~>", "->", "<-",
];

pub struct Tokenizer {
    chars: Vec<char>,
    at: usize,
    line: usize,
    column: usize,
}

impl Tokenizer {
    pub fn new(source: &str) -> Tokenizer {
        Tokenizer {
            chars: source.chars().collect(),
            at: 0,
            line: 0,
            column: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.at + offset).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.at += 1;
        if ch == '\n' {
            self.line += 1;
            self.column = 0;
        } else {
            self.column += 1;
        }
        Some(ch)
    }

    /// A próxima linha de tokens da expressão, ou `None` no fim.
    fn next_line(&mut self) -> Option<Vec<Token>> {
        let mut tokens = Vec::new();
        loop {
            match self.peek() {
                None => {
                    return if tokens.is_empty() {
                        None
                    } else {
                        Some(tokens)
                    };
                }
                Some('\n') => {
                    self.bump();
                    return Some(tokens);
                }
                Some(ch) if ch.is_whitespace() => {
                    self.bump();
                }
                Some('\\') if self.peek_at(1) == Some('*') => {
                    while let Some(ch) = self.bump() {
                        if ch == '\n' {
                            break;
                        }
                    }
                }
                Some('(') if self.peek_at(1) == Some('*') => {
                    self.bump();
                    self.bump();
                    while self.peek().is_some() {
                        if self.peek() == Some('*') && self.peek_at(1) == Some(')') {
                            self.bump();
                            self.bump();
                            break;
                        }
                        self.bump();
                    }
                }
                Some(_) => {
                    let token = self.next_token();
                    tokens.push(token);
                }
            }
        }
    }

    fn next_token(&mut self) -> Token {
        let column = self.column;
        let start = self.at;
        let first = self.peek().unwrap_or(' ');
        if first.is_ascii_alphabetic() || first == '_' {
            while matches!(self.peek(), Some(ch) if ch.is_ascii_alphanumeric() || ch == '_') {
                self.bump();
            }
            return Token::new(self.text(start), column, IDENT);
        }
        if first.is_ascii_digit() {
            while matches!(self.peek(), Some(ch) if ch.is_ascii_alphanumeric()) {
                self.bump();
            }
            return Token::new(self.text(start), column, NUMBER);
        }
        if first == '"' {
            self.bump();
            let mut text = String::new();
            while let Some(ch) = self.bump() {
                if ch == '"' {
                    break;
                }
                text.push(ch);
            }
            return Token::new(text, column, STRING);
        }
        if first == '\\' {
            // Operador embutido (`\in`, `\cup`, `\A`) ou a diferença de conjuntos (`\`).
            if matches!(self.peek_at(1), Some(ch) if ch.is_ascii_alphabetic()) {
                self.bump();
                while matches!(self.peek(), Some(ch) if ch.is_ascii_alphabetic()) {
                    self.bump();
                }
                return Token::new(self.text(start), column, BUILTIN);
            }
            self.bump();
            return Token::new("\\", column, BUILTIN);
        }
        for operator in OPERATORS {
            if self.matches(operator) {
                for _ in operator.chars() {
                    self.bump();
                }
                return Token::new(*operator, column, BUILTIN);
            }
        }
        self.bump();
        Token::new(first.to_string(), column, BUILTIN)
    }

    fn matches(&self, text: &str) -> bool {
        text.chars()
            .enumerate()
            .all(|(offset, ch)| self.peek_at(offset) == Some(ch))
    }

    fn text(&self, start: usize) -> String {
        self.chars[start..self.at].iter().collect()
    }
}

/// A expressão inteira, linha por linha, com os tokens do jar.
pub fn tokenize_expression(source: &str) -> Result<Expr, String> {
    let mut tokenizer = Tokenizer::new(source);
    let mut lines = Vec::new();
    while let Some(line) = tokenizer.next_line() {
        lines.push(line);
    }
    Ok(Expr::new(lines))
}

#[cfg(test)]
mod tests;
