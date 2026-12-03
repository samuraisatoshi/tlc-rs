//! `either` e `with`: os dois construtos com ramo que trocam o prefixo do ramo.

use crate::ast::Stmt;

use super::changed::Changed;
use super::expr::{add_expr, spaces};
use super::stmt::{gen_stmt, Scope};
use super::writer::Writer;
use super::GenerateError;

/// `GenEither`: um `\\/` por cláusula, cada uma com o seu `UNCHANGED`.
pub(super) fn gen_either(
    w: &mut Writer,
    ors: &[Vec<Stmt>],
    changed: &mut Changed,
    prefix: &str,
    scope: &Scope<'_>,
) -> Result<(), GenerateError> {
    let prefix_indent = prefix.len();
    let here = prefix_indent + "\\/ ".len();
    let mut all = changed.clone();
    let mut clauses: Vec<(Vec<String>, Changed)> = Vec::new();
    for (index, clause) in ors.iter().enumerate() {
        let mut own = changed.clone();
        let mut sub = Writer::new();
        let mut first = true;
        let first_prefix = if index == 0 {
            format!("{prefix}\\/ /\\ ")
        } else {
            format!("{}\\/ /\\ ", spaces(prefix_indent))
        };
        for stmt in clause {
            let branch = if first {
                first_prefix.clone()
            } else {
                format!("{}/\\ ", spaces(here))
            };
            gen_stmt(
                &mut sub,
                stmt,
                &mut own,
                &branch,
                here + "\\/ ".len(),
                scope,
            )?;
            first = false;
        }
        all.merge(&own);
        clauses.push((sub.take(), own));
    }
    for (lines, own) in clauses {
        w.push_lines(&lines);
        let count = own.num_unchanged_since(&all);
        if count == 0 {
            continue;
        }
        let list = own.unchanged_since(&all);
        let line = if count > 1 {
            format!("{}/\\ UNCHANGED <<{list}>>", spaces(here))
        } else if list.len() > 5 {
            format!("{}/\\ UNCHANGED {list}", spaces(here))
        } else {
            format!("{}/\\ {list}' = {list}", spaces(here))
        };
        w.push_lines(&[line]);
    }
    changed.merge(&all);
    Ok(())
}

/// As partes de um `with` que o gerador precisa.
pub(super) struct WithParts<'a> {
    pub var: &'a str,
    pub eq_or_in: &'a str,
    pub exp: &'a crate::expr::Expr,
    pub do_: &'a [Stmt],
}

/// `GenWith`: `LET v == exp IN` quando o `with` é `=`, `\E v \in exp :` quando é `\in`.
pub(super) fn gen_with(
    w: &mut Writer,
    parts: WithParts<'_>,
    changed: &mut Changed,
    prefix: &str,
    col: usize,
    scope: &Scope<'_>,
) -> Result<(), GenerateError> {
    let WithParts {
        var,
        eq_or_in,
        exp,
        do_,
    } = parts;
    let is_eq = eq_or_in == "=";
    if is_eq {
        w.token(prefix);
        w.token(&format!("LET {var} == "));
        add_expr(w, exp, Some(changed));
        w.token(" IN");
        w.end();
    } else {
        w.token(prefix);
        w.token(&format!("\\E {var} \\in "));
        add_expr(w, exp, Some(changed));
        w.token(":");
        w.end();
    }
    let multiple = do_.len() > 1;
    let mut branch = spaces(col + 2);
    if multiple {
        branch.push_str("/\\ ");
    }
    for stmt in do_ {
        let stmt_col = branch.chars().count();
        gen_stmt(w, stmt, changed, &branch, stmt_col, scope)?;
        branch = format!("{}/\\ ", spaces(col + 2));
    }
    Ok(())
}
