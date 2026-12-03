//! O corpo do bloco `BEGIN TRANSLATION`: `PcalTLAGen` para o algoritmo uniprocesso — variáveis,
//! `Init`, `Next`, `Spec` (o `Explode` fica em `explode.rs`).

use crate::ast::{Ast, Decl};

use super::explode;
use super::expr::{add_expr, needs_parentheses, spaces, to_lines};
use super::process;
use super::stmt::{gen_action, Action, Scope};
use super::writer::Writer;
use super::GenerateError;

/// `PcalTLAGen.wrapColumn`.
pub(super) const WRAP: usize = 78;
/// O nome do estado de término.
pub(super) const DONE: &str = "Done";

/// O corpo inteiro do bloco.
pub fn generate(ast: &Ast, fair: bool) -> Result<String, GenerateError> {
    if !ast.procs.is_empty() {
        return process::generate(ast, fair);
    }
    let vars = var_list(ast);
    let scope = Scope::single();
    let stuttering = explode::gotos(ast).done || !explode::cannot_terminate(&ast.body);
    let mut w = Writer::new();
    gen_vars(&mut w, ast, &vars);
    gen_init(&mut w, ast)?;
    let mut steps: Vec<String> = Vec::new();
    for proc in &ast.prcds {
        let actions = explode::lower(&proc.body, false, &ast.prcds, "Error", Some(&proc.name))?;
        for action in &actions {
            gen_action(&mut w, action, &vars, &action.label, &scope)?;
        }
        gen_definition(&mut w, &proc.name, "", &actions);
        steps.push(proc.name.clone());
    }
    let actions = explode::lower(&ast.body, false, &ast.prcds, DONE, None)?;
    for action in &actions {
        gen_action(&mut w, action, &vars, &action.label, &scope)?;
    }
    steps.extend(actions.iter().map(|action| action.label.clone()));
    gen_next(&mut w, &steps, stuttering);
    gen_spec(&mut w, fair);
    gen_termination(&mut w, stuttering);
    Ok(w.into_text())
}

/// As variáveis na ordem do jar: globais, `pc`, `stack` (quando há procedimento) e as
/// variáveis de cada procedimento (parâmetros antes das locais).
fn var_list(ast: &Ast) -> Vec<String> {
    let mut vars: Vec<String> = ast.decls.iter().map(|decl| decl.var.clone()).collect();
    vars.push("pc".to_string());
    if !ast.prcds.is_empty() {
        vars.push("stack".to_string());
    }
    for proc in &ast.prcds {
        vars.extend(proc.params.iter().map(|decl| decl.var.clone()));
        vars.extend(proc.decls.iter().map(|decl| decl.var.clone()));
    }
    vars
}

/// A definição de um procedimento ou processo: a disjunção das ações, com a quebra do `7`.
pub(super) fn gen_definition(w: &mut Writer, name: &str, argument: &str, actions: &[Action]) {
    let head = format!("{name}{argument} == ");
    w.token(&head);
    let indent = spaces(head.len() + 2);
    for (index, action) in actions.iter().enumerate() {
        let disjunct = format!("{}{argument}", action.label);
        if index != 0 && w.next_len() + 7 + disjunct.len() > WRAP {
            w.end();
        }
        if index != 0 {
            if w.next_len() == 0 {
                w.token(&indent);
            }
            w.token(" \\/ ");
        }
        w.token(&disjunct);
    }
    w.end();
    w.line("");
}

/// Se alguma declaração ficou sem inicializador (o `CONSTANT defaultInitValue` do jar).
pub(super) fn uses_default_init(ast: &Ast) -> bool {
    let alone = |decl: &Decl| {
        decl.val.lines.len() == 1
            && decl.val.lines[0].len() == 1
            && decl.val.lines[0][0].text == "defaultInitValue"
    };
    ast.decls.iter().any(alone)
        || ast
            .prcds
            .iter()
            .flat_map(|proc| proc.params.iter().chain(proc.decls.iter()))
            .any(alone)
        || ast
            .procs
            .iter()
            .flat_map(|process| process.decls.iter())
            .any(alone)
}

/// `GenVarsAndDefs`: a linha `VARIABLES` e a definição de `vars`. Com `define`, as locais vão
/// num `VARIABLE` separado depois do bloco `(* define statement *)`.
fn gen_vars(w: &mut Writer, ast: &Ast, vars: &[String]) {
    if uses_default_init(ast) {
        w.line("CONSTANT defaultInitValue");
    }
    let locals: Vec<String> = ast
        .prcds
        .iter()
        .flat_map(|proc| proc.params.iter().chain(proc.decls.iter()))
        .map(|decl| decl.var.clone())
        .collect();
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

/// `GenVarDecl`: `VARIABLE`/`VARIABLES` com a quebra da coluna.
pub(super) fn gen_var_decl(w: &mut Writer, vars: &[&str]) {
    if vars.is_empty() {
        return;
    }
    let keyword = if vars.len() > 1 {
        "VARIABLES "
    } else {
        "VARIABLE "
    };
    w.token(keyword);
    for (index, var) in vars.iter().enumerate() {
        if index > 0 {
            w.token(", ");
        }
        if w.next_len() + var.len() + 1 > WRAP {
            w.end();
            w.token(&spaces(keyword.len()));
        }
        w.token(var);
    }
    w.end();
}

/// A definição `vars == << ... >>`.
pub(super) fn gen_vars_def(w: &mut Writer, vars: &[String]) {
    w.token("vars == << ");
    let indent = w.next_len();
    for (index, var) in vars.iter().enumerate() {
        if index > 0 {
            w.token(", ");
        }
        if w.next_len() + var.len() + 1 > WRAP {
            w.end();
            w.token(&spaces(indent));
        }
        w.token(var);
    }
    if w.next_len() + " >>".len() + 1 > WRAP {
        w.end();
        w.token(&spaces("vars ==".len()));
    }
    w.token(" >>");
    w.end();
}

/// `GenInit`: as globais, as variáveis dos procedimentos, o `stack` e o `pc`.
fn gen_init(w: &mut Writer, ast: &Ast) -> Result<(), GenerateError> {
    let col = "Init == ".len();
    let mut pending = "Init == ".to_string();
    if !ast.decls.is_empty() {
        pending.push_str("(* Global variables *)");
        w.line(&pending);
        pending = spaces(col);
        for decl in &ast.decls {
            gen_init_decl(w, decl, &pending);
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
            gen_init_decl(w, decl, &pending);
            pending = spaces(col);
        }
    }
    if !ast.prcds.is_empty() {
        w.line(&format!("{pending}/\\ stack = << >>"));
    }
    let label = ast
        .body
        .first()
        .map(|labelled| labelled.label.as_str())
        .unwrap_or(DONE);
    w.line(&format!("{pending}/\\ pc = \"{label}\""));
    w.line("");
    Ok(())
}

/// Uma variável da `Init`: `/\ v = valor` (com parênteses quando o valor precisa).
fn gen_init_decl(w: &mut Writer, decl: &Decl, pending: &str) {
    w.token(&format!("{pending}/\\ "));
    w.token(&decl.var);
    w.token(if decl.eq_or_in == "=" {
        " = "
    } else {
        " \\in "
    });
    let parens = needs_parentheses(&to_lines(&decl.val, None));
    if parens {
        w.token("(");
    }
    add_expr(w, &decl.val, None);
    if parens {
        w.token(")");
    }
    w.end();
}

/// `GenNext`: o `Terminating` e a disjunção dos passos. Sem `stuttering`, o algoritmo não
/// termina e o jar não gera nem o `Terminating` nem o último disjunto.
fn gen_next(w: &mut Writer, steps: &[String], stuttering: bool) {
    if stuttering {
        w.line("(* Allow infinite stuttering to prevent deadlock on termination. *)");
        w.line("Terminating == pc = \"Done\" /\\ UNCHANGED vars");
        w.line("");
    }
    let max = WRAP - "Next == \\/ ".len();
    let mut groups: Vec<String> = Vec::new();
    let mut current = String::new();
    for step in steps {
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
    w.line(&format!("Next == {}", groups[0]));
    for group in &groups[1..] {
        w.line(&format!("{}\\/ {group}", spaces("Next == ".len() + 3)));
    }
    if stuttering {
        w.line(&format!("{}\\/ Terminating", spaces("Next == ".len() + 3)));
    }
    w.line("");
}

/// `GenSpec`.
pub(super) fn gen_spec(w: &mut Writer, fair: bool) {
    if fair {
        w.line("Spec == /\\ Init /\\ [][Next]_vars");
        w.line(&format!("{}/\\ WF_vars(Next)", spaces("Spec == ".len())));
    } else {
        w.line("Spec == Init /\\ [][Next]_vars");
    }
    w.line("");
}

/// `GenTermination`: omitido quando o algoritmo não termina.
fn gen_termination(w: &mut Writer, stuttering: bool) {
    if !stuttering {
        return;
    }
    w.line("Termination == <>(pc = \"Done\")");
    w.line("");
}
