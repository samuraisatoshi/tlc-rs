//! `AddSubscriptsToExpr` e `SubExpr` do `PcalTLAGen`: o `[self]` das variáveis locais
//! de processo-conjunto e o `[CHOOSE ...]` das declarações sem inicializador.

use std::collections::BTreeSet;

use crate::ast::{Assign, Clause, Labelled, Stmt};
use crate::expr::Expr;
use crate::token::{Token, ADDED, BUILTIN, IDENT, STRING};

/// O subscrito de um processo: `self` (conjunto) ou o `id` (processo nomeado).
#[derive(Debug, Clone)]
pub struct Subscript {
    /// As variáveis de `psV`: as locais de processo-conjunto.
    names: BTreeSet<String>,
    /// O `self` normalizado (a primeira coluna em 0).
    self_tokens: Vec<Token>,
}

impl Subscript {
    pub fn new(names: BTreeSet<String>, self_expr: &Expr) -> Subscript {
        let self_tokens = self_expr.lines.first().cloned().unwrap_or_default();
        Subscript { names, self_tokens }
    }

    /// O `[self]` como expressão de uma linha, para o `![self]` do `EXCEPT`.
    pub fn bracket(&self) -> Expr {
        let first = self.self_tokens.first().map(|one| one.column).unwrap_or(0);
        let mut line = vec![Token::new("[", 0, BUILTIN)];
        let mut end = 1;
        for one in &self.self_tokens {
            let column = 1 + one.column.saturating_sub(first);
            end = column + one.width();
            line.push(Token::new(one.text.clone(), column, one.kind));
        }
        line.push(Token::new("]", end, BUILTIN));
        Expr::new(vec![line])
    }

    /// `AddSubscriptsToExpr(expr, SubExpr(self), ...)` sem os `'` (esses são do `Changed`).
    pub fn expr(&self, expr: &Expr) -> Expr {
        self.with(expr, &self.bracket())
    }

    /// A mesma substituição com outro subscrito (o `[CHOOSE self \in S : TRUE]`).
    pub fn with(&self, expr: &Expr, sub: &Expr) -> Expr {
        let sub_tokens = sub.lines.first().cloned().unwrap_or_default();
        let mut lines = Vec::with_capacity(expr.lines.len());
        let mut previous: Option<Token> = None;
        for tokens in &expr.lines {
            let mut line = Vec::with_capacity(tokens.len() + sub_tokens.len());
            let mut shift = 0i64;
            for (index, original) in tokens.iter().enumerate() {
                let mut token = original.clone();
                token.column = moved(token.column, shift);
                line.push(token.clone());
                let next = tokens.get(index + 1);
                if self.subscripts(&token, previous.as_ref(), next) {
                    let mut end = token.column + token.width();
                    for one in &sub_tokens {
                        let placed =
                            Token::new(one.text.clone(), token.column + one.column, one.kind);
                        end = placed.column + placed.width();
                        line.push(placed);
                    }
                    shift += end as i64 - (token.column + token.width()) as i64;
                }
                previous = Some(original.clone());
            }
            lines.push(line);
        }
        Expr::new(lines)
    }

    pub fn stmts(&self, stmts: &[Stmt]) -> Vec<Stmt> {
        stmts.iter().map(|stmt| self.stmt(stmt)).collect()
    }

    /// A expressão `[CHOOSE self \in S : TRUE]` da declaração `v \in S` de processo-conjunto.
    pub fn choose(&self, id: &Expr) -> Expr {
        let mut line = vec![
            Token::new("[", 0, BUILTIN),
            Token::new("CHOOSE", 1, BUILTIN),
            Token::new("self", 8, IDENT),
            Token::new("\\in ", 13, BUILTIN),
        ];
        for token in id.lines.first().cloned().unwrap_or_default() {
            line.push(Token::new(token.text, token.column + 18, token.kind));
        }
        let end = line
            .last()
            .map(|token| token.column + token.width())
            .unwrap_or(17);
        line.push(Token::new(":", end + 1, BUILTIN));
        line.push(Token::new("TRUE", end + 3, BUILTIN));
        line.push(Token::new("]", end + 8, BUILTIN));
        Expr::new(vec![line])
    }

    /// Se o token leva `[self]`: o `pc` sintético, as locais de processo-conjunto, e não
    /// um rótulo de record do `findNextInstanceIn`.
    fn subscripts(&self, token: &Token, previous: Option<&Token>, next: Option<&Token>) -> bool {
        let named =
            token.kind == ADDED || (token.kind == IDENT && self.names.contains(&token.text));
        if !named {
            return false;
        }
        if previous.map(|one| one.text == ".").unwrap_or(false) {
            return false;
        }
        let record = previous
            .map(|one| one.text == "[" || one.text == ",")
            .unwrap_or(false)
            && next
                .map(|one| (one.text == ":" || one.text == "|->") && one.kind != STRING)
                .unwrap_or(false);
        !record
    }

    fn stmt(&self, stmt: &Stmt) -> Stmt {
        match stmt {
            Stmt::When { exp } => Stmt::When {
                exp: self.expr(exp),
            },
            Stmt::Print { exp } => Stmt::Print {
                exp: self.expr(exp),
            },
            Stmt::Assert {
                exp,
                line,
                col,
                macro_line,
                macro_col,
            } => Stmt::Assert {
                exp: self.expr(exp),
                line: *line,
                col: *col,
                macro_line: *macro_line,
                macro_col: *macro_col,
            },
            Stmt::Assignment { ass } => Stmt::Assignment {
                ass: ass.iter().map(|one| self.assign(one)).collect(),
            },
            Stmt::If { test, then, els } => Stmt::If {
                test: self.expr(test),
                then: self.stmts(then),
                els: self.stmts(els),
            },
            Stmt::LabelIf {
                test,
                unlab_then,
                lab_then,
                unlab_else,
                lab_else,
            } => Stmt::LabelIf {
                test: self.expr(test),
                unlab_then: self.stmts(unlab_then),
                lab_then: lab_then.iter().map(|one| self.labeled(one)).collect(),
                unlab_else: self.stmts(unlab_else),
                lab_else: lab_else.iter().map(|one| self.labeled(one)).collect(),
            },
            Stmt::While {
                test,
                lab_do,
                unlab_do,
            } => Stmt::While {
                test: self.expr(test),
                lab_do: lab_do.iter().map(|one| self.labeled(one)).collect(),
                unlab_do: self.stmts(unlab_do),
            },
            Stmt::Either { ors } => Stmt::Either {
                ors: ors.iter().map(|clause| self.stmts(clause)).collect(),
            },
            Stmt::LabelEither { clauses } => Stmt::LabelEither {
                clauses: clauses.iter().map(|clause| self.clause(clause)).collect(),
            },
            Stmt::With {
                var,
                eq_or_in,
                exp,
                do_,
            } => Stmt::With {
                var: var.clone(),
                eq_or_in: eq_or_in.clone(),
                exp: self.expr(exp),
                do_: self.stmts(do_),
            },
            Stmt::Call {
                return_to,
                to,
                args,
            } => Stmt::Call {
                return_to: return_to.clone(),
                to: to.clone(),
                args: args.iter().map(|one| self.expr(one)).collect(),
            },
            Stmt::CallReturn { from, to, args } => Stmt::CallReturn {
                from: from.clone(),
                to: to.clone(),
                args: args.iter().map(|one| self.expr(one)).collect(),
            },
            Stmt::CallGoto { after, to, args } => Stmt::CallGoto {
                after: after.clone(),
                to: to.clone(),
                args: args.iter().map(|one| self.expr(one)).collect(),
            },
            other => other.clone(),
        }
    }

    fn labeled(&self, labelled: &Labelled) -> Labelled {
        Labelled {
            label: labelled.label.clone(),
            line: labelled.line,
            col: labelled.col,
            stmts: self.stmts(&labelled.stmts),
        }
    }

    fn clause(&self, clause: &Clause) -> Clause {
        Clause {
            unlab_or: self.stmts(&clause.unlab_or),
            lab_or: clause.lab_or.iter().map(|one| self.labeled(one)).collect(),
        }
    }

    /// O `lhs.sub` e o `rhs` levam o subscrito; o nome da variável, não.
    fn assign(&self, assign: &Assign) -> Assign {
        Assign {
            var: assign.var.clone(),
            sub: self.expr(&assign.sub),
            rhs: self.expr(&assign.rhs),
            line: assign.line,
            col: assign.col,
        }
    }
}

/// A coluna deslocada pelo que já foi substituído (o espaço original é preservado).
fn moved(column: usize, shift: i64) -> usize {
    if shift >= 0 {
        column + shift as usize
    } else {
        column.saturating_sub((-shift) as usize)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::generate::expr::to_lines;

    fn tokens(items: &[(&str, usize, u8)]) -> Vec<Token> {
        items
            .iter()
            .map(|(text, column, kind)| Token::new(*text, *column, *kind))
            .collect()
    }

    fn subscript(names: &[&str]) -> Subscript {
        let names: BTreeSet<String> = names.iter().map(|one| one.to_string()).collect();
        Subscript::new(names, &Expr::new(vec![tokens(&[("self", 0, IDENT)])]))
    }

    #[test]
    fn a_process_set_local_gets_self_and_the_gap_survives() {
        let sub = subscript(&["z"]);
        let expr = Expr::new(vec![tokens(&[
            ("sum", 0, IDENT),
            ("+", 4, BUILTIN),
            ("z", 6, IDENT),
            ("+", 8, BUILTIN),
            ("x", 10, IDENT),
        ])]);
        assert_eq!(to_lines(&sub.expr(&expr), None), vec!["sum + z[self] + x"]);
    }

    #[test]
    fn the_added_pc_token_gets_self_and_a_global_does_not() {
        let sub = subscript(&[]);
        let expr = Expr::new(vec![tokens(&[
            ("pc", 0, ADDED),
            ("=", 3, BUILTIN),
            ("x", 5, IDENT),
        ])]);
        assert_eq!(to_lines(&sub.expr(&expr), None), vec!["pc[self] = x"]);
    }

    #[test]
    fn a_record_field_is_not_subscripted() {
        let sub = subscript(&["z"]);
        let expr = Expr::new(vec![tokens(&[
            ("x", 0, IDENT),
            (".", 1, BUILTIN),
            ("z", 2, IDENT),
        ])]);
        assert_eq!(to_lines(&sub.expr(&expr), None), vec!["x.z"]);
    }
}
