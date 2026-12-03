//! O analisador léxico de TLA+. Reproduz o comportamento do `TLAplusParserTokenManager` que o
//! JavaCC gera de `javacc/tla+.jj`: seis estados léxicos, o maior casamento a cada passo e, no
//! empate, a regra que vem antes na gramática.
//!
//! Derivado de `javacc/tla+.jj` (linhas 1070-1473) e de `getNextToken` em
//! `tla2sany/parser/TLAplusParserTokenManager.java` (linhas 4354-4505) do TLA+ Tools, tag v1.7.4
//! (commit 5a47802b). Licença MIT do original: veja NOTICE.

mod error;
mod input;
mod matchers;
mod module;
mod tables;
#[cfg(test)]
mod tests;

pub use error::LexError;
pub use module::{tokenize_module, ModuleEnd, ModuleTokens};

use crate::token::{Token, TokenKind};
use input::Input;
use matchers::{literal_table, prefix_len, Scan};
use tables::{OPERATORS, WORDS_AND_PUNCTUATION};

/// Os estados léxicos da gramática (`TLAplusParserConstants`, linhas 230-235).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LexState {
    /// Texto fora do módulo: tudo é ignorado até `---- MODULE` ou `--->`.
    Default,
    /// Depois de `--->`: só números e identificadores importam.
    Pragma,
    /// Dentro do módulo.
    Spec,
    /// Dentro de um comentário `(* ... *)`.
    InComment,
    /// Dentro de um comentário aninhado em outro.
    Embedded,
    /// Dentro de um comentário de linha `\* ...`.
    InEolComment,
}

/// O que a gramática manda fazer com um casamento.
#[derive(Debug, Clone, Copy)]
enum Outcome {
    /// Regra `TOKEN`: devolve o token e, se houver, troca de estado.
    Token(TokenKind, Option<LexState>),
    /// Regra `SKIP`: consome o texto e o descarta.
    Skip(Option<LexState>, Hook),
    /// Regra `SPECIAL_TOKEN`: consome o texto sem devolver token, mas o guarda como comentário
    /// do próximo token.
    Special(Option<LexState>, Hook),
    /// Regra `MORE`: consome o texto e continua o mesmo token, no novo estado.
    More(Option<LexState>),
}

/// As ações léxicas da gramática sobre `bracketCount` (linhas 1130, 1135 e 1136).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hook {
    Nothing,
    /// `(*` dentro de um comentário: `bracketCount++`.
    NestedOpen,
    /// `*)` num comentário aninhado: `bracketCount--` e, se zerou, volta a `InComment`.
    NestedClose,
}

struct Hit {
    len: usize,
    outcome: Outcome,
}

/// O melhor casamento até aqui: o mais longo, e o primeiro oferecido em caso de empate.
struct Best {
    hit: Option<Hit>,
    /// O máximo de unidades olhadas por qualquer regra, para a mensagem de erro.
    examined: usize,
}

impl Best {
    fn new() -> Best {
        Best {
            hit: None,
            examined: 1,
        }
    }

    fn offer(&mut self, len: usize, outcome: Outcome) {
        if len > 0 && self.hit.as_ref().is_none_or(|hit| len > hit.len) {
            self.hit = Some(Hit { len, outcome });
        }
    }

    fn scan(&mut self, scan: Scan, outcome: Outcome) {
        self.examined = self.examined.max(scan.examined);
        if let Some(len) = scan.len {
            self.offer(len, outcome);
        }
    }

    fn literal(&mut self, rest: &[u16], text: &str, outcome: Outcome) {
        let seen = prefix_len(rest, 0, text);
        if seen == text.len() {
            self.offer(seen, outcome);
        } else {
            self.examined = self.examined.max(seen + 1);
        }
    }

    fn table(&mut self, rest: &[u16], table: &[(TokenKind, &[&str])]) {
        let (hit, examined) = literal_table(rest, table);
        self.examined = self.examined.max(examined);
        if let Some((kind, len)) = hit {
            self.offer(len, Outcome::Token(kind, None));
        }
    }

    fn token(&mut self, hit: Option<(TokenKind, usize)>) {
        if let Some((kind, len)) = hit {
            self.offer(len, Outcome::Token(kind, None));
        }
    }
}

/// O analisador léxico: o texto, a posição e o estado. `next_token` devolve um token por
/// chamada, e `Eof` quando o texto acaba.
pub struct Lexer {
    input: Input,
    position: usize,
    state: LexState,
    /// `bracketCount` da gramática: a profundidade de comentários aninhados.
    bracket_count: i32,
    /// Onde começou a última tentativa de ler um token (`SimpleCharStream.tokenBegin`).
    token_begin: Option<usize>,
    /// Os comentários lidos desde o último token devolvido (`specialToken` do gerado).
    pending_comments: Vec<String>,
}

impl Lexer {
    /// Um léxico no estado `Default`, o de um arquivo `.tla` que ainda não chegou ao módulo.
    pub fn new(text: &str) -> Lexer {
        Lexer::with_state(text, LexState::Default)
    }

    /// Um léxico que começa no estado dado. O leitor de `.cfg` do TLC começa em `Spec`.
    pub fn with_state(text: &str, state: LexState) -> Lexer {
        Lexer {
            input: Input::new(text),
            position: 0,
            state,
            bracket_count: 0,
            token_begin: None,
            pending_comments: Vec::new(),
        }
    }

    pub fn state(&self) -> LexState {
        self.state
    }

    /// A linha onde começou a última tentativa de ler um token, que é a do último token lido ou a
    /// do trecho que o léxico recusou (`SimpleCharStream.getBeginLine`). O `.cfg` a usa nas
    /// mensagens de erro. No fim do texto é a linha do último caractere; antes de qualquer
    /// leitura, ou num texto vazio, é 0.
    pub fn begin_line(&self) -> u32 {
        self.token_begin
            .map_or(0, |index| self.input.line_at(index))
    }

    /// A linha do último caractere do texto: onde `SimpleCharStream.getEndLine` está quando o
    /// léxico bate no fim do texto no meio de um comentário (o parser a compara com
    /// `begin_line` na mensagem de erro léxico). Num texto vazio é 0.
    pub fn end_line(&self) -> u32 {
        self.input
            .len()
            .checked_sub(1)
            .map_or(0, |last| self.input.line_at(last))
    }

    /// `SwitchTo`: o parser o usa para voltar ao estado `Default` ao fim de um módulo.
    pub fn switch_to(&mut self, state: LexState) {
        self.state = state;
    }

    pub fn next_token(&mut self) -> Result<Token, LexError> {
        'token: loop {
            if self.position >= self.input.len() {
                // O fim do texto deixa o início do token no último caractere lido.
                self.token_begin = self.input.len().checked_sub(1);
                return Ok(self.end_of_file());
            }
            if self.state == LexState::Spec {
                // Atalho do gerado: espaço, tabulação e quebras de linha são pulados antes da
                // busca do token.
                while self.position < self.input.len() && is_blank(self.input.unit(self.position)) {
                    self.position += 1;
                }
                if self.position >= self.input.len() {
                    continue 'token;
                }
            }
            let begin = self.position;
            self.token_begin = Some(begin);
            let mut piece = begin;
            loop {
                let hit = self
                    .best_match(piece)
                    .map_err(|examined| self.failure(begin, piece, examined))?;
                let end = piece + hit.len;
                match hit.outcome {
                    Outcome::Token(kind, next) => {
                        self.position = end;
                        self.state = next.unwrap_or(self.state);
                        return Ok(self.token(kind, begin, end));
                    }
                    Outcome::Skip(next, hook) => {
                        self.position = end;
                        self.run(hook);
                        self.state = next.unwrap_or(self.state);
                        continue 'token;
                    }
                    Outcome::Special(next, hook) => {
                        self.position = end;
                        self.pending_comments.push(self.input.text(begin, end));
                        self.run(hook);
                        self.state = next.unwrap_or(self.state);
                        continue 'token;
                    }
                    Outcome::More(next) => {
                        self.state = next.unwrap_or(self.state);
                        if end >= self.input.len() {
                            self.position = end;
                            return Err(self.eof_error(String::new()));
                        }
                        piece = end;
                    }
                }
            }
        }
    }

    fn run(&mut self, hook: Hook) {
        match hook {
            Hook::Nothing => {}
            Hook::NestedOpen => self.bracket_count += 1,
            Hook::NestedClose => {
                self.bracket_count -= 1;
                if self.bracket_count == 0 {
                    self.state = LexState::InComment;
                }
            }
        }
    }

    /// As regras do estado atual, na ordem da gramática. Quando nenhuma casa, devolve quantas
    /// unidades foram olhadas.
    fn best_match(&self, at: usize) -> Result<Hit, usize> {
        let rest = self.input.rest(at);
        let mut best = Best::new();
        match self.state {
            LexState::Default => {
                let pragma = Outcome::Token(TokenKind::BeginPragma, Some(LexState::Pragma));
                best.literal(rest, "--->", pragma);
                let module = Outcome::Token(TokenKind::Bm1, Some(LexState::Spec));
                best.scan(matchers::begin_module(rest), module);
                best.offer(1, Outcome::Skip(None, Hook::Nothing));
            }
            LexState::Pragma => {
                best.scan(
                    matchers::pragma_number(rest),
                    Outcome::Token(TokenKind::Number, None),
                );
                let module = Outcome::Token(TokenKind::Bm2, Some(LexState::Spec));
                best.scan(matchers::begin_module(rest), module);
                best.offer(1, Outcome::Skip(None, Hook::Nothing));
                best.token(matchers::junction(rest));
                best.scan(
                    matchers::identifier(rest),
                    Outcome::Token(TokenKind::Identifier, None),
                );
            }
            LexState::Spec => self.spec_rules(rest, &mut best),
            LexState::InComment => {
                let nested = Outcome::Special(Some(LexState::Embedded), Hook::NestedOpen);
                best.literal(rest, "(*.", nested);
                best.literal(rest, "(*", nested);
                best.literal(
                    rest,
                    "*)",
                    Outcome::Special(Some(LexState::Spec), Hook::Nothing),
                );
                best.offer(1, Outcome::More(None));
            }
            LexState::Embedded => {
                best.literal(rest, "*)", Outcome::Special(None, Hook::NestedClose));
                let nested = Outcome::Special(None, Hook::NestedOpen);
                best.literal(rest, "(*.", nested);
                best.literal(rest, "(*", nested);
                best.offer(1, Outcome::More(None));
            }
            LexState::InEolComment => {
                let end_of_line = Outcome::Special(Some(LexState::Spec), Hook::Nothing);
                best.literal(rest, "\r\n", end_of_line);
                best.literal(rest, "\n", end_of_line);
                best.literal(rest, "\r", end_of_line);
                best.offer(1, Outcome::More(None));
            }
        }
        best.hit.ok_or(best.examined)
    }

    /// O estado `Spec`, na ordem do arquivo: comentários, marcadores de módulo, palavras e
    /// pontuação, números e textos, junções, operadores, identificadores e passos de prova.
    fn spec_rules(&self, rest: &[u16], best: &mut Best) {
        let comment = Outcome::More(Some(LexState::InComment));
        best.literal(rest, "(*.", comment);
        best.literal(rest, "(*", comment);
        best.literal(rest, "\\*", Outcome::More(Some(LexState::InEolComment)));
        best.scan(
            matchers::begin_module(rest),
            Outcome::Token(TokenKind::Bm0, None),
        );
        best.scan(
            matchers::separator(rest),
            Outcome::Token(TokenKind::Separator, None),
        );
        best.scan(
            matchers::end_module(rest),
            Outcome::Token(TokenKind::EndModule, None),
        );
        best.table(rest, WORDS_AND_PUNCTUATION);
        best.scan(
            matchers::number_literal(rest),
            Outcome::Token(TokenKind::NumberLiteral, None),
        );
        best.scan(
            matchers::string_literal(rest),
            Outcome::Token(TokenKind::StringLiteral, None),
        );
        best.token(matchers::junction(rest));
        best.table(rest, OPERATORS);
        best.scan(
            matchers::identifier(rest),
            Outcome::Token(TokenKind::Identifier, None),
        );
        best.token(matchers::proof_step(rest));
    }

    fn token(&mut self, kind: TokenKind, begin: usize, end: usize) -> Token {
        Token {
            kind,
            image: self.input.text(begin, end),
            begin_line: self.input.line_at(begin),
            begin_column: self.input.column_at(begin),
            end_line: self.input.line_at(end - 1),
            end_column: self.input.column_at(end - 1),
            comments: std::mem::take(&mut self.pending_comments),
        }
    }

    /// O token de fim de texto fica na posição do último caractere lido, como no JavaCC; num texto
    /// vazio, que não leu nenhum, a posição é 0:0 (observado no jar).
    fn end_of_file(&mut self) -> Token {
        let (line, column) = if self.input.is_empty() {
            (0, 0)
        } else {
            let last = self.input.len() - 1;
            (self.input.line_at(last), self.input.column_at(last))
        };
        Token {
            kind: TokenKind::Eof,
            image: String::new(),
            begin_line: line,
            begin_column: column,
            end_line: line,
            end_column: column,
            comments: std::mem::take(&mut self.pending_comments),
        }
    }

    /// O erro quando nenhuma regra casou em `piece` (`examined` conta as unidades olhadas, a
    /// ofensora inclusive). `begin` é onde o token começou.
    fn failure(&self, begin: usize, piece: usize, examined: usize) -> LexError {
        let len = self.input.len();
        let last_read = (piece + examined).min(len);
        let seen = last_read - piece;
        if last_read >= len {
            let after = if seen <= 1 {
                String::new()
            } else {
                self.input.text(begin, len)
            };
            return self.eof_error(after);
        }
        let offending = last_read - 1;
        let after = if seen <= 1 {
            String::new()
        } else {
            self.input.text(begin, offending)
        };
        LexError::new(
            self.input.line_at(offending),
            self.input.column_at(offending),
            Some(self.input.unit(offending)),
            &after,
        )
    }

    /// O texto acabou no meio de uma regra: a posição é a seguinte à do último caractere, ou o
    /// início da linha de baixo se ele for uma quebra de linha.
    fn eof_error(&self, after: String) -> LexError {
        let last = self.input.len() - 1;
        let unit = self.input.unit(last);
        let (line, column) = if unit == 0x0A || unit == 0x0D {
            (self.input.line_at(last) + 1, 0)
        } else {
            (self.input.line_at(last), self.input.column_at(last) + 1)
        };
        LexError::new(line, column, None, &after)
    }
}

fn is_blank(unit: u16) -> bool {
    matches!(unit, 0x20 | 0x09 | 0x0A | 0x0D)
}
