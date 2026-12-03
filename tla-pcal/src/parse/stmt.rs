//! Comandos do PlusCal, a passada de rótulos e a conversão para o AST final.
//!
//! Porte de 'ParseAlgorithm.GetStmt', 'AddLabelsToStmtSeq', 'MakeLabeledStmtSeq' e
//! 'CheckLabeledStmtSeq': o jar só rotula o que precisa, agrupa os comandos sem rótulo no
//! rótulo anterior e troca 'LabelIf'/'LabelEither' por 'If'/'Either' quando não há rótulo dentro.

use crate::ast::Assign;
use crate::expr::Expr;

use super::Parser;
use crate::parse::CallSite;

pub(crate) struct RawStmt {
    pub(crate) label: String,
    pub(crate) kind: RawKind,
    /// Posição 1-based do primeiro token do comando, o que o jar guarda em `AST.line`/`AST.col`.
    pub(crate) line: usize,
    pub(crate) col: usize,
    /// A chamada de macro que trouxe o comando, quando ele veio de uma expansão.
    pub(crate) macro_site: Option<(usize, usize)>,
}

impl RawStmt {
    pub(crate) fn new(kind: RawKind, at: (usize, usize)) -> RawStmt {
        RawStmt {
            label: String::new(),
            kind,
            line: at.0,
            col: at.1,
            macro_site: None,
        }
    }
}

pub(crate) enum RawKind {
    Assignment(Vec<Assign>),
    If {
        test: Expr,
        then: Vec<RawStmt>,
        els: Vec<RawStmt>,
    },
    Either {
        clauses: Vec<Vec<RawStmt>>,
    },
    While {
        test: Expr,
        body: Vec<RawStmt>,
    },
    With {
        var: String,
        eq_or_in: String,
        exp: Expr,
        body: Vec<RawStmt>,
    },
    When(Expr),
    Print(Expr),
    Assert(Expr),
    Skip,
    Call {
        return_to: String,
        to: String,
        args: Vec<Expr>,
    },
    CallReturn {
        from: String,
        to: String,
        args: Vec<Expr>,
    },
    CallGoto {
        after: String,
        to: String,
        args: Vec<Expr>,
    },
    Return {
        from: String,
    },
    Goto {
        to: String,
    },
    /// Chamada de macro: 'Nome(args) ;', expandida antes da passada de rótulos.
    MacroCall {
        name: String,
        args: Vec<Expr>,
    },
}

impl Parser {
    pub fn parse_stmt(&mut self) -> Result<RawStmt, String> {
        let macro_call = self.macro_call_next();
        let at = self.at;
        let (kind, position) = match self.peek() {
            Some("if") => self.parse_if(0)?,
            Some("either") => self.parse_either()?,
            Some("with") => self.parse_with(0)?,
            Some("when") => {
                self.at += 1;
                let exp = self.collect_expr(&[])?;
                self.expect(";")?;
                (RawKind::When(exp), self.position_of(at))
            }
            Some("await") => {
                self.at += 1;
                let exp = self.collect_expr(&[])?;
                self.expect(";")?;
                (RawKind::When(exp), self.position_of(at))
            }
            Some("print") => {
                self.at += 1;
                let exp = self.collect_expr(&[])?;
                self.expect(";")?;
                (RawKind::Print(exp), self.position_of(at))
            }
            Some("assert") => {
                self.at += 1;
                let exp = self.collect_expr(&[])?;
                self.expect(";")?;
                (RawKind::Assert(exp), self.position_of(at))
            }
            Some("skip") => {
                self.at += 1;
                self.expect(";")?;
                (RawKind::Skip, self.position_of(at))
            }
            Some("call") => self.parse_call()?,
            Some("return") => {
                self.at += 1;
                // 'GetReturn': o jar grava o Java 'null' do 'currentProcedure' como a cadeia
                // "null" — é o que sai de um 'return' escrito dentro de uma macro.
                let from = self
                    .current_procedure
                    .clone()
                    .unwrap_or_else(|| "null".to_string());
                self.expect(";")?;
                (RawKind::Return { from }, self.position_of(at))
            }
            Some("goto") => {
                self.at += 1;
                let to = self
                    .bump()
                    .ok_or_else(|| "goto sem destino".to_string())?
                    .text;
                self.expect(";")?;
                (RawKind::Goto { to }, self.position_of(at))
            }
            Some("while") => self.parse_while()?,
            None => return Err("fim inesperado do algoritmo".to_string()),
            Some(_) if macro_call => self.parse_macro_call()?,
            Some(_) => self.parse_assign()?,
        };
        Ok(RawStmt::new(kind, position))
    }

    fn parse_if(&mut self, depth: usize) -> Result<(RawKind, (usize, usize)), String> {
        let at = self.at;
        if depth == 0 {
            self.expect("if")?;
        } else {
            self.expect("elsif")?;
        }
        if self.c_syntax {
            self.eat("(");
        }
        let test = self.collect_expr(&["then"])?;
        if self.c_syntax {
            self.eat(")");
        }
        let then = if self.p_syntax {
            self.expect("then")?;
            self.parse_stmt_seq()?
        } else {
            self.parse_c_stmt()?
        };
        let els = if self.p_syntax {
            let els = if self.eat("else") {
                self.parse_stmt_seq()?
            } else if self.peek() == Some("elsif") {
                let inner = self.parse_if(depth + 1)?;
                vec![RawStmt::new(inner.0, inner.1)]
            } else {
                Vec::new()
            };
            if depth == 0 {
                self.expect("end")?;
                self.expect("if")?;
                self.expect(";")?;
            }
            els
        } else if self.eat("else") {
            self.parse_c_stmt()?
        } else {
            Vec::new()
        };
        Ok((RawKind::If { test, then, els }, self.position_of(at)))
    }

    fn parse_while(&mut self) -> Result<(RawKind, (usize, usize)), String> {
        let at = self.at;
        self.expect("while")?;
        if self.c_syntax {
            self.eat("(");
        }
        let test = self.collect_expr(&["do"])?;
        if self.c_syntax {
            self.eat(")");
        }
        let body = if self.p_syntax {
            self.expect("do")?;
            let body = self.parse_stmt_seq()?;
            self.expect("end")?;
            self.expect("while")?;
            self.expect(";")?;
            body
        } else {
            self.parse_c_stmt()?
        };
        if body.is_empty() {
            let (line, col) = self.last_position();
            return Err(crate::error::parsing_error(
                "Missing body of while statement at",
                line,
                col,
            ));
        }
        Ok((RawKind::While { test, body }, self.position_of(at)))
    }

    fn parse_either(&mut self) -> Result<(RawKind, (usize, usize)), String> {
        let at = self.at;
        self.expect("either")?;
        let mut clauses = Vec::new();
        let mut has_or = false;
        loop {
            let clause = if self.p_syntax {
                self.parse_stmt_seq()?
            } else {
                self.parse_c_stmt()?
            };
            if clause.is_empty() {
                return Err("'either' com cláusula 'or' vazia".to_string());
            }
            clauses.push(clause);
            if self.eat("or") {
                has_or = true;
            } else {
                break;
            }
        }
        if self.p_syntax {
            self.expect("end")?;
            self.eat("either");
            self.expect(";")?;
        }
        if !has_or {
            return Err("'either' sem 'or'".to_string());
        }
        Ok((RawKind::Either { clauses }, self.position_of(at)))
    }

    fn parse_with(&mut self, depth: usize) -> Result<(RawKind, (usize, usize)), String> {
        let at = self.at;
        if depth == 0 {
            self.expect("with")?;
            if self.c_syntax {
                self.eat("(");
            }
        }
        let var = self
            .bump()
            .ok_or_else(|| "with sem variável".to_string())?
            .text;
        let eq_or_in = if self.eat("=") {
            "=".to_string()
        } else if self.eat("\\in") {
            "\\in".to_string()
        } else {
            return Err(format!(
                "esperava '=' ou '\\\\in', achei '{:?}'",
                self.peek()
            ));
        };
        let exp = self.collect_expr(&[])?;
        if (self.p_syntax || self.peek() != Some(")")) && matches!(self.peek(), Some("," | ";")) {
            self.at += 1;
        }
        if self.p_syntax && self.peek() == Some("do") {
            self.expect("do")?;
            let body = self.parse_stmt_seq()?;
            self.expect("end")?;
            self.expect("with")?;
            self.expect(";")?;
            let position = self.position_of(at);
            if body.is_empty() {
                return Err(crate::error::error_at(
                    "Missing body of with statement",
                    position.0,
                    position.1,
                ));
            }
            Ok((
                RawKind::With {
                    var,
                    eq_or_in,
                    exp,
                    body,
                },
                position,
            ))
        } else if self.c_syntax && self.peek() == Some(")") {
            self.expect(")")?;
            let body = self.parse_c_stmt()?;
            let position = self.position_of(at);
            if body.is_empty() {
                return Err(crate::error::error_at(
                    "Missing body of with statement",
                    position.0,
                    position.1,
                ));
            }
            Ok((
                RawKind::With {
                    var,
                    eq_or_in,
                    exp,
                    body,
                },
                position,
            ))
        } else {
            let inner = self.parse_with(depth + 1)?;
            Ok((
                RawKind::With {
                    var,
                    eq_or_in,
                    exp,
                    body: vec![RawStmt::new(inner.0, inner.1)],
                },
                self.position_of(at),
            ))
        }
    }

    fn parse_call(&mut self) -> Result<(RawKind, (usize, usize)), String> {
        let at = self.at;
        let position = self.position_of(at);
        self.expect("call")?;
        let to = self
            .bump()
            .ok_or_else(|| "call sem procedimento".to_string())?
            .text;
        self.calls.push(CallSite {
            to: to.clone(),
            line: position.0,
            col: position.1,
        });
        self.expect("(")?;
        let mut args = Vec::new();
        if self.peek() != Some(")") {
            loop {
                let arg = self.collect_expr(&[])?;
                if arg.lines.iter().all(|line| line.is_empty()) {
                    return Err("argumento vazio em call".to_string());
                }
                args.push(arg);
                if self.eat(",") {
                    continue;
                }
                break;
            }
        }
        self.expect(")")?;
        self.expect(";")?;
        if !self.procedures_called.contains(&to) {
            self.procedures_called.push(to.clone());
        }
        if self.peek() == Some("return") {
            self.at += 1;
            self.expect(";")?;
            Ok((
                RawKind::CallReturn {
                    from: self
                        .current_procedure
                        .clone()
                        .unwrap_or_else(|| "null".to_string()),
                    to,
                    args,
                },
                position,
            ))
        } else if self.peek() == Some("goto") {
            self.at += 1;
            let after = self
                .bump()
                .ok_or_else(|| "call goto sem destino".to_string())?
                .text;
            self.expect(";")?;
            Ok((RawKind::CallGoto { after, to, args }, position))
        } else {
            Ok((
                RawKind::Call {
                    return_to: String::new(),
                    to,
                    args,
                },
                position,
            ))
        }
    }

    /// 'PeekPastAlgToken(1).charAt(0) == '('': o próximo token não-espaço é '('.
    fn macro_call_next(&self) -> bool {
        self.peek_at(1) == Some("(")
    }

    /// 'GetMacroCall': 'Nome(args) ;', com argumento vazio recusado como no jar.
    fn parse_macro_call(&mut self) -> Result<(RawKind, (usize, usize)), String> {
        let at = self.at;
        let name = self
            .bump()
            .ok_or_else(|| "chamada de macro sem nome".to_string())?
            .text;
        self.expect("(")?;
        let mut args = Vec::new();
        if self.peek() != Some(")") {
            loop {
                let arg = self.collect_expr(&[])?;
                if arg.lines.iter().all(|line| line.is_empty()) {
                    return Err(format!("argumento vazio na chamada da macro '{name}'"));
                }
                args.push(arg);
                if self.eat(",") {
                    continue;
                }
                break;
            }
        }
        self.expect(")")?;
        self.expect(";")?;
        Ok((RawKind::MacroCall { name, args }, self.position_of(at)))
    }

    fn parse_assign(&mut self) -> Result<(RawKind, (usize, usize)), String> {
        let at = self.at;
        let mut ass = Vec::new();
        loop {
            // O jar grava em `SingleAssign` a posição do último token lido (o `||` da união ou o
            // que veio antes do primeiro nome), e é essa posição que o erro de GenAssign imprime.
            let (line, col) = self.last_position();
            let var = self
                .bump()
                .ok_or_else(|| "atribuição sem variável".to_string())?
                .text;
            let sub = self.collect_expr(&[":="])?;
            self.expect(":=")?;
            let rhs = self.collect_expr(&[])?;
            ass.push(Assign {
                var,
                sub,
                rhs,
                line,
                col,
            });
            if !self.eat("||") {
                break;
            }
        }
        self.expect(";")?;
        Ok((RawKind::Assignment(ass), self.position_of(at)))
    }
}
