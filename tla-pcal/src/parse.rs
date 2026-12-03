//! O parser do algoritmo PlusCal: do texto do módulo ao AST.
//!
//! Porte de 'pcal/ParseAlgorithm.java' (TLA+ Tools 2.19, rev 5a47802): declarações,
//! 'define', procedimentos, processos, corpo e a passada de rótulos. O que não está coberto
//! devolve erro nomeado, em vez de um AST errado.

mod decl;
mod entry;
mod labels;
mod lexer;
mod macros;
mod stmt;

#[cfg(test)]
mod tests;

pub(crate) use entry::algorithm_start;
pub(crate) use entry::untab;
pub use entry::{parse_algorithm, parse_module, AddedLabel, CallSite, Parsed};

use std::collections::BTreeSet;

use crate::ast::{Ast, Procedure, Process};
use crate::expr::Expr;
use crate::token::{Token, IDENT, STRING};

use decl::{RawProcedure, RawProcess};
use labels::{add_labels, make_labelled};
use lexer::{Tok, EXPR_STOPS};
use macros::{check_duplicates, expand_body, RawMacro};
use stmt::RawStmt;

pub(super) struct Parser {
    pub toks: Vec<Tok>,
    pub at: usize,
    p_syntax: bool,
    c_syntax: bool,
    current_procedure: Option<String>,
    procedures_called: Vec<String>,
    plus_labels: Vec<String>,
    minus_labels: Vec<String>,
    macros: Vec<RawMacro>,
    pub procedure_vars: Vec<String>,
    pub all_labels: BTreeSet<String>,
    pub next_label_num: usize,
    pub added_labels: Vec<AddedLabel>,
    pub calls: Vec<CallSite>,
    /// 'ParseAlgorithm.hasLabel': o algoritmo tem ao menos um rótulo digitado pelo usuário.
    pub has_label: bool,
    fair: bool,
}

impl Parser {
    pub fn peek(&self) -> Option<&str> {
        self.toks.get(self.at).map(|tok| tok.text.as_str())
    }

    pub fn peek_at(&self, offset: usize) -> Option<&str> {
        self.toks.get(self.at + offset).map(|tok| tok.text.as_str())
    }

    pub fn bump(&mut self) -> Option<Tok> {
        let tok = self.toks.get(self.at).cloned();
        if tok.is_some() {
            self.at += 1;
        }
        tok
    }

    pub fn eat(&mut self, text: &str) -> bool {
        if self.peek() == Some(text) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    /// 'GobbleThis': um ';' ausente antes de 'end', 'begin', '{' etc. é tolerado; antes de um
    /// comando que engoliria um rótulo é o erro de ';' faltando; qualquer outro token errado é o
    /// erro do jar, com a posição do token achado.
    pub fn expect(&mut self, text: &str) -> Result<(), String> {
        if self.eat(text) {
            return Ok(());
        }
        let found = self.peek().map(str::to_string);
        if text == ";" {
            if let Some(next) = found.as_deref() {
                if matches!(
                    next,
                    "end"
                        | "begin"
                        | "else"
                        | "elsif"
                        | "or"
                        | "do"
                        | "macro"
                        | "procedure"
                        | "process"
                        | "fair"
                        | "define"
                        | "}"
                        | "{"
                ) {
                    return Ok(());
                }
                if matches!(
                    next,
                    "if" | "either"
                        | "while"
                        | "with"
                        | "call"
                        | "return"
                        | "goto"
                        | "print"
                        | "assert"
                        | "skip"
                ) {
                    let (line, col) = self.position_of(self.at);
                    return Err(crate::error::unrecoverable(&format!(
                        "Missing `;' before line {line}, column {col}"
                    )));
                }
            }
        }
        let (line, col) = self.position_of(self.at);
        let found = found.unwrap_or_else(|| "<fim do arquivo>".to_string());
        Err(crate::error::unrecoverable(&format!(
            "Expected \"{text}\" but found \"{found}\"\n    {}",
            crate::error::location(line, col)
        )))
    }

    /// A posição 1-based do token `at` (a do anterior quando `at` já passou do fim).
    pub fn position_of(&self, at: usize) -> (usize, usize) {
        let index = at.min(self.toks.len().saturating_sub(1));
        self.toks
            .get(index)
            .map(|tok| (tok.line, tok.col))
            .unwrap_or((0, 0))
    }

    /// A posição do último token goblado: o que o jar guarda em 'lastTokLine'/'lastTokCol'.
    pub fn last_position(&self) -> (usize, usize) {
        self.position_of(self.at.saturating_sub(1))
    }

    fn is_label(&self) -> bool {
        let Some(tok) = self.toks.get(self.at) else {
            return false;
        };
        if tok.kind != IDENT {
            return false;
        }
        if matches!(
            tok.text.as_str(),
            "while"
                | "if"
                | "assert"
                | "print"
                | "else"
                | "elsif"
                | "either"
                | "or"
                | "end"
                | "with"
                | "when"
                | "await"
                | "skip"
                | "call"
                | "return"
                | "goto"
        ) {
            return false;
        }
        self.toks.get(self.at + 1).map(|tok| tok.text.as_str()) == Some(":")
    }

    fn get_label(&mut self) -> Result<String, String> {
        if !self.is_label() {
            return Ok(String::new());
        }
        let label = self.bump().ok_or_else(|| "rótulo vazio".to_string())?.text;
        self.expect(":")?;
        if self.eat("+") {
            self.plus_labels.push(label.clone());
        } else if self.eat("-") {
            self.minus_labels.push(label.clone());
        }
        self.all_labels.insert(label.clone());
        self.has_label = true;
        Ok(label)
    }

    /// Os tokens de uma expressão, agrupados por linha como o `Tokenize.startNewLine` do jar:
    /// uma linha por `\n` entre os tokens, inclusive as vazias.
    pub fn collect_expr(&mut self, extra_stops: &[&str]) -> Result<Expr, String> {
        let mut collected: Vec<Tok> = Vec::new();
        let mut depth = 0i32;
        let mut in_quantifier = false;
        while let Some(tok) = self.toks.get(self.at).cloned() {
            // 'TokenOut': uma cadeia como ")" ou "end" não termina a expressão nem mexe na
            // profundidade dos parênteses — só um BUILTIN faz isso.
            let string = tok.kind == STRING;
            let comma_in_quantifier = tok.text == "," && in_quantifier && !string;
            if depth == 0
                && !string
                && !comma_in_quantifier
                && (extra_stops.contains(&tok.text.as_str())
                    || EXPR_STOPS.contains(&tok.text.as_str()))
            {
                break;
            }
            if depth == 0 && !string && matches!(tok.text.as_str(), ")" | "]" | "}" | ">>") {
                break;
            }
            if !string {
                match tok.text.as_str() {
                    "(" | "[" | "{" | "<<" => depth += 1,
                    ")" | "]" | "}" | ">>" => depth -= 1,
                    _ => {}
                }
            }
            self.at += 1;
            if matches!(tok.text.as_str(), "\\A" | "\\E" | "\\forall" | "\\exists") {
                in_quantifier = true;
            } else if tok.text == ":" {
                in_quantifier = false;
            }
            collected.push(tok);
        }
        Ok(Expr::new(Self::expr_lines(&collected)))
    }

    /// As linhas do `TLAExpr`: uma por linha do texto entre o primeiro e o último token, com a
    /// coluna que o impressor usa para o espaçamento. O `TLAExpr.normalize` do jar tira de todas
    /// as colunas o menor começo de linha.
    fn expr_lines(tokens: &[Tok]) -> Vec<Vec<Token>> {
        let Some(last) = tokens.last() else {
            return Vec::new();
        };
        let start = tokens[0].line;
        let count = last.line.saturating_sub(start) + 1;
        let mut seen = vec![false; count];
        let mut origin = usize::MAX;
        for tok in tokens {
            let index = tok.line.saturating_sub(start);
            if let Some(flag) = seen.get_mut(index) {
                if !*flag {
                    *flag = true;
                    origin = origin.min(tok.col);
                }
            }
        }
        let origin = if origin == usize::MAX { 0 } else { origin };
        let mut lines: Vec<Vec<Token>> = vec![Vec::new(); count];
        for tok in tokens {
            let index = tok.line.saturating_sub(start);
            let column = tok.col.saturating_sub(origin);
            if let Some(line) = lines.get_mut(index) {
                line.push(Token::new(tok.text.clone(), column, tok.kind));
            }
        }
        lines
    }

    fn parse(&mut self) -> Result<Ast, String> {
        let name = self
            .bump()
            .ok_or_else(|| "falta o nome do algoritmo".to_string())?
            .text;
        if self.eat("{") {
            self.c_syntax = true;
        } else {
            self.p_syntax = true;
        }
        let mut decls = Vec::new();
        if matches!(self.peek(), Some("variable" | "variables")) {
            decls = self.parse_var_decls(false)?;
        }
        let mut defs = Expr::new(Vec::new());
        if self.peek() == Some("define") {
            defs = self.parse_define()?;
        }
        while self.peek() == Some("macro") {
            let mut definition = self.parse_macro()?;
            expand_body(&mut definition.body, &self.macros)?;
            self.macros.push(definition);
        }
        let mut procedures: Vec<RawProcedure> = Vec::new();
        while self.peek() == Some("procedure") {
            let procedure = self.parse_procedure()?;
            procedures.push(procedure);
        }
        for procedure in &procedures {
            self.procedure_vars.push(procedure.name.clone());
            for decl in procedure.params.iter().chain(procedure.decls.iter()) {
                self.procedure_vars.push(decl.var.clone());
            }
        }
        let multiprocess = self.starts_multiprocess();
        if multiprocess {
            let mut procs: Vec<(String, RawProcess)> = Vec::new();
            loop {
                let fairness = if self.eat("fair") {
                    if self.eat("+") {
                        "sf"
                    } else {
                        "wf"
                    }
                } else {
                    "unfair"
                };
                if self.peek() != Some("process") {
                    return Err(format!("esperava 'process', achei '{:?}'", self.peek()));
                }
                let process = self.parse_process()?;
                procs.push((fairness.to_string(), process));
                if !matches!(self.peek(), Some("fair" | "process")) {
                    break;
                }
            }
            if self.p_syntax {
                self.expect("end")?;
                self.expect("algorithm")?;
            } else {
                self.expect("}")?;
            }
            check_duplicates(&self.macros)?;
            let mut out_procs = Vec::new();
            for (fairness, mut process) in procs {
                expand_body(&mut process.body, &self.macros)?;
                add_labels(self, &mut process.body, true, false, &[], &mut Vec::new())?;
                let body = make_labelled(process.body);
                out_procs.push(Process {
                    name: process.name,
                    fairness,
                    minus_labels: process.minus_labels,
                    plus_labels: process.plus_labels,
                    procedures_called: process.calls,
                    eq_or_in: process.eq_or_in,
                    id: process.id,
                    decls: process.decls,
                    body,
                });
            }
            let mut out_prcds = Vec::new();
            for mut procedure in procedures {
                self.current_procedure = Some(procedure.name.clone());
                expand_body(&mut procedure.body, &self.macros)?;
                add_labels(self, &mut procedure.body, true, false, &[], &mut Vec::new())?;
                let body = make_labelled(procedure.body);
                out_prcds.push(Procedure {
                    name: procedure.name,
                    minus_labels: procedure.minus_labels,
                    plus_labels: procedure.plus_labels,
                    procedures_called: procedure.calls,
                    params: procedure.params,
                    decls: procedure.decls,
                    body,
                });
            }
            self.current_procedure = None;

            Ok(Ast {
                kind: "multiprocess".to_string(),
                name,
                decls,
                defs,
                prcds: out_prcds,
                procs: out_procs,
                body: Vec::new(),
            })
        } else {
            if self.peek() == Some("fair") {
                self.eat("fair");
                self.eat("+");
                self.fair = true;
            }
            if self.p_syntax {
                self.expect("begin")?;
            } else {
                self.expect("{")?;
            }
            let mut body = self.parse_stmt_seq()?;
            check_duplicates(&self.macros)?;
            expand_body(&mut body, &self.macros)?;
            if self.c_syntax {
                self.expect("}")?;
                self.expect("}")?;
            } else {
                self.expect("end")?;
                self.expect("algorithm")?;
            }
            if let Some(last) = procedures.last_mut() {
                last.calls = self.procedures_called.clone();
                last.minus_labels = self.minus_labels.clone();
                last.plus_labels = self.plus_labels.clone();
            }
            let mut out_prcds = Vec::new();
            for mut procedure in procedures {
                self.current_procedure = Some(procedure.name.clone());
                expand_body(&mut procedure.body, &self.macros)?;
                add_labels(self, &mut procedure.body, true, false, &[], &mut Vec::new())?;
                let procedure_body = make_labelled(procedure.body);
                out_prcds.push(Procedure {
                    name: procedure.name,
                    minus_labels: procedure.minus_labels,
                    plus_labels: procedure.plus_labels,
                    procedures_called: procedure.calls,
                    params: procedure.params,
                    decls: procedure.decls,
                    body: procedure_body,
                });
            }
            self.current_procedure = None;
            add_labels(self, &mut body, true, false, &[], &mut Vec::new())?;
            let body = make_labelled(body);
            Ok(Ast {
                kind: "uniprocess".to_string(),
                name,
                decls,
                defs,
                prcds: out_prcds,
                procs: Vec::new(),
                body,
            })
        }
    }

    fn starts_multiprocess(&self) -> bool {
        if self.peek() == Some("process") {
            return true;
        }
        self.peek() == Some("fair")
            && (self.peek_at(1) == Some("process")
                || (self.peek_at(1) == Some("+") && self.peek_at(2) == Some("process")))
    }

    /// 'GetStmtSeq': cada unidade pode ter um rótulo; em c-syntax um '{ }' é uma sequência.
    pub fn parse_stmt_seq(&mut self) -> Result<Vec<RawStmt>, String> {
        let mut out = Vec::new();
        loop {
            match self.peek() {
                None => break,
                Some("end" | "else" | "elsif" | "or") if self.p_syntax => break,
                Some("}") if self.c_syntax => break,
                _ => {}
            }
            let label = self.get_label()?;
            if self.c_syntax && self.peek() == Some("{") {
                let mut inner = self.parse_c_block()?;
                if !label.is_empty() {
                    if inner.is_empty() {
                        return Err("bloco rotulado vazio".to_string());
                    }
                    if !inner[0].label.is_empty() {
                        return Err("rotulagem duplicada de comando".to_string());
                    }
                    inner[0].label = label;
                }
                out.extend(inner);
            } else {
                let mut statement = self.parse_stmt()?;
                statement.label = label;
                out.push(statement);
            }
        }
        Ok(out)
    }
}
