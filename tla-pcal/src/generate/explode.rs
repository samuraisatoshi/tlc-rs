//! O `Explode` do `PcalTranslate`: o corpo do algoritmo virando ações com `pc`, com o
//! `if`/`either` rotulado explodido em rótulos novos e a pilha de chamadas dos procedimentos.

use crate::ast::{Ast, Clause, Labelled, Procedure, Stmt};
use crate::expr::Expr;
use crate::token::{Token, ADDED, BUILTIN, STRING};

use super::procedure::{self, Table};
use super::stmt::Action;
use super::GenerateError;

/// `CopyAndExplodeLastStmt`: os comandos, as ações que nasceram deles e se falta o `pc := next`.
struct Exploded {
    stmts: Vec<Stmt>,
    actions: Vec<Action>,
    needs_goto: bool,
}

/// `checkBody`: o corpo é um só rótulo com um único `while TRUE` (o teste, um token só).
fn single_while_true(body: &[Labelled]) -> Option<(&Expr, &[Labelled], &[Stmt])> {
    let [labelled] = body else {
        return None;
    };
    let [Stmt::While {
        test,
        lab_do,
        unlab_do,
    }] = labelled.stmts.as_slice()
    else {
        return None;
    };
    let texts: Vec<&str> = test
        .lines
        .first()
        .map(|line| line.iter().map(|token| token.text.as_str()).collect())
        .unwrap_or_default();
    if test.lines.len() == 1 && matches!(texts.as_slice(), ["TRUE"]) {
        Some((test, lab_do, unlab_do))
    } else {
        None
    }
}

/// `checkBody`: a única forma de o algoritmo não poder terminar é o corpo ser um só rótulo
/// com um único `while TRUE`.
pub(super) fn cannot_terminate(body: &[Labelled]) -> bool {
    single_while_true(body).is_some()
}

/// `checkBody`: o corpo exige o `pc` (rótulo extra, `labDo`, `if`/`either` rotulado ou
/// teste diferente de `TRUE`).
pub(super) fn needs_pc(body: &[Labelled]) -> bool {
    match single_while_true(body) {
        Some((_, lab_do, unlab_do)) => {
            !lab_do.is_empty()
                || unlab_do
                    .iter()
                    .any(|stmt| matches!(stmt, Stmt::LabelIf { .. } | Stmt::LabelEither { .. }))
        }
        None => true,
    }
}

/// `gotoUsed`/`gotoDoneUsed` do jar (`getAlgorithm:450-456`, `GetGoto:1649-1656`): um `goto`
/// mantém o `pc`; um `goto Done` também mantém o disjunto de stuttering.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Gotos {
    pub used: bool,
    pub done: bool,
}

/// As duas flags do `goto` sobre o algoritmo inteiro: corpo, procedimentos e processos.
pub(super) fn gotos(ast: &Ast) -> Gotos {
    let mut found = Gotos::default();
    scan_labelled(&ast.body, &mut found);
    for proc in &ast.prcds {
        scan_labelled(&proc.body, &mut found);
    }
    for process in &ast.procs {
        scan_labelled(&process.body, &mut found);
    }
    found
}

fn scan_labelled(labels: &[Labelled], found: &mut Gotos) {
    for labelled in labels {
        scan_stmts(&labelled.stmts, found);
    }
}

/// `GetGoto` marca `gotoUsed` e `gotoDoneUsed`; `GetCallGoto` marca os dois pelo nome chamado.
fn scan_stmts(stmts: &[Stmt], found: &mut Gotos) {
    for stmt in stmts {
        match stmt {
            Stmt::Goto { to } | Stmt::CallGoto { to, .. } => mark_goto(to, found),
            Stmt::If { then, els, .. } => {
                scan_stmts(then, found);
                scan_stmts(els, found);
            }
            Stmt::LabelIf {
                unlab_then,
                lab_then,
                unlab_else,
                lab_else,
                ..
            } => {
                scan_stmts(unlab_then, found);
                scan_labelled(lab_then, found);
                scan_stmts(unlab_else, found);
                scan_labelled(lab_else, found);
            }
            Stmt::While {
                lab_do, unlab_do, ..
            } => {
                scan_labelled(lab_do, found);
                scan_stmts(unlab_do, found);
            }
            Stmt::Either { ors } => {
                for or in ors {
                    scan_stmts(or, found);
                }
            }
            Stmt::LabelEither { clauses } => {
                for clause in clauses {
                    scan_stmts(&clause.unlab_or, found);
                    scan_labelled(&clause.lab_or, found);
                }
            }
            Stmt::With { do_, .. } => scan_stmts(do_, found),
            _ => {}
        }
    }
}

fn mark_goto(to: &str, found: &mut Gotos) {
    found.used = true;
    if to == "Done" || to == "\"Done\"" {
        found.done = true;
    }
}

/// `getAlgorithm`/`GetLabel`: o `omitPC` do jar também fica falso fora do `checkBody`. Um
/// procedimento declarado (`getAlgorithm:351-356`) e um rótulo com modificador `+`/`-`
/// (`GetLabel:1018-1028`) mantêm o `pc`.
pub(super) fn pc_forced(ast: &Ast) -> bool {
    let modified = |plus: &[String], minus: &[String]| !plus.is_empty() || !minus.is_empty();
    !ast.prcds.is_empty()
        || ast
            .procs
            .iter()
            .any(|process| modified(&process.plus_labels, &process.minus_labels))
        || ast
            .prcds
            .iter()
            .any(|proc| modified(&proc.plus_labels, &proc.minus_labels))
}

/// `Explode`: o algoritmo com o `while` virando `IF` e os passos explícitos. Com `omit_pc` não
/// há `when pc` nem `pc := next` (o `needsGoto` do jar vira falso). O `next` do último rótulo é
/// o do jar: `Done` no corpo do algoritmo e um rótulo novo (`Error`) no corpo de um procedimento.
pub(super) fn lower(
    ast_body: &[Labelled],
    omit_pc: bool,
    procs: &[Procedure],
    last_next: &str,
    current: Option<&str>,
) -> Result<Vec<Action>, GenerateError> {
    let table = Table::with_current(procs, current);
    let mut actions = Vec::new();
    for (index, labelled) in ast_body.iter().enumerate() {
        let next = ast_body
            .get(index + 1)
            .map(|next| next.label.as_str())
            .unwrap_or(last_next);
        explode_label(labelled, next, omit_pc, &table, &mut actions)?;
    }
    Ok(actions)
}

/// `ExplodeLabeledStmt`/`ExplodeWhile`.
fn explode_label(
    labelled: &Labelled,
    next: &str,
    omit_pc: bool,
    table: &Table<'_>,
    actions: &mut Vec<Action>,
) -> Result<(), GenerateError> {
    if let Some(Stmt::While {
        test,
        lab_do,
        unlab_do,
    }) = labelled.stmts.first()
    {
        let first = lab_do.first().map(|l| l.label.clone());
        let do_next = first.unwrap_or_else(|| labelled.label.clone());
        let (then, then_actions) = copy_explode_last_with_goto(unlab_do, &do_next, omit_pc, table)?;
        let (els, else_actions) =
            copy_explode_last_with_goto(&labelled.stmts[1..], next, omit_pc, table)?;
        let mut stmts: Vec<Stmt> = Vec::new();
        if !omit_pc {
            stmts.push(when_pc(&labelled.label));
        }
        if is_true(test) {
            stmts.extend(then);
        } else {
            stmts.push(Stmt::If {
                test: test.clone(),
                then,
                els,
            });
        }
        actions.push(Action {
            label: labelled.label.clone(),
            stmts,
        });
        for (index, nested) in lab_do.iter().enumerate() {
            let nested_next = lab_do
                .get(index + 1)
                .map(|l| l.label.clone())
                .unwrap_or_else(|| labelled.label.clone());
            explode_label(nested, &nested_next, omit_pc, table, actions)?;
        }
        actions.extend(then_actions);
        if !is_true(test) {
            actions.extend(else_actions);
        }
        return Ok(());
    }
    let (mut stmts, inner) = copy_explode_last_with_goto(&labelled.stmts, next, omit_pc, table)?;
    if !omit_pc {
        stmts.insert(0, when_pc(&labelled.label));
    }
    actions.push(Action {
        label: labelled.label.clone(),
        stmts,
    });
    actions.extend(inner);
    Ok(())
}

/// `CopyAndExplodeLastStmtWithGoto`: o último comando da sequência explodido, com o `pc := next`
/// quando ele ainda falta.
fn copy_explode_last_with_goto(
    stmts: &[Stmt],
    next: &str,
    omit_pc: bool,
    table: &Table<'_>,
) -> Result<(Vec<Stmt>, Vec<Action>), GenerateError> {
    let mut exploded = copy_explode_last(stmts, next, omit_pc, table)?;
    if exploded.needs_goto {
        exploded.stmts.push(goto(next));
    }
    Ok((exploded.stmts, exploded.actions))
}

/// `CopyAndExplodeLastStmt`.
fn copy_explode_last(
    stmts: &[Stmt],
    next: &str,
    omit_pc: bool,
    table: &Table<'_>,
) -> Result<Exploded, GenerateError> {
    let mut out = Exploded {
        stmts: Vec::new(),
        actions: Vec::new(),
        needs_goto: false,
    };
    let Some((last, head)) = stmts.split_last() else {
        out.needs_goto = true;
        return Ok(out);
    };
    out.stmts.extend_from_slice(head);
    match last {
        Stmt::LabelIf {
            test,
            unlab_then,
            lab_then,
            unlab_else,
            lab_else,
        } => {
            let parts = LabelIfParts {
                test,
                unlab_then,
                lab_then,
                unlab_else,
                lab_else,
            };
            let (if_, hoisted) = explode_label_if(&parts, next, omit_pc, table)?;
            out.stmts.push(if_);
            out.actions = hoisted;
        }
        Stmt::LabelEither { clauses } => {
            let (either, inner) = explode_label_either(clauses, next, omit_pc, table)?;
            out.stmts.push(either);
            out.actions = inner;
        }
        Stmt::Goto { to } => out.stmts.push(goto(to)),
        Stmt::Call { to, args, .. } => out.stmts.extend(procedure::call(table, to, args, next)?),
        Stmt::CallGoto { after, to, args } => {
            out.stmts.extend(procedure::call(table, to, args, after)?);
        }
        Stmt::CallReturn { from, to, args } => {
            out.stmts
                .extend(procedure::call_return(table, from, to, args)?);
        }
        Stmt::Return { from } => out.stmts.extend(procedure::ret(table, from)?),
        Stmt::If { test, then, els } => {
            let mut then = copy_explode_last(then, next, omit_pc, table)?;
            let mut els = copy_explode_last(els, next, omit_pc, table)?;
            out.actions.append(&mut then.actions);
            out.actions.append(&mut els.actions);
            let both = then.needs_goto && els.needs_goto;
            if !both {
                if then.needs_goto {
                    then.stmts.push(goto(next));
                }
                if els.needs_goto {
                    els.stmts.push(goto(next));
                }
            }
            out.needs_goto = both;
            out.stmts.push(Stmt::If {
                test: test.clone(),
                then: then.stmts,
                els: els.stmts,
            });
        }
        Stmt::Either { ors } => {
            let mut needs_goto = true;
            let mut clauses = Vec::with_capacity(ors.len());
            let mut flags = Vec::with_capacity(ors.len());
            for or in ors {
                let mut exploded = copy_explode_last(or, next, omit_pc, table)?;
                needs_goto = needs_goto && exploded.needs_goto;
                flags.push(exploded.needs_goto);
                out.actions.append(&mut exploded.actions);
                clauses.push(exploded.stmts);
            }
            if !needs_goto {
                for (clause, needs) in clauses.iter_mut().zip(flags) {
                    if needs {
                        clause.push(goto(next));
                    }
                }
            }
            out.needs_goto = needs_goto;
            out.stmts.push(Stmt::Either { ors: clauses });
        }
        Stmt::With {
            var,
            eq_or_in,
            exp,
            do_,
        } => {
            let mut exploded = copy_explode_last(do_, next, omit_pc, table)?;
            out.actions.append(&mut exploded.actions);
            out.needs_goto = exploded.needs_goto;
            out.stmts.push(Stmt::With {
                var: var.clone(),
                eq_or_in: eq_or_in.clone(),
                exp: exp.clone(),
                do_: exploded.stmts,
            });
        }
        other => {
            out.stmts.push(other.clone());
            out.needs_goto = true;
        }
    }
    if omit_pc {
        out.needs_goto = false;
    }
    Ok(out)
}

/// As partes de um `LabelIf` que o `ExplodeLabelIf` do jar recebe.
pub(super) struct LabelIfParts<'a> {
    pub test: &'a Expr,
    pub unlab_then: &'a [Stmt],
    pub lab_then: &'a [Labelled],
    pub unlab_else: &'a [Stmt],
    pub lab_else: &'a [Labelled],
}

/// `ExplodeLabelIf`: o `IF` com o `pc := <primeiro rótulo de cada ramo>` e os rótulos internos
/// virando ações novas.
fn explode_label_if(
    parts: &LabelIfParts<'_>,
    next: &str,
    omit_pc: bool,
    table: &Table<'_>,
) -> Result<(Stmt, Vec<Action>), GenerateError> {
    let LabelIfParts {
        test,
        unlab_then,
        lab_then,
        unlab_else,
        lab_else,
    } = parts;
    let first_then = lab_then.first().map(|one| one.label.clone());
    let first_else = lab_else.first().map(|one| one.label.clone());
    let (then, then_actions) = copy_explode_last_with_goto(
        unlab_then,
        first_then.as_deref().unwrap_or(next),
        omit_pc,
        table,
    )?;
    let (els, else_actions) = copy_explode_last_with_goto(
        unlab_else,
        first_else.as_deref().unwrap_or(next),
        omit_pc,
        table,
    )?;
    let mut hoisted = explode_labeled_seq(lab_then, next, omit_pc, table)?;
    hoisted.extend(explode_labeled_seq(lab_else, next, omit_pc, table)?);
    hoisted.extend(then_actions);
    hoisted.extend(else_actions);
    Ok((
        Stmt::If {
            test: (*test).clone(),
            then,
            els,
        },
        hoisted,
    ))
}

/// `ExplodeLabelEither`: uma cláusula por `or`, cada uma com o seu `pc := next`.
fn explode_label_either(
    clauses: &[Clause],
    next: &str,
    omit_pc: bool,
    table: &Table<'_>,
) -> Result<(Stmt, Vec<Action>), GenerateError> {
    let mut ors = Vec::with_capacity(clauses.len());
    let mut hoisted = Vec::new();
    for clause in clauses {
        let first = clause.lab_or.first().map(|one| one.label.clone());
        let (stmts, inner) = copy_explode_last_with_goto(
            &clause.unlab_or,
            first.as_deref().unwrap_or(next),
            omit_pc,
            table,
        )?;
        ors.push(stmts);
        hoisted.extend(inner);
        hoisted.extend(explode_labeled_seq(&clause.lab_or, next, omit_pc, table)?);
    }
    Ok((Stmt::Either { ors }, hoisted))
}

/// `ExplodeLabeledStmtSeq`: cada rótulo com o seguinte (o último com `next`).
fn explode_labeled_seq(
    labels: &[Labelled],
    next: &str,
    omit_pc: bool,
    table: &Table<'_>,
) -> Result<Vec<Action>, GenerateError> {
    let mut actions = Vec::new();
    for (index, labelled) in labels.iter().enumerate() {
        let following = labels
            .get(index + 1)
            .map(|one| one.label.as_str())
            .unwrap_or(next);
        explode_label(labelled, following, omit_pc, table, &mut actions)?;
    }
    Ok(actions)
}

/// `IsTRUE`: o teste é `TRUE` ou `( TRUE )`.
fn is_true(test: &Expr) -> bool {
    let texts: Vec<&str> = test
        .lines
        .first()
        .map(|line| line.iter().map(|token| token.text.as_str()).collect())
        .unwrap_or_default();
    matches!(texts.as_slice(), ["TRUE"] | ["(", "TRUE", ")"])
}

/// `CheckPC`: o `when pc = "label"` que abre a ação (o `pc` é `ADDED`, como no jar).
fn when_pc(label: &str) -> Stmt {
    Stmt::When {
        exp: tokens(vec![("pc", ADDED), ("=", BUILTIN), (label, STRING)]),
    }
}

/// `UpdatePC`: `pc := next`.
fn goto(next: &str) -> Stmt {
    Stmt::Assignment {
        ass: vec![crate::ast::Assign {
            var: "pc".to_string(),
            sub: Expr::default(),
            rhs: tokens(vec![(next, STRING)]),
            line: 0,
            col: 0,
        }],
    }
}

/// Uma expressão de uma linha, com as colunas que o impressor usa para o espaçamento.
fn tokens(items: Vec<(&str, u8)>) -> Expr {
    let mut column = 0;
    let mut line = Vec::new();
    for (text, kind) in items {
        let token = Token::new(text, column, kind);
        column += token.width() + 1;
        line.push(token);
    }
    Expr::new(vec![line])
}
