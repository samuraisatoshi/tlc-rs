//! O caso multiprocesso do `PcalTLAGen`: `GenMultiprocess`, `GenProcSet`, `GenProcess` e o
//! `Init`/`Next` com o `self` do processo-conjunto.

use std::collections::BTreeSet;

use crate::ast::{Ast, Decl, Procedure, Process};
use crate::expr::Expr;
use crate::token::{Token, IDENT};

use super::body::{self, gen_definition, gen_var_decl, gen_vars_def, DONE, WRAP};
use super::explode;
use super::expr::{add_expr, needs_parentheses, spaces, to_lines};
use super::fairness;
use super::procedure;
use super::stmt::{gen_action, Action, Scope};
use super::subscript::Subscript;
use super::writer::Writer;
use super::GenerateError;

/// O `self` de um processo-conjunto: um token que não vem do código PCal.
pub(super) fn self_token() -> Expr {
    Expr::new(vec![vec![Token::new("self", 0, IDENT)]])
}

pub(super) fn generate(ast: &Ast, fair: bool) -> Result<String, GenerateError> {
    let gotos = explode::gotos(ast);
    let omit_pc = !explode::pc_forced(ast)
        && !gotos.used
        && !ast
            .procs
            .iter()
            .any(|process| explode::needs_pc(&process.body));
    let vars = var_list(ast, omit_pc);
    let names = local_names(ast);
    let locals: Vec<String> = names.iter().cloned().collect();
    let proc_vars: Vec<String> = ast
        .prcds
        .iter()
        .flat_map(|proc| proc.params.iter().chain(proc.decls.iter()))
        .map(|decl| decl.var.clone())
        .collect();
    let env = Env {
        vars: &vars,
        locals: &locals,
        proc_vars: &proc_vars,
        prcds: &ast.prcds,
        names: &names,
    };
    let mut w = Writer::new();
    gen_vars(&mut w, ast, &vars);
    gen_proc_set(&mut w, ast);
    gen_init(&mut w, ast, &names, &proc_vars, omit_pc)?;
    procedure::gen_procedures(&mut w, ast, &env)?;
    for process in &ast.procs {
        gen_process(&mut w, process, &env, omit_pc)?;
    }
    let stuttering = gotos.done
        || !ast
            .procs
            .iter()
            .any(|process| explode::cannot_terminate(&process.body));
    gen_next(&mut w, ast, stuttering);
    gen_spec(&mut w, ast, fair)?;
    gen_termination(&mut w, stuttering);
    Ok(w.into_text())
}

/// O que o `GenProcess`/`GenProcedure` precisam do algoritmo.
pub(super) struct Env<'a> {
    pub vars: &'a [String],
    pub locals: &'a [String],
    pub proc_vars: &'a [String],
    pub prcds: &'a [Procedure],
    pub names: &'a BTreeSet<String>,
}

/// As variáveis na ordem do jar: globais, `pc` (quando há), `stack` e as variáveis de cada
/// procedimento (parâmetros antes das locais), depois as locais de cada processo.
fn var_list(ast: &Ast, omit_pc: bool) -> Vec<String> {
    let mut vars: Vec<String> = ast.decls.iter().map(|decl| decl.var.clone()).collect();
    if !omit_pc {
        vars.push("pc".to_string());
    }
    if !ast.prcds.is_empty() {
        vars.push("stack".to_string());
    }
    for proc in &ast.prcds {
        vars.extend(proc.params.iter().map(|decl| decl.var.clone()));
        vars.extend(proc.decls.iter().map(|decl| decl.var.clone()));
    }
    for process in &ast.procs {
        vars.extend(process.decls.iter().map(|decl| decl.var.clone()));
    }
    vars
}

/// `psV`: as variáveis locais de processo-conjunto.
fn local_names(ast: &Ast) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for process in ast.procs.iter().filter(|one| !is_eq(one)) {
        names.extend(process.decls.iter().map(|decl| decl.var.clone()));
    }
    names
}

fn is_eq(process: &Process) -> bool {
    process.eq_or_in == "="
}

/// O `self` do processo: o `id` no processo nomeado, `self` no conjunto.
fn process_self(process: &Process) -> Result<Expr, GenerateError> {
    if !is_eq(process) {
        return Ok(self_token());
    }
    if process.id.lines.len() > 1 {
        return Err(GenerateError::Unsupported(
            "processo nomeado com id multi-linha",
        ));
    }
    Ok(process.id.clone())
}

/// A primeira posição de controle do processo (o `iPC` do `PcalSymTab`).
fn i_pc(process: &Process) -> String {
    process
        .body
        .first()
        .map(|labelled| labelled.label.clone())
        .unwrap_or_else(|| DONE.to_string())
}

/// `GenVarsAndDefs`: o `CONSTANT`, o `VARIABLES` (e o `define` separando as locais) e `vars`.
fn gen_vars(w: &mut Writer, ast: &Ast, vars: &[String]) {
    if body::uses_default_init(ast) {
        w.line("CONSTANT defaultInitValue");
    }
    let mut locals: Vec<String> = ast
        .prcds
        .iter()
        .flat_map(|proc| proc.params.iter().chain(proc.decls.iter()))
        .map(|decl| decl.var.clone())
        .collect();
    locals.extend(
        ast.procs
            .iter()
            .flat_map(|process| process.decls.iter().map(|decl| decl.var.clone())),
    );
    if ast.defs.lines.is_empty() {
        gen_var_decl(w, &vars.iter().map(String::as_str).collect::<Vec<&str>>());
    } else {
        let head: Vec<&str> = vars
            .iter()
            .filter(|var| !locals.contains(var))
            .map(String::as_str)
            .collect();
        gen_var_decl(w, &head);
        w.line("");
        w.line("(* define statement *)");
        add_expr(w, &ast.defs, None);
        w.line("");
        gen_var_decl(w, &locals.iter().map(String::as_str).collect::<Vec<&str>>());
    }
    w.line("");
    gen_vars_def(w, vars);
    w.line("");
}

/// `GenProcSet`: a união dos `id` de todos os processos.
fn gen_proc_set(w: &mut Writer, ast: &Ast) {
    w.token("ProcSet == ");
    for (index, process) in ast.procs.iter().enumerate() {
        if index > 0 {
            w.token(" \\cup ");
        }
        let (open, close) = if is_eq(process) {
            ("{", "}")
        } else {
            ("(", ")")
        };
        w.token(open);
        add_expr(w, &process.id, None);
        w.token(close);
    }
    w.end();
    w.line("");
}

/// `GenInit`: as globais, as declarações de cada processo e o `pc` indexado (quando há).
fn gen_init(
    w: &mut Writer,
    ast: &Ast,
    locals: &BTreeSet<String>,
    proc_vars: &[String],
    omit_pc: bool,
) -> Result<(), GenerateError> {
    let col = "Init == ".len();
    let mut pending = "Init == ".to_string();
    if !ast.decls.is_empty() {
        pending.push_str("(* Global variables *)");
        w.line(&pending);
        pending = spaces(col);
        for decl in &ast.decls {
            let separator = if decl.eq_or_in == "=" {
                " = "
            } else {
                " \\in "
            };
            w.token(&format!("{pending}/\\ {}{separator}", decl.var));
            let lines = to_lines(&decl.val, None);
            if needs_parentheses(&lines) {
                w.token("(");
                add_expr(w, &decl.val, None);
                w.token(")");
            } else {
                add_expr(w, &decl.val, None);
            }
            w.end();
            pending = spaces(col);
        }
    }
    for proc in &ast.prcds {
        if proc.params.is_empty() && proc.decls.is_empty() {
            continue;
        }
        pending.push_str(&format!("(* Procedure {} *)", proc.name));
        w.line(&pending);
        pending = spaces(col);
        for decl in proc.params.iter().chain(proc.decls.iter()) {
            let mut names = locals.clone();
            names.extend(proc_vars.iter().cloned());
            let sub = Subscript::new(names, &self_token());
            w.token(&format!(
                "{pending}/\\ {} = [ self \\in ProcSet |-> ",
                decl.var
            ));
            add_expr(w, &sub.expr(&decl.val), None);
            w.token("]");
            w.end();
            pending = spaces(col);
        }
    }
    for process in &ast.procs {
        if process.decls.is_empty() {
            continue;
        }
        pending.push_str(&format!("(* Process {} *)", process.name));
        w.line(&pending);
        pending = spaces(col);
        for decl in &process.decls {
            gen_init_process_decl(w, process, decl, locals, proc_vars, &pending)?;
            pending = spaces(col);
        }
    }
    if !ast.prcds.is_empty() {
        w.line(&format!(
            "{pending}/\\ stack = [self \\in ProcSet |-> << >>]"
        ));
    }
    if omit_pc {
        w.line("");
        return Ok(());
    }
    gen_init_pc(w, ast, &pending);
    Ok(())
}

/// A declaração de init de uma variável local de processo.
fn gen_init_process_decl(
    w: &mut Writer,
    process: &Process,
    decl: &Decl,
    locals: &BTreeSet<String>,
    proc_vars: &[String],
    pending: &str,
) -> Result<(), GenerateError> {
    let mut names = locals.clone();
    names.extend(proc_vars.iter().cloned());
    let sub = Subscript::new(names, &self_token());
    if is_eq(process) {
        let separator = if decl.eq_or_in == "=" {
            " = "
        } else {
            " \\in "
        };
        w.token(&format!("{pending}/\\ {}{separator}", decl.var));
        add_expr(w, &decl.val, None);
        w.end();
        return Ok(());
    }
    if decl.eq_or_in == "=" {
        w.token(&format!("{pending}/\\ {} = [self \\in ", decl.var));
        add_expr(w, &process.id, None);
        w.token(" |-> ");
        add_expr(w, &sub.expr(&decl.val), None);
        w.token("]");
    } else {
        let choose = sub.choose(&process.id);
        w.token(&format!("{pending}/\\ {} \\in [", decl.var));
        add_expr(w, &process.id, None);
        w.token(" -> ");
        add_expr(w, &sub.with(&decl.val, &choose), None);
        w.token("]");
    }
    w.end();
    Ok(())
}

/// `GenInit`: o `pc` como função sobre `ProcSet`, com o `CASE` quando há mais de um processo.
fn gen_init_pc(w: &mut Writer, ast: &Ast, pending: &str) {
    let use_case = ast.procs.len() != 1;
    let mut line = format!("{pending}/\\ pc = [self \\in ProcSet |-> ");
    if use_case {
        line.push_str("CASE ");
    }
    let col_pc = line.len() - 3;
    let last = ast.procs.len().saturating_sub(1);
    for (index, process) in ast.procs.iter().enumerate() {
        if use_case {
            line.push_str("self ");
            line.push_str(if is_eq(process) { "= " } else { "\\in " });
            w.token(&line);
            add_expr(w, &process.id, None);
            line = format!(" -> \"{}\"", i_pc(process));
        } else {
            line.push_str(&format!("\"{}\"", i_pc(process)));
        }
        if index == last {
            line.push(']');
        }
        w.token(&line);
        w.end();
        line = spaces(col_pc);
        if index < last {
            line.push_str("[] ");
        }
    }
    w.line("");
}

/// `GenProcess`: as ações de cada rótulo e a definição `Nome(self) == l1(self) \\/ ...`. Com
/// `omit_pc` cada ação leva o nome do processo e a definição do processo não é gerada.
fn gen_process(
    w: &mut Writer,
    process: &Process,
    env: &Env<'_>,
    omit_pc: bool,
) -> Result<(), GenerateError> {
    let vars = env.vars;
    let locals = env.locals;
    let proc_vars = env.proc_vars;
    let self_expr = process_self(process)?;
    let mut subscripted = env.names.clone();
    subscripted.extend(proc_vars.iter().cloned());
    let sub = Subscript::new(subscripted, &self_expr);
    let scope = Scope {
        set_vars: locals,
        proc_vars,
        self_expr: Some(&self_expr),
    };
    let argument = if is_eq(process) { "" } else { "(self)" };
    let mut labels: Vec<String> = Vec::new();
    for action in explode::lower(&process.body, omit_pc, env.prcds, DONE, None)? {
        let action = Action {
            label: action.label.clone(),
            stmts: sub.stmts(&action.stmts),
        };
        labels.push(action.label.clone());
        let head = if omit_pc {
            format!("{}{argument}", process.name)
        } else {
            format!("{}{argument}", action.label)
        };
        gen_action(w, &action, vars, &head, &scope)?;
    }
    if !omit_pc {
        let actions: Vec<Action> = labels
            .iter()
            .map(|label| Action {
                label: label.clone(),
                stmts: Vec::new(),
            })
            .collect();
        gen_definition(w, &process.name, argument, &actions);
    }
    Ok(())
}

/// `GenNext`: o `Terminating` quantificado, os passos nomeados e o `(\\E self \\in S: P(self))`.
fn gen_next(w: &mut Writer, ast: &Ast, stuttering: bool) {
    if stuttering {
        w.line("(* Allow infinite stuttering to prevent deadlock on termination. *)");
        w.line("Terminating == /\\ \\A self \\in ProcSet: pc[self] = \"Done\"");
        w.line(&format!(
            "{}/\\ UNCHANGED vars",
            spaces("Terminating == ".len())
        ));
        w.line("");
    }
    let steps: Vec<String> = ast
        .procs
        .iter()
        .filter(|process| is_eq(process))
        .map(|process| process.name.clone())
        .collect();
    let col = "Next == ".len() + 2;
    let mut prefix = "Next == ".to_string();
    let mut groups: Vec<String> = Vec::new();
    let mut current = String::new();
    let max = WRAP - "Next == \\/ ".len();
    for step in &steps {
        if step.len() + " \\/ ".len() + current.len() > max {
            groups.push(current.clone());
            current.clear();
        }
        if !current.is_empty() {
            current.push_str(" \\/ ");
        }
        current.push_str(step);
    }
    if !current.is_empty() {
        groups.push(current);
    }
    for group in &groups {
        w.line(&format!("{prefix}{group}"));
        prefix = format!("{} \\/ ", spaces(col));
    }
    if !ast.prcds.is_empty() {
        let max = WRAP - "Next == \\/ (\\E self \\in ProcSet: \\/ ".len();
        let mut procedures: Vec<String> = Vec::new();
        let mut current = String::new();
        for proc in &ast.prcds {
            let name = format!("{}(self)", proc.name);
            if name.len() + " \\/ ".len() + current.len() > max {
                procedures.push(current.clone());
                current.clear();
            }
            if !current.is_empty() {
                current.push_str(" \\/ ");
            }
            current.push_str(&name);
        }
        if !current.is_empty() {
            procedures.push(current);
        }
        let head = format!("{prefix}(\\E self \\in ProcSet: ");
        let indented = spaces(head.chars().count());
        for (index, group) in procedures.iter().enumerate() {
            let mut line = if index == 0 {
                head.clone()
            } else {
                format!("{indented} \\/ ")
            };
            if procedures.len() > 1 && index == 0 {
                line.push_str(" \\/ ");
            }
            line.push_str(group);
            if index + 1 == procedures.len() {
                line.push(')');
            }
            w.line(&line);
        }
        prefix = format!("{} \\/ ", spaces(col));
    }
    let sets: Vec<Vec<String>> = ast
        .procs
        .iter()
        .filter(|process| !is_eq(process))
        .map(process_set_lines)
        .collect();
    for entry in sets.iter() {
        let width = prefix.chars().count();
        for (line_index, line) in entry.iter().enumerate() {
            let used = if line_index == 0 {
                prefix.clone()
            } else {
                spaces(width)
            };
            w.line(&format!("{used}{line}"));
        }
        prefix = format!("{} \\/ ", spaces(col));
    }
    if stuttering {
        w.line(&format!("{prefix}Terminating"));
    }
    w.line("");
}

/// As linhas do `(\\E self \\in <id>: P(self))`, com o `id` de várias linhas indentado.
fn process_set_lines(process: &Process) -> Vec<String> {
    let head = "(\\E self \\in ";
    let id = to_lines(&process.id, None);
    let mut lines = Vec::with_capacity(id.len());
    let mut current = format!("{head}{}", id.first().cloned().unwrap_or_default());
    for line in &id[1..] {
        lines.push(current);
        current = format!("{}{line}", spaces(head.len()));
    }
    current.push_str(&format!(": {}(self))", process.name));
    lines.push(current);
    lines
}

/// `GenSpec`: a segurança e, quando há, as fórmulas de fairness de cada processo.
fn gen_spec(w: &mut Writer, ast: &Ast, fair: bool) -> Result<(), GenerateError> {
    let formulas = fairness::formulas(ast)?;
    if !fair && formulas.is_empty() {
        w.line("Spec == Init /\\ [][Next]_vars");
        w.line("");
        return Ok(());
    }
    w.line("Spec == /\\ Init /\\ [][Next]_vars");
    if fair {
        w.line("        /\\ WF_vars(Next)");
    }
    for formula in &formulas {
        let mut lines = formula.split('\n');
        w.line(&format!("        /\\ {}", lines.next().unwrap_or_default()));
        for line in lines {
            w.line(line);
        }
    }
    w.line("");
    Ok(())
}

/// `GenTermination` com o quantificador sobre os processos.
fn gen_termination(w: &mut Writer, stuttering: bool) {
    if !stuttering {
        return;
    }
    w.line("Termination == <>(\\A self \\in ProcSet: pc[self] = \"Done\")");
    w.line("");
}
