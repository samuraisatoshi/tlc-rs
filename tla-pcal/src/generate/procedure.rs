//! Os procedimentos do `pcal.trans`: o `ExplodeCall`/`ExplodeReturn`/`ExplodeCallReturn` (a pilha
//! `stack` e o `pc`) e o `GenProcedure` no multiprocesso.

use std::collections::BTreeSet;

use crate::ast::{Assign, Ast, Decl, Procedure, Stmt};
use crate::expr::Expr;
use crate::token::{Token, ADDED, BUILTIN, IDENT, STRING};

use super::body::gen_definition;
use super::explode;
use super::process::Env;
use super::stmt::{gen_action, Action, Scope};
use super::subscript::Subscript;
use super::writer::Writer;
use super::GenerateError;

/// `GenProcedure` no multiprocesso: as ações com `(self)`, o `self` do procedimento e a
/// definição `Nome(self) == l1(self) \\/ ...`.
pub(super) fn gen_procedures(
    w: &mut Writer,
    ast: &Ast,
    env: &Env<'_>,
) -> Result<(), GenerateError> {
    let proc_vars = env.proc_vars;
    let self_expr = self_token();
    let mut names = BTreeSet::new();
    for process in ast.procs.iter().filter(|one| one.eq_or_in != "=") {
        names.extend(process.decls.iter().map(|decl| decl.var.clone()));
    }
    names.extend(proc_vars.iter().cloned());
    let sub = Subscript::new(names, &self_expr);
    let scope = Scope {
        set_vars: env.locals,
        proc_vars,
        self_expr: Some(&self_expr),
    };
    for proc in &ast.prcds {
        let mut actions = Vec::new();
        for action in explode::lower(&proc.body, false, &ast.prcds, "Error", Some(&proc.name))? {
            let head = format!("{}(self)", action.label);
            let action = Action {
                label: action.label.clone(),
                stmts: sub.stmts(&action.stmts),
            };
            gen_action(w, &action, env.vars, &head, &scope)?;
            actions.push(Action {
                label: action.label,
                stmts: Vec::new(),
            });
        }
        gen_definition(w, &proc.name, "(self)", &actions);
    }
    Ok(())
}

/// O `self` do procedimento no multiprocesso: sempre o token `self` (o `Self("procedure")`).
fn self_token() -> Expr {
    Expr::new(vec![vec![Token::new("self", 0, IDENT)]])
}

/// A tabela de procedimentos: o `PcalSymTab` no que o `Explode` precisa (params, decls, `iPC`).
pub(super) struct Table<'a> {
    procs: &'a [Procedure],
    /// O \`currentProcedure\` do \`ExplodeProcedure\`: o dono de um \`return\` vindo de macro.
    current: Option<&'a str>,
}

impl<'a> Table<'a> {
    /// A tabela do corpo de um procedimento.
    pub(super) fn with_current(procs: &'a [Procedure], current: Option<&'a str>) -> Table<'a> {
        Table { procs, current }
    }

    /// O \`from\` de um \`return\`: o \`null\` que a macro deixou vira o procedimento corrente.
    fn from(&self, from: &str) -> Result<String, GenerateError> {
        if from != "null" {
            return Ok(from.to_string());
        }
        self.current
            .map(|one| one.to_string())
            .ok_or(GenerateError::Unsupported("return fora de procedimento"))
    }

    fn find(&self, name: &str) -> Result<&'a Procedure, GenerateError> {
        self.procs
            .iter()
            .find(|one| one.name == name)
            .ok_or(GenerateError::Unsupported(
                "call de procedimento desconhecido",
            ))
    }
}

/// A primeira posição de controle do procedimento (o `iPC` do `PcalSymTab`).
pub(super) fn i_pc(proc: &Procedure) -> String {
    proc.body
        .first()
        .map(|labelled| labelled.label.clone())
        .unwrap_or_else(|| "Error".to_string())
}

/// `ExplodeCall`: empilha o registro da chamada, passa os argumentos, inicializa as locais e
/// salta para o primeiro rótulo do procedimento chamado.
pub(super) fn call(
    table: &Table<'_>,
    to: &str,
    args: &[Expr],
    next: &str,
) -> Result<Vec<Stmt>, GenerateError> {
    let target = table.find(to)?;
    let record = push_record(
        to,
        &string_token(next),
        &target.decls,
        &target.params,
        &tokens(vec![("stack", ADDED)]),
    );
    let mut assigns = vec![assign("stack", record)];
    assigns.extend(arguments(target, args)?);
    let mut stmts = vec![Stmt::Assignment { ass: assigns }];
    stmts.extend(inits(target));
    stmts.push(goto(&i_pc(target)));
    Ok(stmts)
}

/// `ExplodeCallReturn`: a chamada de cauda reaproveita o registro do topo (o retorno já está
/// no `pc` dele) em vez de empilhar outro.
pub(super) fn call_return(
    table: &Table<'_>,
    from: &str,
    to: &str,
    args: &[Expr],
) -> Result<Vec<Stmt>, GenerateError> {
    let from = table.from(from)?;
    let caller = table.find(&from)?;
    let target = table.find(to)?;
    let mut assigns = Vec::new();
    if from != to {
        for decl in &caller.decls {
            assigns.push(assign(&decl.var, head(&decl.var)));
        }
        let record = push_record(to, &head("pc"), &target.decls, &target.params, &tail());
        assigns.push(assign("stack", record));
    }
    assigns.extend(arguments(target, args)?);
    let mut stmts = Vec::new();
    if !assigns.is_empty() {
        stmts.push(Stmt::Assignment { ass: assigns });
    }
    stmts.extend(inits(target));
    stmts.push(goto(&i_pc(target)));
    Ok(stmts)
}

/// `ExplodeReturn`: volta o `pc`, as locais e os parâmetros do topo da pilha e desempilha.
pub(super) fn ret(table: &Table<'_>, from: &str) -> Result<Vec<Stmt>, GenerateError> {
    let from = table.from(from)?;
    let proc = table.find(&from)?;
    let mut stmts = vec![Stmt::Assignment {
        ass: vec![assign("pc", head("pc"))],
    }];
    for decl in proc.decls.iter().chain(proc.params.iter()) {
        stmts.push(Stmt::Assignment {
            ass: vec![assign(&decl.var, head(&decl.var))],
        });
    }
    stmts.push(Stmt::Assignment {
        ass: vec![assign("stack", tail())],
    });
    Ok(stmts)
}

/// Os `p := argumento` da chamada, na ordem dos parâmetros.
fn arguments(target: &Procedure, args: &[Expr]) -> Result<Vec<Assign>, GenerateError> {
    if target.params.len() != args.len() {
        return Err(GenerateError::Unsupported(
            "call com número errado de argumentos",
        ));
    }
    Ok(target
        .params
        .iter()
        .zip(args)
        .map(|(param, value)| assign(&param.var, value.clone()))
        .collect())
}

/// As locais do procedimento chamado voltando ao valor inicial (`v := 42`).
fn inits(target: &Procedure) -> Vec<Stmt> {
    target
        .decls
        .iter()
        .map(|decl| Stmt::Assignment {
            ass: vec![assign(&decl.var, decl.val.clone())],
        })
        .collect()
}

/// O corpo de um `Assign` de uma variável sem subscrito.
fn assign(var: &str, rhs: Expr) -> Assign {
    Assign {
        var: var.to_string(),
        sub: Expr::default(),
        rhs,
        line: 0,
        col: 0,
    }
}

/// `Head(stack).<field>` (todos os tokens na coluna 0: o `normalize` do jar não os separa).
fn head(field: &str) -> Expr {
    compact(vec![
        ("Head", IDENT),
        ("(", BUILTIN),
        ("stack", ADDED),
        (")", BUILTIN),
        (".", BUILTIN),
        (field, IDENT),
    ])
}

/// `Tail(stack)`.
fn tail() -> Expr {
    compact(vec![
        ("Tail", IDENT),
        ("(", BUILTIN),
        ("stack", ADDED),
        (")", BUILTIN),
    ])
}

/// `pc := next` (o `UpdatePC`).
pub(super) fn goto(next: &str) -> Stmt {
    Stmt::Assignment {
        ass: vec![assign("pc", string_token(next))],
    }
}

/// `<< [ procedure |-> "to", pc |-> <pc>, decl... ] >> \o <push>`.
fn push_record(to: &str, pc: &Expr, decls: &[Decl], params: &[Decl], pushed: &Expr) -> Expr {
    let mut second: Vec<(String, u8)> =
        vec![("pc".to_string(), IDENT), ("|->".to_string(), BUILTIN)];
    for token in pc.lines.first().cloned().unwrap_or_default() {
        second.push((token.text, token.kind));
    }
    let mut lines: Vec<Vec<(String, u8)>> = vec![
        vec![
            ("<<".to_string(), BUILTIN),
            ("[".to_string(), BUILTIN),
            ("procedure".to_string(), IDENT),
            ("|->".to_string(), BUILTIN),
            (to.to_string(), STRING),
            (",".to_string(), BUILTIN),
        ],
        second,
    ];
    for decl in decls.iter().chain(params.iter()) {
        lines
            .last_mut()
            .expect("linha do registro")
            .push((",".to_string(), BUILTIN));
        lines.push(vec![
            (decl.var.clone(), IDENT),
            ("|->".to_string(), BUILTIN),
            (decl.var.clone(), IDENT),
        ]);
    }
    let mut last = lines.pop().expect("última linha do registro");
    last.push(("]".to_string(), BUILTIN));
    last.push((">>".to_string(), BUILTIN));
    lines.push(last);
    let mut op: Vec<(String, u8)> = vec![("\\o".to_string(), BUILTIN)];
    for token in pushed.lines.first().cloned().unwrap_or_default() {
        op.push((token.text, token.kind));
    }
    lines.push(op);
    normalize(pretty(lines))
}

/// `MakeNewStackTopExprPretty`: as colunas do registro da pilha.
fn pretty(lines: Vec<Vec<(String, u8)>>) -> Expr {
    let count = lines.len();
    let mut out = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let mut next = if index == 0 || index + 1 == count {
            1
        } else {
            6
        };
        let mut tokens = Vec::new();
        for (text, kind) in line {
            let mut column = next;
            let width = if *kind == STRING {
                text.chars().count() + 2
            } else {
                text.chars().count()
            };
            next += width;
            match text.as_str() {
                "|->" => {
                    column += 1;
                    if column < 16 {
                        column = 16;
                    }
                    next = column + 5;
                }
                "[" | "<<" => next += 1,
                "]" | ">>" => {
                    column += 1;
                    next += 1;
                }
                "\\o" => {
                    column += 1;
                    next += 2;
                }
                _ => {}
            }
            tokens.push(Token::new(text.clone(), column, *kind));
        }
        out.push(tokens);
    }
    Expr::new(out)
}

/// `TLAExpr.normalize`: tira o menor começo de linha de todas as colunas.
pub(super) fn normalize(mut expr: Expr) -> Expr {
    while expr
        .lines
        .first()
        .map(|line| line.is_empty())
        .unwrap_or(false)
    {
        expr.lines.remove(0);
    }
    while expr
        .lines
        .last()
        .map(|line| line.is_empty())
        .unwrap_or(false)
    {
        expr.lines.pop();
    }
    let min = expr
        .lines
        .iter()
        .filter_map(|line| line.first().map(|token| token.column))
        .min()
        .unwrap_or(0);
    for line in &mut expr.lines {
        for token in line {
            token.column -= min;
        }
    }
    expr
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

/// Uma cadeia como expressão de uma linha.
fn string_token(text: &str) -> Expr {
    Expr::new(vec![vec![Token::new(text, 0, STRING)]])
}

/// Uma expressão de uma linha com todos os tokens na coluna 0 (o `BuiltInToken` do jar).
fn compact(items: Vec<(&str, u8)>) -> Expr {
    Expr::new(vec![items
        .into_iter()
        .map(|(text, kind)| Token::new(text, 0, kind))
        .collect()])
}
