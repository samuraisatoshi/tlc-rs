//! `PcalSymTab.Disambiguate` + `PcalFixIDs.Fix`: os nomes que colidem viram `x_` e o AST é
//! renomeado antes do `Explode`. As linhas `\* ... changed to ...` abrem o bloco de tradução.

use crate::ast::{Ast, Clause, Decl, Labelled, Procedure, Process, Stmt};
use crate::expr::Expr;
use crate::token::IDENT;

/// Os tipos de símbolo do `PcalSymTab`, na ordem que decide a prioridade do nome novo.
const GLOBAL: u8 = 0;
const LABEL: u8 = 1;
const PROCEDURE: u8 = 2;
const PROCESS: u8 = 3;
const PROCESSVAR: u8 = 4;
const PROCEDUREVAR: u8 = 5;
const PARAMETER: u8 = 6;
const NUM_VTYPES: u8 = 7;

/// `PcalSymTab.vtypeName`.
const VTYPE_NAME: [&str; 7] = [
    "Global variable",
    "Label",
    "Procedure",
    "Process",
    "Process variable",
    "Procedure variable",
    "Parameter",
];

/// Uma entrada do `PcalSymTab`.
struct Entry {
    vtype: u8,
    id: String,
    context: String,
    ctype: String,
    line: usize,
    col: usize,
    use_this: String,
}

/// A tabela de símbolos e o relatório do `Disambiguate`.
pub(super) struct SymTab {
    entries: Vec<Entry>,
}

/// Renomeia o AST e devolve as linhas `\* ... changed to ...` na ordem do jar.
pub(super) fn fix(ast: &Ast) -> (Ast, Vec<String>) {
    let mut st = SymTab::build(ast);
    let report = st.disambiguate();
    let mut renamed = ast.clone();
    fix_ast(&mut renamed, &st);
    (renamed, report)
}

impl SymTab {
    /// `PcalSymTab(AST)`: `pc`, `stack`, as declarações, os procedimentos e o corpo.
    fn build(ast: &Ast) -> SymTab {
        let mut st = SymTab {
            entries: Vec::new(),
        };
        st.insert(GLOBAL, "pc", "", "", 0, 0);
        if !ast.prcds.is_empty() {
            st.insert(GLOBAL, "stack", "", "", 0, 0);
        }
        for decl in &ast.decls {
            st.extract_decl(decl, "");
        }
        for proc in &ast.prcds {
            st.extract_procedure(proc);
        }
        if ast.procs.is_empty() {
            for labelled in &ast.body {
                st.extract_labelled(labelled, "", "");
            }
        } else {
            for process in &ast.procs {
                st.extract_process(process);
            }
        }
        st
    }

    /// `InsertSym`: só entra o que não conflita com um global nem com o mesmo contexto.
    fn insert(
        &mut self,
        vtype: u8,
        id: &str,
        context: &str,
        ctype: &str,
        line: usize,
        col: usize,
    ) -> bool {
        if matches!(vtype, PROCEDUREVAR | PROCESSVAR | PARAMETER) {
            if self.find_typed(GLOBAL, id, "").is_some() {
                return false;
            }
            if self.find_any(id, context).is_some() {
                return false;
            }
        } else if self.find_typed(vtype, id, context).is_some() {
            return false;
        }
        self.entries.push(Entry {
            vtype,
            id: id.to_string(),
            context: context.to_string(),
            ctype: ctype.to_string(),
            line,
            col,
            use_this: id.to_string(),
        });
        true
    }

    /// `FindSym(type, id, context)`: o primeiro com o tipo, o nome e o contexto.
    fn find_typed(&self, vtype: u8, id: &str, context: &str) -> Option<usize> {
        self.entries
            .iter()
            .position(|one| one.vtype == vtype && one.id == id && one.context == context)
    }

    /// `FindSym(id, context)`: o primeiro com o nome e o contexto, de qualquer tipo.
    fn find_any(&self, id: &str, context: &str) -> Option<usize> {
        self.entries
            .iter()
            .position(|one| one.id == id && one.context == context)
    }

    /// `UseThis(type, id, context)`.
    fn use_this(&self, vtype: u8, id: &str, context: &str) -> String {
        match self.find_typed(vtype, id, context) {
            Some(index) => self.entries[index].use_this.clone(),
            None => id.to_string(),
        }
    }

    /// `UseThisVar`: só renomeia o que achou no contexto se for variável (não rótulo).
    fn use_this_var(&self, id: &str, context: &str) -> String {
        let Some(index) = self.find_any(id, context) else {
            return id.to_string();
        };
        let entry = &self.entries[index];
        if matches!(entry.vtype, GLOBAL | PROCESSVAR | PROCEDUREVAR | PARAMETER) {
            entry.use_this.clone()
        } else {
            id.to_string()
        }
    }

    /// `Ambiguous`: algum outro símbolo já responde por este nome.
    fn ambiguous(&self, index: usize) -> bool {
        let target = &self.entries[index].use_this;
        self.entries
            .iter()
            .filter(|one| &one.use_this == target)
            .count()
            > 1
    }

    /// `Disambiguate`: por tipo, na ordem de inserção, sufixo `_` e depois o contexto.
    fn disambiguate(&mut self) -> Vec<String> {
        let mut report = Vec::new();
        for vtype in 0..=NUM_VTYPES {
            for index in 0..self.entries.len() {
                if self.entries[index].vtype != vtype {
                    continue;
                }
                self.entries[index].use_this = self.entries[index].id.clone();
                let mut suffix = 0;
                while vtype > 0 && self.ambiguous(index) {
                    suffix += 1;
                    let context: Vec<char> = self.entries[index].context.chars().collect();
                    let current = self.entries[index].use_this.clone();
                    self.entries[index].use_this = if suffix == 1 {
                        format!("{current}_")
                    } else if suffix > context.len() + 1 {
                        format!("{current}{vtype}")
                    } else {
                        format!("{current}{}", context[suffix - 2])
                    };
                }
                let entry = &self.entries[index];
                if entry.id != entry.use_this {
                    report.push(entry.report());
                }
            }
        }
        report
    }

    fn extract_decl(&mut self, decl: &Decl, context: &str) {
        let vtype = if context.is_empty() {
            GLOBAL
        } else {
            PROCESSVAR
        };
        self.insert(vtype, &decl.var, context, "process", decl.line, decl.col);
    }

    fn extract_procedure(&mut self, proc: &Procedure) {
        self.insert(PROCEDURE, &proc.name, "", "procedure", 0, 0);
        for decl in &proc.decls {
            self.insert(
                PROCEDUREVAR,
                &decl.var,
                &proc.name,
                "procedure",
                decl.line,
                decl.col,
            );
        }
        for param in &proc.params {
            self.insert(
                PARAMETER,
                &param.var,
                &proc.name,
                "procedure",
                param.line,
                param.col,
            );
        }
        for labelled in &proc.body {
            self.extract_labelled(labelled, &proc.name, "procedure");
        }
    }

    fn extract_process(&mut self, process: &Process) {
        self.insert(PROCESS, &process.name, "", "process", 0, 0);
        for decl in &process.decls {
            self.insert(
                PROCESSVAR,
                &decl.var,
                &process.name,
                "process",
                decl.line,
                decl.col,
            );
        }
        for labelled in &process.body {
            self.extract_labelled(labelled, &process.name, "process");
        }
    }

    fn extract_labelled(&mut self, labelled: &Labelled, context: &str, ctype: &str) {
        self.insert(
            LABEL,
            &labelled.label,
            context,
            ctype,
            labelled.line,
            labelled.col,
        );
        for stmt in &labelled.stmts {
            self.extract_stmt(stmt, context, ctype);
        }
    }

    fn extract_stmt(&mut self, stmt: &Stmt, context: &str, ctype: &str) {
        match stmt {
            Stmt::While {
                lab_do, unlab_do, ..
            } => {
                for one in unlab_do {
                    self.extract_stmt(one, context, ctype);
                }
                for one in lab_do {
                    self.extract_labelled(one, context, ctype);
                }
            }
            Stmt::If { then, els, .. } => {
                for one in then.iter().chain(els) {
                    self.extract_stmt(one, context, ctype);
                }
            }
            Stmt::With { do_, .. } => {
                for one in do_ {
                    self.extract_stmt(one, context, ctype);
                }
            }
            Stmt::LabelIf {
                unlab_then,
                lab_then,
                unlab_else,
                lab_else,
                ..
            } => {
                for one in unlab_then.iter().chain(unlab_else) {
                    self.extract_stmt(one, context, ctype);
                }
                for one in lab_then.iter().chain(lab_else) {
                    self.extract_labelled(one, context, ctype);
                }
            }
            Stmt::Either { ors } => {
                for or in ors {
                    for one in or {
                        self.extract_stmt(one, context, ctype);
                    }
                }
            }
            Stmt::LabelEither { clauses } => {
                for clause in clauses {
                    self.extract_clause(clause, context, ctype);
                }
            }
            _ => {}
        }
    }

    fn extract_clause(&mut self, clause: &Clause, context: &str, ctype: &str) {
        for one in &clause.unlab_or {
            self.extract_stmt(one, context, ctype);
        }
        for one in &clause.lab_or {
            self.extract_labelled(one, context, ctype);
        }
    }
}

impl Entry {
    /// A linha que o `Disambiguate` grava no `disambiguateReport`.
    fn report(&self) -> String {
        let of = if self.context.is_empty() {
            String::new()
        } else {
            format!(" of {} {}", self.ctype, self.context)
        };
        format!(
            "\\* {} {}{} at line {} col {} changed to {}",
            VTYPE_NAME[self.vtype as usize], self.id, of, self.line, self.col, self.use_this
        )
    }
}

/// `PcalFixIDs.Fix`.
fn fix_ast(ast: &mut Ast, st: &SymTab) {
    for decl in &mut ast.decls {
        fix_decl(decl, "", st);
    }
    for proc in &mut ast.prcds {
        fix_procedure(proc, st);
    }
    if ast.procs.is_empty() {
        for labelled in &mut ast.body {
            fix_labelled(labelled, "", st);
        }
    } else {
        for process in &mut ast.procs {
            fix_process(process, st);
        }
    }
}

fn fix_procedure(proc: &mut Procedure, st: &SymTab) {
    for decl in &mut proc.decls {
        fix_decl(decl, &proc.name, st);
    }
    for param in &mut proc.params {
        fix_decl(param, &proc.name, st);
    }
    for labelled in &mut proc.body {
        fix_labelled(labelled, &proc.name, st);
    }
    for label in proc
        .plus_labels
        .iter_mut()
        .chain(proc.minus_labels.iter_mut())
    {
        *label = st.use_this(LABEL, label, &proc.name);
    }
    proc.name = st.use_this(PROCEDURE, &proc.name, "");
}

fn fix_process(process: &mut Process, st: &SymTab) {
    for decl in &mut process.decls {
        fix_decl(decl, &process.name, st);
    }
    for labelled in &mut process.body {
        fix_labelled(labelled, &process.name, st);
    }
    for label in process
        .plus_labels
        .iter_mut()
        .chain(process.minus_labels.iter_mut())
    {
        *label = st.use_this(LABEL, label, &process.name);
    }
    process.name = st.use_this(PROCESS, &process.name, "");
}

/// `FixVarDecl`/`FixPVarDecl`.
fn fix_decl(decl: &mut Decl, context: &str, st: &SymTab) {
    decl.var = st.use_this_var(&decl.var, context);
    fix_expr(&mut decl.val, context, st);
}

/// `FixLabeledStmt`.
fn fix_labelled(labelled: &mut Labelled, context: &str, st: &SymTab) {
    labelled.label = st.use_this(LABEL, &labelled.label, context);
    for stmt in &mut labelled.stmts {
        fix_stmt(stmt, context, st);
    }
}

fn fix_stmt(stmt: &mut Stmt, context: &str, st: &SymTab) {
    match stmt {
        Stmt::Assignment { ass } => {
            for one in ass {
                one.var = st.use_this_var(&one.var, context);
                fix_expr(&mut one.sub, context, st);
                fix_expr(&mut one.rhs, context, st);
            }
        }
        Stmt::If { test, then, els } => {
            fix_expr(test, context, st);
            for one in then.iter_mut().chain(els.iter_mut()) {
                fix_stmt(one, context, st);
            }
        }
        Stmt::LabelIf {
            test,
            unlab_then,
            lab_then,
            unlab_else,
            lab_else,
        } => {
            fix_expr(test, context, st);
            for one in unlab_then.iter_mut().chain(unlab_else.iter_mut()) {
                fix_stmt(one, context, st);
            }
            for one in lab_then.iter_mut().chain(lab_else.iter_mut()) {
                fix_labelled(one, context, st);
            }
        }
        Stmt::While {
            test,
            lab_do,
            unlab_do,
        } => {
            fix_expr(test, context, st);
            for one in unlab_do.iter_mut() {
                fix_stmt(one, context, st);
            }
            for one in lab_do.iter_mut() {
                fix_labelled(one, context, st);
            }
        }
        Stmt::Either { ors } => {
            for or in ors {
                for one in or {
                    fix_stmt(one, context, st);
                }
            }
        }
        Stmt::LabelEither { clauses } => {
            for clause in clauses {
                for one in &mut clause.unlab_or {
                    fix_stmt(one, context, st);
                }
                for one in &mut clause.lab_or {
                    fix_labelled(one, context, st);
                }
            }
        }
        Stmt::With { exp, do_, .. } => {
            fix_expr(exp, context, st);
            for one in do_ {
                fix_stmt(one, context, st);
            }
        }
        Stmt::When { exp } | Stmt::Print { exp } | Stmt::Assert { exp, .. } => {
            fix_expr(exp, context, st);
        }
        Stmt::Skip => {}
        Stmt::Call {
            return_to,
            to,
            args,
        } => {
            *return_to = st.use_this(PROCEDURE, return_to, context);
            *to = st.use_this(PROCEDURE, to, context);
            for arg in args {
                fix_expr(arg, context, st);
            }
        }
        Stmt::CallReturn { from, to, args } => {
            *from = st.use_this(PROCEDURE, from, context);
            *to = st.use_this(PROCEDURE, to, context);
            for arg in args {
                fix_expr(arg, context, st);
            }
        }
        Stmt::CallGoto { after, to, args } => {
            *after = st.use_this(PROCEDURE, after, context);
            *to = st.use_this(PROCEDURE, to, context);
            for arg in args {
                fix_expr(arg, context, st);
            }
        }
        Stmt::Goto { to } => *to = st.use_this(LABEL, to, context),
        Stmt::Return { from } => *from = st.use_this(PROCEDURE, from, context),
    }
}

/// `FixExpr`: troca o texto de cada `IDENT` pelo nome desambiguado e empurra o resto da linha
/// (o `substituteAt` do jar mantém o espaço entre o token trocado e o seguinte).
fn fix_expr(expr: &mut Expr, context: &str, st: &SymTab) {
    for line in &mut expr.lines {
        let mut shift = 0isize;
        for token in line {
            token.column = (token.column as isize + shift) as usize;
            if token.kind != IDENT {
                continue;
            }
            let renamed = st.use_this_var(&token.text, context);
            if renamed == token.text {
                continue;
            }
            shift += renamed.chars().count() as isize - token.text.chars().count() as isize;
            token.text = renamed;
        }
    }
}
