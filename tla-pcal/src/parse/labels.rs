//! A passada de rótulos do PlusCal e a conversão do corpo cru para o AST final.
//!
//! Porte de 'AddLabelsToStmtSeq', 'MakeLabeledStmtSeq' e 'CheckLabeledStmtSeq': o jar só rotula
//! o que precisa, agrupa os comandos sem rótulo no rótulo anterior e troca 'LabelIf'/'LabelEither'
//! por 'If'/'Either' quando não há rótulo dentro.

use crate::ast::{Clause, Labelled, Stmt};

use super::stmt::{RawKind, RawStmt};
use super::Parser;

/// 'AddLabelsToStmtSeq': só rotula o primeiro comando, o que segue 'call'/'return'/'goto',
/// 'while', a segunda atribuição a uma variável no mesmo passo, e o 'with' que colide.
pub(super) fn add_labels(
    parser: &mut Parser,
    seq: &mut [RawStmt],
    first_labeled: bool,
    in_with: bool,
    in_assigned: &[String],
    out: &mut Vec<String>,
) -> Result<bool, String> {
    let mut next_needs = first_labeled;
    let mut had = false;
    out.clear();
    out.extend(in_assigned.iter().cloned());
    for stmt in seq.iter_mut() {
        if !stmt.label.is_empty() {
            had = true;
            out.clear();
            if in_with {
                return Err("rótulo dentro de 'with'".to_string());
            }
        }
        if next_needs {
            if in_with {
                return Err("comando após call/return dentro de 'with'".to_string());
            }
            needs_label(parser, stmt);
            next_needs = false;
            had = true;
            out.clear();
        }
        if matches!(stmt.kind, RawKind::While { .. }) {
            if in_with {
                return Err("'while' dentro de 'with'".to_string());
            }
            needs_label(parser, stmt);
            had = true;
        }
        let mut label_this = false;
        match &mut stmt.kind {
            RawKind::If { then, els, .. } => {
                let mut then_assigned = Vec::new();
                let mut else_assigned = Vec::new();
                next_needs = add_labels(parser, then, false, in_with, out, &mut then_assigned)?;
                let else_result = add_labels(parser, els, false, in_with, out, &mut else_assigned)?;
                next_needs = else_result || next_needs;
                out.clear();
                for name in then_assigned.iter().chain(else_assigned.iter()) {
                    if !out.contains(name) {
                        out.push(name.clone());
                    }
                }
            }
            RawKind::Either { clauses } => {
                let before = out.clone();
                let mut new_out = Vec::new();
                for clause in clauses.iter_mut() {
                    let mut or_assigned = Vec::new();
                    next_needs =
                        add_labels(parser, clause, false, in_with, &before, &mut or_assigned)?
                            || next_needs;
                    for name in &or_assigned {
                        if !new_out.contains(name) {
                            new_out.push(name.clone());
                        }
                    }
                }
                *out = new_out;
            }
            RawKind::While { body, .. } => {
                out.clear();
                let mut new_out = Vec::new();
                add_labels(parser, body, false, false, out, &mut new_out)?;
                next_needs = false;
            }
            RawKind::With { body, .. } => {
                let new_in = if in_with { out.clone() } else { Vec::new() };
                let mut new_out = Vec::new();
                next_needs = add_labels(parser, body, false, true, &new_in, &mut new_out)?;
                *out = new_out;
                if !in_with && !has_empty_intersection(in_assigned, out) {
                    label_this = true;
                    out.clear();
                }
            }
            RawKind::Assignment(ass) => {
                let mut assigned = Vec::new();
                for single in ass {
                    if !assigned.contains(&single.var) {
                        assigned.push(single.var.clone());
                    }
                }
                if has_empty_intersection(out, &assigned) {
                    for name in &assigned {
                        if !out.contains(name) {
                            out.push(name.clone());
                        }
                    }
                } else {
                    if in_with {
                        return Err(
                            "segunda atribuição à mesma variável dentro de 'with'".to_string()
                        );
                    }
                    label_this = true;
                    *out = assigned;
                }
                next_needs = false;
            }
            RawKind::MacroCall { .. } => {
                return Err("chamada de macro fora de uma sequência expandida".to_string());
            }
            _ => {
                next_needs = false;
                let mut assigned = Vec::new();
                let mut is_call_or_return = false;
                let mut sets_procedure_vars = false;
                match &stmt.kind {
                    RawKind::Call { to, .. } => {
                        is_call_or_return = true;
                        if Some(to) == parser.current_procedure.as_ref() {
                            sets_procedure_vars = true;
                        }
                    }
                    RawKind::CallGoto { to, .. } => {
                        is_call_or_return = true;
                        if Some(to) == parser.current_procedure.as_ref() {
                            sets_procedure_vars = true;
                        }
                    }
                    RawKind::Return { .. } | RawKind::CallReturn { .. } => {
                        is_call_or_return = true;
                        sets_procedure_vars = true;
                    }
                    RawKind::Goto { .. } => {
                        next_needs = true;
                    }
                    _ => {}
                }
                if is_call_or_return {
                    next_needs = true;
                    assigned.push("stack".to_string());
                    if sets_procedure_vars {
                        for var in &parser.procedure_vars {
                            if !assigned.contains(var) {
                                assigned.push(var.clone());
                            }
                        }
                    }
                }
                if has_empty_intersection(out, &assigned) {
                    for name in &assigned {
                        if !out.contains(name) {
                            out.push(name.clone());
                        }
                    }
                } else {
                    if in_with {
                        return Err(
                            "call/return faz segunda atribuição dentro de 'with'".to_string()
                        );
                    }
                    label_this = true;
                    *out = assigned;
                }
            }
        }
        if label_this {
            needs_label(parser, stmt);
            had = true;
        }
    }
    Ok(had || next_needs)
}

fn needs_label(parser: &mut Parser, stmt: &mut RawStmt) {
    if !stmt.label.is_empty() {
        return;
    }
    let mut label = format!("Lbl_{}", parser.next_label_num);
    parser.next_label_num += 1;
    while parser.all_labels.contains(&label) {
        label = format!("Lbl_{}", parser.next_label_num);
        parser.next_label_num += 1;
    }
    stmt.label = label.clone();
    parser.added_labels.push(crate::parse::AddedLabel {
        label,
        line: stmt.line,
        col: stmt.col,
        macro_site: stmt.macro_site,
    });
}

fn has_empty_intersection(left: &[String], right: &[String]) -> bool {
    !right.iter().any(|name| left.contains(name))
}

/// 'InnerMakeLabeledStmtSeq' + 'FixStmtSeq' + 'CheckLabeledStmtSeq'.
pub(super) fn make_labelled(raw: Vec<RawStmt>) -> Vec<Labelled> {
    let mut result = Vec::new();
    let mut iter = raw.into_iter().peekable();
    while let Some(first) = iter.next() {
        let label = first.label.clone();
        let (line, col) = (first.line, first.col);
        let mut stmts = vec![fix_kind(
            first.kind,
            first.line,
            first.col,
            first.macro_site,
        )];
        while iter
            .peek()
            .map(|stmt| stmt.label.is_empty())
            .unwrap_or(false)
        {
            let next = iter.next().expect("peeked");
            stmts.push(fix_kind(next.kind, next.line, next.col, next.macro_site));
        }
        classify_seq(&mut stmts);
        result.push(Labelled {
            label,
            line,
            col,
            stmts,
        });
    }
    result
}

fn split_labels(stmts: Vec<RawStmt>) -> (Vec<RawStmt>, Vec<RawStmt>) {
    let mut unlabelled = Vec::new();
    let mut labelled = Vec::new();
    let mut rest = false;
    for stmt in stmts {
        if !rest && stmt.label.is_empty() {
            unlabelled.push(stmt);
        } else {
            rest = true;
            labelled.push(stmt);
        }
    }
    (unlabelled, labelled)
}

fn convert_all(stmts: Vec<RawStmt>) -> Vec<Stmt> {
    stmts
        .into_iter()
        .map(|stmt| fix_kind(stmt.kind, stmt.line, stmt.col, stmt.macro_site))
        .collect()
}

fn fix_kind(kind: RawKind, line: usize, col: usize, macro_site: Option<(usize, usize)>) -> Stmt {
    match kind {
        RawKind::Assignment(ass) => Stmt::Assignment { ass },
        RawKind::If { test, then, els } => {
            let (unlab_then, rest_then) = split_labels(then);
            let (unlab_else, rest_else) = split_labels(els);
            Stmt::LabelIf {
                test,
                unlab_then: convert_all(unlab_then),
                lab_then: make_labelled(rest_then),
                unlab_else: convert_all(unlab_else),
                lab_else: make_labelled(rest_else),
            }
        }
        RawKind::Either { clauses } => {
            let mut out = Vec::new();
            for clause in clauses {
                let (unlab, rest) = split_labels(clause);
                out.push(Clause {
                    unlab_or: convert_all(unlab),
                    lab_or: make_labelled(rest),
                });
            }
            Stmt::LabelEither { clauses: out }
        }
        RawKind::While { test, body } => {
            let (unlab, rest) = split_labels(body);
            Stmt::While {
                test,
                lab_do: make_labelled(rest),
                unlab_do: convert_all(unlab),
            }
        }
        RawKind::With {
            var,
            eq_or_in,
            exp,
            body,
        } => Stmt::With {
            var,
            eq_or_in,
            exp,
            do_: convert_all(body),
        },
        RawKind::When(exp) => Stmt::When { exp },
        RawKind::Print(exp) => Stmt::Print { exp },
        RawKind::Assert(exp) => {
            let (macro_line, macro_col) = macro_site.unwrap_or((0, 0));
            Stmt::Assert {
                exp,
                line,
                col,
                macro_line,
                macro_col,
            }
        }
        RawKind::Skip => Stmt::Skip,
        RawKind::Call {
            return_to,
            to,
            args,
        } => Stmt::Call {
            return_to,
            to,
            args,
        },
        RawKind::CallReturn { from, to, args } => Stmt::CallReturn { from, to, args },
        RawKind::CallGoto { after, to, args } => Stmt::CallGoto { after, to, args },
        RawKind::Return { from } => Stmt::Return { from },
        RawKind::Goto { to } => Stmt::Goto { to },
        // Inalcançável: 'add_labels' recusa a chamada antes desta conversão.
        RawKind::MacroCall { .. } => Stmt::Skip,
    }
}

fn classify_seq(seq: &mut [Stmt]) -> i32 {
    let mut result = 0;
    let mut index = 0;
    while index < seq.len() {
        let mut node_class = 0;
        match &mut seq[index] {
            Stmt::LabelIf {
                test,
                unlab_then,
                lab_then,
                unlab_else,
                lab_else,
            } => {
                let then_class = classify_seq(unlab_then);
                let mut is_labeled = !lab_then.is_empty() || !lab_else.is_empty();
                for group in lab_then.iter_mut() {
                    classify_seq(&mut group.stmts);
                }
                let else_class = classify_seq(unlab_else);
                for group in lab_else.iter_mut() {
                    classify_seq(&mut group.stmts);
                }
                is_labeled = is_labeled || then_class == 2 || else_class == 2;
                if is_labeled {
                    node_class = 2;
                } else {
                    node_class = i32::from(then_class + else_class > 0);
                    let new = Stmt::If {
                        test: std::mem::take(test),
                        then: std::mem::take(unlab_then),
                        els: std::mem::take(unlab_else),
                    };
                    seq[index] = new;
                }
            }
            Stmt::LabelEither { clauses } => {
                for clause in clauses.iter_mut() {
                    node_class = node_class.max(classify_seq(&mut clause.unlab_or));
                    if !clause.lab_or.is_empty() {
                        node_class = 2;
                        for group in clause.lab_or.iter_mut() {
                            classify_seq(&mut group.stmts);
                        }
                    }
                }
                if node_class < 2 {
                    let ors = clauses
                        .iter_mut()
                        .map(|clause| std::mem::take(&mut clause.unlab_or))
                        .collect();
                    seq[index] = Stmt::Either { ors };
                }
            }
            Stmt::With { do_, .. } => {
                node_class = classify_seq(do_);
            }
            Stmt::While {
                unlab_do, lab_do, ..
            } => {
                classify_seq(unlab_do);
                for group in lab_do.iter_mut() {
                    classify_seq(&mut group.stmts);
                }
            }
            Stmt::Call { .. }
            | Stmt::CallReturn { .. }
            | Stmt::Return { .. }
            | Stmt::CallGoto { .. }
            | Stmt::Goto { .. } => {
                node_class = 1;
            }
            _ => {}
        }
        result = result.max(node_class);
        index += 1;
    }
    result
}
