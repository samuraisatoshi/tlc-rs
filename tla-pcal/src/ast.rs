//! O AST do algoritmo PlusCal, no formato que o `pcal.trans -writeAST` grava.
//!
//! O dump segue o `AST.toString` do jar. A comparação da régua normaliza o texto (remove
//! espaço fora das cadeias), então o impressor daqui emite a mesma sequência de tokens em forma
//! compacta.

use crate::expr::Expr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ast {
    pub kind: String,
    pub name: String,
    pub decls: Vec<Decl>,
    pub defs: Expr,
    pub prcds: Vec<Procedure>,
    pub procs: Vec<Process>,
    /// O corpo do algoritmo uniprocesso (vazio no multiprocesso).
    pub body: Vec<Labelled>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decl {
    pub var: String,
    pub eq_or_in: String,
    pub val: Expr,
    /// A linha e a coluna 1-based do nome (o `AST.line`/`AST.col` do jar).
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labelled {
    pub label: String,
    /// A linha e a coluna do primeiro comando (o `line`/`col` do `LabeledStmt`).
    pub line: usize,
    pub col: usize,
    pub stmts: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Procedure {
    pub name: String,
    pub minus_labels: Vec<String>,
    pub plus_labels: Vec<String>,
    pub procedures_called: Vec<String>,
    pub params: Vec<Decl>,
    pub decls: Vec<Decl>,
    pub body: Vec<Labelled>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Process {
    pub name: String,
    pub fairness: String,
    pub minus_labels: Vec<String>,
    pub plus_labels: Vec<String>,
    pub procedures_called: Vec<String>,
    pub eq_or_in: String,
    pub id: Expr,
    pub decls: Vec<Decl>,
    pub body: Vec<Labelled>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clause {
    pub unlab_or: Vec<Stmt>,
    pub lab_or: Vec<Labelled>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stmt {
    Assignment {
        ass: Vec<Assign>,
    },
    If {
        test: Expr,
        then: Vec<Stmt>,
        els: Vec<Stmt>,
    },
    LabelIf {
        test: Expr,
        unlab_then: Vec<Stmt>,
        lab_then: Vec<Labelled>,
        unlab_else: Vec<Stmt>,
        lab_else: Vec<Labelled>,
    },
    While {
        test: Expr,
        lab_do: Vec<Labelled>,
        unlab_do: Vec<Stmt>,
    },
    Either {
        ors: Vec<Vec<Stmt>>,
    },
    LabelEither {
        clauses: Vec<Clause>,
    },
    With {
        var: String,
        eq_or_in: String,
        exp: Expr,
        do_: Vec<Stmt>,
    },
    When {
        exp: Expr,
    },
    Print {
        exp: Expr,
    },
    Assert {
        exp: Expr,
        /// A linha e a coluna do `assert` no algoritmo: o texto da mensagem de falha.
        line: usize,
        col: usize,
        /// A chamada de macro que trouxe o `assert` (`macroLine`/`macroCol`, 0 se não veio).
        macro_line: usize,
        macro_col: usize,
    },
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assign {
    pub var: String,
    pub sub: Expr,
    pub rhs: Expr,
    /// A linha e a coluna do token que precede o nome (o `SingleAssign.line/col` do jar, que é o
    /// `curTokLine`/`curTokCol` de antes do nome, mais 1). Zero no nó sintetizado pelo port.
    pub line: usize,
    pub col: usize,
}

impl Ast {
    /// O `Ast.toString` do jar com o layout dele (`pcal/AST.java`).
    pub fn dump(&self) -> String {
        crate::print::ast(self)
    }
}

#[cfg(test)]
mod tests;
