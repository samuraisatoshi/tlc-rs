//! `GenLabeledStmt`/`GenStmt` do `PcalTLAGen`: a ação de um rótulo e os comandos dela.

use crate::ast::{Assign, Stmt};
use crate::expr::Expr;

use super::body::WRAP;
use super::branch::{gen_either, gen_with, WithParts};
use super::changed::Changed;
use super::expr::{add_expr, needs_parentheses, spaces, to_lines};
use super::writer::Writer;
use super::GenerateError;

/// Uma ação do algoritmo explodido: o rótulo e os comandos do passo.
pub struct Action {
    pub label: String,
    pub stmts: Vec<Stmt>,
}

/// O que o `GenLabeledStmt`/`GenAssign` do jar precisa saber do algoritmo.
pub(super) struct Scope<'a> {
    /// `psV`: as locais de processo-conjunto, que levam `![self]` na atribuição.
    pub set_vars: &'a [String],
    /// `pcV`: parâmetros e locais de procedimento, que também levam `[self]`.
    pub proc_vars: &'a [String],
    /// `Self(context)`: `None` no uniprocesso.
    pub self_expr: Option<&'a Expr>,
}

impl Scope<'_> {
    /// O escopo do algoritmo uniprocesso: nenhuma variável indexada.
    pub(super) fn single() -> Scope<'static> {
        Scope {
            set_vars: &[],
            proc_vars: &[],
            self_expr: None,
        }
    }
}

/// `GenLabeledStmt`: a ação do rótulo, com o `UNCHANGED` do fim. Um rótulo com um único
/// comando e nenhum `UNCHANGED` perde o `/\` do começo (e três colunas nas linhas seguintes).
pub(super) fn gen_action(
    out: &mut Writer,
    action: &Action,
    vars: &[String],
    head: &str,
    scope: &Scope<'_>,
) -> Result<(), GenerateError> {
    let mut own = Writer::new();
    let w = &mut own;
    let mut changed = Changed::new(vars.to_vec());
    let mut prefix = format!("{head} == /\\ ");
    let col = prefix.len();
    let indent = col - "/\\ ".len();
    for stmt in &action.stmts {
        gen_stmt(w, stmt, &mut changed, &prefix, col, scope)?;
        prefix = format!("{}/\\ ", spaces(indent));
    }
    let budget = WRAP.saturating_sub(indent + "/\\ UNCHANGED << ".len());
    let count = changed.num_unchanged();
    if count == 1 {
        let only = changed.unchanged();
        w.token(&prefix);
        if only.len() > 5 {
            w.token(&format!("UNCHANGED {only}"));
        } else {
            w.token(&format!("{only}' = {only}"));
        }
        w.end();
    } else if count > 1 {
        let unchanged = changed.unchanged_lines(budget);
        w.token(&prefix);
        w.token("UNCHANGED << ");
        let indent = w.next_len();
        w.token(&unchanged[0]);
        for line in &unchanged[1..] {
            w.end();
            w.token(&spaces(indent));
            w.token(line);
        }
        w.token(" >>");
        w.end();
    }
    w.line("");
    let mut lines = own.take();
    if count == 0 && action.stmts.len() == 1 {
        trim_single_conjunct(&mut lines, col);
    }
    out.push_lines(&lines);
    Ok(())
}

/// O `/\ ` do começo da primeira linha e três colunas das demais, como o `GenLabeledStmt` faz
/// quando o rótulo tem um comando só e não sobra `UNCHANGED`.
fn trim_single_conjunct(lines: &mut [String], col_after_and: usize) {
    for (index, line) in lines.iter_mut().enumerate() {
        if index == 0 {
            let characters: Vec<char> = line.chars().collect();
            if characters.len() >= col_after_and {
                let start = col_after_and - "/\\ ".len();
                *line = characters[..start]
                    .iter()
                    .chain(characters[col_after_and..].iter())
                    .collect();
            }
        } else if line.chars().count() > 3 {
            *line = line.chars().skip(3).collect();
        }
    }
}

/// `GenStmt`.
pub(super) fn gen_stmt(
    w: &mut Writer,
    stmt: &Stmt,
    changed: &mut Changed,
    prefix: &str,
    col: usize,
    scope: &Scope<'_>,
) -> Result<(), GenerateError> {
    match stmt {
        Stmt::When { exp } => {
            w.token(prefix);
            add_expr(w, exp, Some(changed));
            w.end();
            Ok(())
        }
        Stmt::Assignment { ass } => gen_assign(w, ass, changed, prefix, col, scope),
        Stmt::If { test, then, els } => gen_if(w, test, then, els, changed, prefix, scope),
        Stmt::Assert {
            exp,
            line,
            col,
            macro_line,
            macro_col,
        } => {
            gen_assert(
                w,
                exp,
                &location(*line, *col, *macro_line, *macro_col),
                changed,
                prefix,
            );
            Ok(())
        }
        Stmt::Print { exp } => {
            w.token(prefix);
            w.token("PrintT(");
            add_expr(w, exp, Some(changed));
            w.token(")");
            w.end();
            Ok(())
        }
        Stmt::Either { ors } => gen_either(w, ors, changed, prefix, scope),
        Stmt::With {
            var,
            eq_or_in,
            exp,
            do_,
        } => gen_with(
            w,
            WithParts {
                var,
                eq_or_in,
                exp,
                do_,
            },
            changed,
            prefix,
            col,
            scope,
        ),
        Stmt::Skip => {
            w.token(prefix);
            w.token("TRUE");
            w.end();
            Ok(())
        }
        other => Err(GenerateError::Unsupported(uncovered(other))),
    }
}

/// O nome do construto que o gerador ainda não cobre.
fn uncovered(stmt: &Stmt) -> &'static str {
    match stmt {
        Stmt::Either { .. } | Stmt::LabelEither { .. } => "either",
        Stmt::With { .. } => "with",
        Stmt::Call { .. } | Stmt::CallReturn { .. } | Stmt::CallGoto { .. } => "call",
        Stmt::Return { .. } => "return",
        Stmt::Goto { .. } => "goto",
        Stmt::LabelIf { .. } => "if rotulado",
        _ => "construto",
    }
}

/// `GenAssign`: uma linha por variável, `/` entre elas, e o lado direito com os `'`.
fn gen_assign(
    w: &mut Writer,
    ass: &[Assign],
    changed: &mut Changed,
    prefix: &str,
    col: usize,
    scope: &Scope<'_>,
) -> Result<(), GenerateError> {
    let mut order: Vec<&Assign> = ass.iter().collect();
    order.sort_by(|a, b| a.var.cmp(&b.var));
    let multiple = order.iter().any(|one| one.var != order[0].var);
    let snapshot = changed.clone();
    let mut first = true;
    let mut first_group = true;
    let mut index = 0;
    while index < order.len() {
        let mut last = index;
        while last + 1 < order.len() && order[last + 1].var == order[index].var {
            last += 1;
        }
        for one in &order[index..=last] {
            // Só o nó que veio do texto tem posição. O port cria `pc := ...` por conta própria e o
            // jar não o acusa: com `omitPC` o `CopyAndExplodeLastStmt` zera o `needsGoto`.
            // O `needs_pc` do port é mais raso que o `checkBody` e cria esse nó onde o jar não cria
            // (lacuna registrada na nota do CD-TLARS-080); reportá-lo daria mensagem que o jar não dá.
            if one.line != 0 && !changed.vars().contains(&one.var) {
                return Err(GenerateError::UndeclaredAssignment {
                    var: one.var.clone(),
                    line: one.line,
                    col: one.col,
                });
            }
        }
        if first {
            w.token(prefix);
            if multiple {
                w.token("/\\ ");
            }
            first = false;
        } else {
            w.end();
            w.token(&spaces(col));
            w.token("/\\ ");
        }
        if last > index {
            gen_except_group(
                w,
                &order[index..=last],
                &snapshot,
                first_group,
                multiple,
                prefix.len(),
                scope,
            )?;
        } else {
            gen_single_assign(w, order[index], &snapshot, scope)?;
        }
        changed.set(&order[index].var);
        first_group = false;
        index = last + 1;
    }
    w.end();
    Ok(())
}

/// Uma atribuição só: com `![self]` no processo, com subscrito explícito, ou lisa.
fn gen_single_assign(
    w: &mut Writer,
    one: &Assign,
    changed: &Changed,
    scope: &Scope<'_>,
) -> Result<(), GenerateError> {
    let subscripted = scope
        .self_expr
        .map(|_| {
            one.var == "pc"
                || one.var == "stack"
                || scope.set_vars.contains(&one.var)
                || scope.proc_vars.contains(&one.var)
        })
        .unwrap_or(false);
    if subscripted {
        let self_expr = scope.self_expr.expect("escopo de processo");
        w.token(&format!("{}' = [{} EXCEPT ![", one.var, one.var));
        add_expr(w, self_expr, None);
        w.token("]");
        if !one.sub.lines.is_empty() {
            add_expr(w, &one.sub, Some(changed));
        }
        w.token(" = ");
        add_expr(w, &one.rhs, Some(changed));
        w.token("]");
        return Ok(());
    }
    if !one.sub.lines.is_empty() {
        w.token(&format!("{}' = [{} EXCEPT !", one.var, one.var));
        add_expr(w, &one.sub, Some(changed));
        w.token(" = ");
        add_expr(w, &one.rhs, Some(changed));
        w.token("]");
        return Ok(());
    }
    w.token(&format!("{}' = ", one.var));
    let parens = needs_parentheses(&to_lines(&one.rhs, Some(changed)));
    if parens {
        w.token("(");
    }
    add_expr(w, &one.rhs, Some(changed));
    if parens {
        w.token(")");
    }
    Ok(())
}

/// Várias atribuições à mesma variável: um `EXCEPT` com um `!` por atribuição.
fn gen_except_group(
    w: &mut Writer,
    group: &[&Assign],
    changed: &Changed,
    first_group: bool,
    multiple: bool,
    prefix_len: usize,
    scope: &Scope<'_>,
) -> Result<(), GenerateError> {
    let var = &group[0].var;
    let subscripted = scope.self_expr.is_some()
        && (scope.set_vars.contains(var) || scope.proc_vars.contains(var));
    let head = format!("{var}' = [{var} EXCEPT ");
    w.token(&head);
    let mut column = head.len();
    if multiple {
        column += "/\\ ".len();
    }
    if first_group {
        column += prefix_len;
    }
    for (position, one) in group.iter().enumerate() {
        w.token("!");
        if subscripted {
            let self_expr = scope.self_expr.expect("escopo de processo");
            w.token("[");
            add_expr(w, self_expr, None);
            w.token("]");
        }
        add_expr(w, &one.sub, Some(changed));
        w.token(" = ");
        add_expr(w, &one.rhs, Some(changed));
        w.token(if position + 1 == group.len() {
            "]"
        } else {
            ","
        });
        if position + 1 < group.len() {
            w.end();
            w.token(&spaces(column));
        }
    }
    Ok(())
}

/// `GenIf`: os dois ramos vão para escritores próprios porque o `UNCHANGED` do `THEN` só pode
/// ser calculado depois do `ELSE` (o jar escreve um buraco e o preenche no fim).
fn gen_if(
    w: &mut Writer,
    test: &Expr,
    then: &[Stmt],
    els: &[Stmt],
    changed: &mut Changed,
    prefix: &str,
    scope: &Scope<'_>,
) -> Result<(), GenerateError> {
    let mut then_changed = changed.clone();
    let mut else_changed = changed.clone();
    w.token(prefix);
    w.token("IF ");
    add_expr(w, test, Some(changed));
    w.end();
    let here = prefix.len() + "IF ".len();
    let then_indent = here + "THEN ".len();
    let then_prefix = format!("{}THEN /\\ ", spaces(here));
    let then_col = then_indent + "/\\ ".len();
    let else_indent = here + "ELSE ".len();
    let else_col = else_indent + "/\\ ".len();
    let mut then_lines = Writer::new();
    let mut first = true;
    for stmt in then {
        let branch = if first {
            then_prefix.clone()
        } else {
            format!("{}/\\ ", spaces(then_indent))
        };
        gen_stmt(
            &mut then_lines,
            stmt,
            &mut then_changed,
            &branch,
            then_col,
            scope,
        )?;
        first = false;
    }
    let mut else_lines = Writer::new();
    let else_prefix = format!("{}ELSE ", spaces(here));
    if els.is_empty() {
        else_lines.line(&format!("{else_prefix}/\\ TRUE"));
    } else {
        let mut first = true;
        for stmt in els {
            let branch = if first {
                format!("{else_prefix}/\\ ")
            } else {
                format!("{}/\\ ", spaces(else_indent))
            };
            gen_stmt(
                &mut else_lines,
                stmt,
                &mut else_changed,
                &branch,
                else_col,
                scope,
            )?;
            first = false;
        }
    }
    w.push_lines(&then_lines.take());
    if let Some(lines) = branch_unchanged(then_col, &then_changed, &else_changed) {
        w.push_lines(&lines);
    }
    w.push_lines(&else_lines.take());
    if let Some(lines) = branch_unchanged(else_col, &else_changed, &then_changed) {
        w.push_lines(&lines);
    }
    changed.merge(&then_changed);
    changed.merge(&else_changed);
    Ok(())
}

/// O `UNCHANGED` de um ramo do `IF`, na indentação do ramo.
fn branch_unchanged(col: usize, own: &Changed, other: &Changed) -> Option<Vec<String>> {
    if own.num_unchanged_since(other) == 0 {
        return None;
    }
    let prefix = format!("{}/\\ ", spaces(col - "/\\ ".len()));
    if own.num_unchanged_since(other) > 1 {
        let chunks =
            own.unchanged_lines_since(other, WRAP.saturating_sub(col + "UNCHANGED << ".len()));
        let head = format!("{prefix}UNCHANGED << ");
        let indent = head.chars().count();
        let mut lines = vec![format!("{head}{}", chunks[0])];
        for line in &chunks[1..] {
            lines.push(format!("{}{line}", spaces(indent)));
        }
        let last = lines.last_mut().expect("linha do UNCHANGED");
        last.push_str(" >>");
        return Some(lines);
    }
    let only = own.unchanged_since(other);
    let text = if only.len() > 5 {
        format!("UNCHANGED {only}")
    } else {
        format!("{only}' = {only}")
    };
    Some(vec![format!("{prefix}{text}")])
}
/// `AST.location()`: onde o comando está no algoritmo (com a macro que o trouxe, quando há).
fn location(line: usize, stmt_col: usize, macro_line: usize, macro_col: usize) -> String {
    if macro_line == 0 {
        format!("line {line}, column {stmt_col}")
    } else {
        format!("line {line}, column {stmt_col} of macro called at line {macro_line}, column {macro_col}")
    }
}

/// `GenAssert`.
fn gen_assert(w: &mut Writer, exp: &Expr, at: &str, changed: &Changed, prefix: &str) {
    w.token(prefix);
    w.token("Assert(");
    add_expr(w, exp, Some(changed));
    let here = prefix.len() + "Assert(".len();
    let message = format!(", \"Failure of assertion at {at}.\")");
    if w.next_len() + message.len() < WRAP {
        w.token(&message);
    } else {
        w.token(", ");
        w.end();
        w.token(&spaces(here));
        w.token(message.trim_start_matches(", "));
    }
    w.end();
}
