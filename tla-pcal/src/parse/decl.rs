//! Declarações do algoritmo: variáveis, 'define', procedimentos, processos e os blocos c-syntax.
//!
//! Porte de 'GetVarDecls', 'GetPVarDecls', 'GetProcedure', 'GetProcess', 'GetMacro', 'GetCBlock'
//! e 'GetCStmt' do jar. O corpo fica cru; a passada de rótulos roda depois de todo o algoritmo.

use crate::ast::Decl;
use crate::expr::Expr;
use crate::token::{Token, IDENT};

use super::macros::RawMacro;
use super::stmt::RawStmt;
use super::Parser;

pub(super) struct RawProcedure {
    pub(super) name: String,
    pub(super) calls: Vec<String>,
    pub(super) minus_labels: Vec<String>,
    pub(super) plus_labels: Vec<String>,
    pub(super) params: Vec<Decl>,
    pub(super) decls: Vec<Decl>,
    pub(super) body: Vec<RawStmt>,
}

pub(super) struct RawProcess {
    pub(super) name: String,
    pub(super) calls: Vec<String>,
    pub(super) minus_labels: Vec<String>,
    pub(super) plus_labels: Vec<String>,
    pub(super) eq_or_in: String,
    pub(super) id: Expr,
    pub(super) decls: Vec<Decl>,
    pub(super) body: Vec<RawStmt>,
}

impl Parser {
    /// As declarações 'variable'/'variables'; sem inicializador vira 'defaultInitValue'.
    pub(super) fn parse_var_decls(&mut self, inside: bool) -> Result<Vec<Decl>, String> {
        if !(self.eat("variables") || self.eat("variable")) {
            return Ok(Vec::new());
        }
        let mut decls = Vec::new();
        loop {
            let stop = if inside {
                matches!(self.peek(), Some("begin" | "{"))
            } else {
                matches!(
                    self.peek(),
                    Some("begin" | "{" | "procedure" | "process" | "fair" | "define" | "macro")
                )
            };
            if stop || self.peek().is_none() {
                break;
            }
            decls.push(self.parse_var_decl()?);
            if matches!(self.peek(), Some("," | ";")) {
                self.at += 1;
            }
        }
        Ok(decls)
    }

    fn parse_var_decl(&mut self) -> Result<Decl, String> {
        let token = self
            .bump()
            .ok_or_else(|| "declaração sem nome".to_string())?;
        let (var, line, col) = (token.text, token.line, token.col);
        let (eq_or_in, val) = match self.peek() {
            Some("=") | Some("\\in") => {
                let eq = self.bump().expect("operador").text;
                (eq, self.collect_expr(&[])?)
            }
            _ => ("=".to_string(), default_value()),
        };
        Ok(Decl {
            var,
            eq_or_in,
            val,
            line,
            col,
        })
    }

    pub(super) fn parse_define(&mut self) -> Result<Expr, String> {
        self.expect("define")?;
        if self.c_syntax {
            self.expect("{")?;
        }
        let defs = self.collect_expr(&["end", "}"])?;
        if self.c_syntax {
            self.expect("}")?;
        } else {
            self.expect("end")?;
            self.expect("define")?;
        }
        self.expect(";")?;
        Ok(defs)
    }

    /// 'GetMacro': 'macro Nome(params) begin corpo end macro', com o ';' final opcional.
    pub(super) fn parse_macro(&mut self) -> Result<RawMacro, String> {
        self.expect("macro")?;
        let name = self
            .bump()
            .ok_or_else(|| "macro sem nome".to_string())?
            .text;
        self.eat("(");
        let mut params = Vec::new();
        while self.peek().is_some() && self.peek() != Some(")") {
            if !params.is_empty() {
                self.eat(",");
            }
            params.push(
                self.bump()
                    .ok_or_else(|| "parâmetro de macro sem nome".to_string())?
                    .text,
            );
        }
        self.expect(")")?;
        if self.p_syntax {
            self.expect("begin")?;
        } else {
            self.expect("{")?;
        }
        let body = self.parse_stmt_seq()?;
        if self.p_syntax {
            self.expect("end")?;
            self.expect("macro")?;
        } else {
            self.expect("}")?;
        }
        self.eat(";");
        Ok(RawMacro { name, params, body })
    }

    pub(super) fn parse_procedure(&mut self) -> Result<RawProcedure, String> {
        self.expect("procedure")?;
        let name = self
            .bump()
            .ok_or_else(|| "procedimento sem nome".to_string())?
            .text;
        self.current_procedure = Some(name.clone());
        self.expect("(")?;
        let mut params = Vec::new();
        while self.peek() != Some(")") {
            let token = self
                .bump()
                .ok_or_else(|| "parâmetro sem nome".to_string())?;
            let (var, line, col) = (token.text, token.line, token.col);
            let (eq_or_in, val) = if self.eat("=") {
                ("=".to_string(), self.collect_expr(&[])?)
            } else {
                ("=".to_string(), default_value())
            };
            params.push(Decl {
                var,
                eq_or_in,
                val,
                line,
                col,
            });
            if !self.eat(",") {
                break;
            }
        }
        self.expect(")")?;
        let decls = if matches!(self.peek(), Some("begin" | "{")) {
            Vec::new()
        } else {
            self.parse_var_decls(true)?
        };
        self.procedures_called.clear();
        self.plus_labels.clear();
        self.minus_labels.clear();
        if self.p_syntax {
            self.expect("begin")?;
        } else {
            self.expect("{")?;
        }
        let body = self.parse_stmt_seq()?;
        if self.p_syntax {
            self.expect("end")?;
            self.expect("procedure")?;
        } else {
            self.expect("}")?;
        }
        // `GetProcedure`: o ';' final é goblado só quando está lá (`if peek == ";"`).
        self.eat(";");
        self.current_procedure = None;
        let calls = self.procedures_called.clone();
        let minus_labels = self.minus_labels.clone();
        let plus_labels = self.plus_labels.clone();
        Ok(RawProcedure {
            name,
            calls,
            minus_labels,
            plus_labels,
            params,
            decls,
            body,
        })
    }

    pub(super) fn parse_process(&mut self) -> Result<RawProcess, String> {
        self.expect("process")?;
        self.current_procedure = None;
        if self.c_syntax {
            self.expect("(")?;
        }
        let name = self
            .bump()
            .ok_or_else(|| "processo sem nome".to_string())?
            .text;
        let eq_or_in = self.gobble_equal_or_if()?;
        let id = self.collect_expr(&[])?;
        if self.c_syntax {
            self.expect(")")?;
        }
        let decls = if matches!(self.peek(), Some("begin" | "{")) {
            Vec::new()
        } else {
            self.parse_var_decls(true)?
        };
        self.procedures_called.clear();
        self.plus_labels.clear();
        self.minus_labels.clear();
        if self.p_syntax {
            self.expect("begin")?;
        } else {
            self.expect("{")?;
        }
        let body = self.parse_stmt_seq()?;
        if self.p_syntax {
            self.expect("end")?;
            self.expect("process")?;
        } else {
            self.expect("}")?;
        }
        // `GetProcess`: o ';' final é goblado só quando está lá (`if peek == ";"`).
        self.eat(";");
        let calls = self.procedures_called.clone();
        let minus_labels = self.minus_labels.clone();
        let plus_labels = self.plus_labels.clone();
        Ok(RawProcess {
            name,
            calls,
            minus_labels,
            plus_labels,
            eq_or_in,
            id,
            decls,
            body,
        })
    }
    /// 'GobbleEqualOrIf': '=' devolve "=", '\in' devolve "\in"; outro token é o erro do jar,
    /// na posição do token achado (o 'lastTok' que 'ParsingError' imprime).
    fn gobble_equal_or_if(&mut self) -> Result<String, String> {
        let tok = self.peek().map(str::to_string).unwrap_or_default();
        if tok == "=" || tok == "\\in" {
            self.at += 1;
            return Ok(tok);
        }
        let (line, col) = self.position_of(self.at);
        Err(crate::error::parsing_error(
            &format!("Expected \"=\" or \"\\in\"  but found \"{tok}\""),
            line,
            col,
        ))
    }

    pub(super) fn parse_c_block(&mut self) -> Result<Vec<RawStmt>, String> {
        self.expect("{")?;
        let block = self.parse_stmt_seq()?;
        self.expect("}")?;
        self.eat(";");
        Ok(block)
    }

    /// 'GetCStmt': um comando c-syntax, que pode ser um bloco com rótulo.
    pub(super) fn parse_c_stmt(&mut self) -> Result<Vec<RawStmt>, String> {
        let label = self.get_label()?;
        if self.peek() == Some("{") {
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
            Ok(inner)
        } else {
            let mut statement = self.parse_stmt()?;
            statement.label = label;
            Ok(vec![statement])
        }
    }
}

fn default_value() -> Expr {
    let token = Token::new("defaultInitValue", 0, IDENT);
    Expr::new(vec![vec![token]])
}
