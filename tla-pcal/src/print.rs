//! O impressor do AST com o layout do jar, e não só a sequência de tokens.
//!
//! Porte de pcal/AST.java (toString de cada nó) e do estado de indentação global
//! (indentDepth/curIndent[], AST.java:957-991). O texto depende da ordem das chamadas
//! Indent/EndIndent/NewLine, então o escritor reproduz cada '+' da concatenação Java.

use crate::ast::{Assign, Ast, Clause, Decl, Labelled, Procedure, Process, Stmt};
use crate::expr::Expr;

/// O estado de AST.curIndent[]: a coluna da indentação corrente em cada profundidade.
struct Writer {
    text: String,
    indent: Vec<usize>,
}

impl Writer {
    fn new() -> Writer {
        Writer {
            text: String::new(),
            indent: vec![0],
        }
    }

    /// Indent(str): empilha curIndent[depth] + str.length() e escreve str.
    fn indent(&mut self, str: &str) {
        let next = self.indent.last().copied().unwrap_or(0) + str.len();
        self.indent.push(next);
        self.text.push_str(str);
    }

    /// EndIndent(): desempilha; não escreve nada.
    fn end_indent(&mut self) {
        if self.indent.len() > 1 {
            self.indent.pop();
        }
    }

    /// NewLine(): quebra de linha e a indentação da profundidade corrente.
    fn new_line(&mut self) {
        self.text.push('\n');
        let width = self.indent.last().copied().unwrap_or(0);
        for _ in 0..width {
            self.text.push(' ');
        }
    }

    fn raw(&mut self, str: &str) {
        self.text.push_str(str);
    }
}

/// Ast.toString() como o -writeAST do jar grava (sem a moldura do módulo).
pub fn ast(ast: &Ast) -> String {
    let mut writer = Writer::new();
    match ast.kind.as_str() {
        "multiprocess" => multiprocess(&mut writer, ast),
        _ => uniprocess(&mut writer, ast),
    }
    writer.text
}

/// AST.Uniprocess.toString (AST.java:233-260).
fn uniprocess(w: &mut Writer, ast: &Ast) {
    w.indent("");
    w.raw("[type     |-> \"uniprocess\", ");
    w.new_line();
    w.raw(&format!(" name  |-> \"{}\", ", ast.name));
    w.new_line();
    w.indent(" decls  |-> ");
    seq(w, &ast.decls, decl);
    w.raw(",");
    w.end_indent();
    w.new_line();
    w.indent(" defs   |-> ");
    w.raw(&ast.defs.dump());
    w.raw(",");
    w.end_indent();
    w.new_line();
    w.indent(" prcds  |-> ");
    seq(w, &ast.prcds, procedure);
    w.raw(",");
    w.end_indent();
    w.new_line();
    w.indent(" body  |-> ");
    seq(w, &ast.body, labelled);
    w.raw("]");
    w.end_indent();
    w.end_indent();
}

/// AST.Multiprocess.toString (AST.java:271-297): os rótulos têm um espaço só.
fn multiprocess(w: &mut Writer, ast: &Ast) {
    w.indent("");
    w.raw("[type    |-> \"multiprocess\", ");
    w.new_line();
    w.raw(&format!(" name  |-> \"{}\", ", ast.name));
    w.new_line();
    w.indent(" decls |-> ");
    seq(w, &ast.decls, decl);
    w.raw(",");
    w.end_indent();
    w.new_line();
    w.indent(" defs  |-> ");
    w.raw(&ast.defs.dump());
    w.raw(",");
    w.end_indent();
    w.new_line();
    w.indent(" prcds |-> ");
    seq(w, &ast.prcds, procedure);
    w.raw(",");
    w.end_indent();
    w.new_line();
    w.indent(" procs |-> ");
    seq(w, &ast.procs, process);
    w.raw("]");
    w.end_indent();
    w.end_indent();
}

/// AST.Procedure.toString a partir da 1.5 (AST.java:349-363).
fn procedure(w: &mut Writer, node: &Procedure) {
    w.indent("");
    w.raw(&format!("[name   |-> \"{}\", ", node.name));
    w.new_line();
    w.raw("minusLabels |-> ");
    quoted_seq(w, &node.minus_labels);
    w.raw(", plusLabels |->");
    quoted_seq(w, &node.plus_labels);
    w.raw(", proceduresCalled |->");
    quoted_seq(w, &node.procedures_called);
    w.raw(",");
    w.new_line();
    w.indent(" params |-> ");
    seq(w, &node.params, decl);
    w.raw(",");
    w.end_indent();
    w.new_line();
    w.indent(" decls  |-> ");
    seq(w, &node.decls, decl);
    w.raw(",");
    w.end_indent();
    w.new_line();
    w.indent(" body   |-> ");
    seq(w, &node.body, labelled);
    w.raw("]");
    w.end_indent();
    w.end_indent();
}

/// AST.Process.toString a partir da 1.5 (AST.java:421-439).
fn process(w: &mut Writer, node: &Process) {
    w.indent("");
    w.raw(&format!("[name   |-> \"{}\",", node.name));
    w.new_line();
    w.raw(&format!(
        " fairness |-> \"{}\", minusLabels |-> ",
        node.fairness
    ));
    quoted_seq(w, &node.minus_labels);
    w.raw(", plusLabels |->");
    quoted_seq(w, &node.plus_labels);
    w.raw(", proceduresCalled |->");
    quoted_seq(w, &node.procedures_called);
    w.raw(",");
    w.new_line();
    w.raw(&format!(" eqOrIn |-> {},", eq_or_in(&node.eq_or_in)));
    w.new_line();
    w.raw(" id     |-> ");
    w.raw(&node.id.dump());
    w.raw(",");
    w.new_line();
    w.indent(" decls  |-> ");
    seq(w, &node.decls, decl);
    w.raw(",");
    w.end_indent();
    w.new_line();
    w.indent(" body   |-> ");
    seq(w, &node.body, labelled);
    w.raw("]");
    w.end_indent();
    w.end_indent();
}

/// AST.VarDecl.toString (AST.java:448-456); o PVarDecl do jar sai igual (isEq fixo).
fn decl(w: &mut Writer, node: &Decl) {
    w.indent("");
    w.raw(&format!(
        "[var |-> \"{}\", eqOrIn |-> {}, val |-> {}]",
        node.var,
        eq_or_in(&node.eq_or_in),
        node.val.dump()
    ));
    w.end_indent();
}

/// AST.LabeledStmt.toString (AST.java:497-505).
fn labelled(w: &mut Writer, node: &Labelled) {
    w.indent("");
    w.raw(&format!("[label |-> \"{}\",", node.label));
    w.new_line();
    w.indent(" stmts |-> ");
    seq(w, &node.stmts, stmt);
    w.raw("]");
    w.end_indent();
    w.end_indent();
}

/// AST.Clause.toString (AST.java:785-795): o primeiro Indent é literal, sem rótulo.
fn clause(w: &mut Writer, node: &Clause) {
    w.indent("");
    w.indent("[unlabOr |-> ");
    seq(w, &node.unlab_or, stmt);
    w.raw(",");
    w.end_indent();
    w.new_line();
    w.indent(" labOr   |-> ");
    seq(w, &node.lab_or, labelled);
    w.raw("]");
    w.end_indent();
    w.new_line();
    w.end_indent();
}

/// Um toString por variante de AST.Stmt (AST.java:514-877).
fn stmt(w: &mut Writer, node: &Stmt) {
    match node {
        Stmt::Assignment { ass } => {
            w.indent("");
            w.raw("[type |-> \"assignment\",");
            w.new_line();
            w.indent(" ass  |-> ");
            seq(w, ass, assign);
            w.raw("]");
            w.end_indent();
            w.end_indent();
        }
        Stmt::If { test, then, els } => {
            w.indent("");
            w.raw("[type    |-> \"if\", ");
            w.new_line();
            w.raw(" test    |-> ");
            w.raw(&test.dump());
            w.raw(",");
            w.new_line();
            w.indent(" then |-> ");
            seq(w, then, stmt);
            w.raw(",");
            w.end_indent();
            w.new_line();
            w.indent(" else |-> ");
            seq(w, els, stmt);
            w.raw("]");
            w.end_indent();
            w.end_indent();
        }
        Stmt::LabelIf {
            test,
            unlab_then,
            lab_then,
            unlab_else,
            lab_else,
        } => {
            w.indent("");
            w.raw("[type      |-> \"labelIf\",");
            w.new_line();
            w.raw(" test      |-> ");
            w.raw(&test.dump());
            w.raw(",");
            w.new_line();
            w.indent(" unlabThen |-> ");
            seq(w, unlab_then, stmt);
            w.raw(",");
            w.end_indent();
            w.new_line();
            w.indent(" labThen   |-> ");
            seq(w, lab_then, labelled);
            w.raw(",");
            w.end_indent();
            w.new_line();
            w.indent(" unlabElse |-> ");
            seq(w, unlab_else, stmt);
            w.raw(",");
            w.end_indent();
            w.new_line();
            w.indent(" labElse   |-> ");
            seq(w, lab_else, labelled);
            w.raw("]");
            w.end_indent();
            w.new_line();
            w.end_indent();
        }
        Stmt::While {
            test,
            lab_do,
            unlab_do,
        } => {
            w.indent("");
            w.raw("[type    |-> \"while\", ");
            w.new_line();
            w.raw(" test    |-> ");
            w.raw(&test.dump());
            w.raw(",");
            w.new_line();
            w.indent(" labDo   |-> ");
            seq(w, lab_do, labelled);
            w.raw(",");
            w.end_indent();
            w.new_line();
            w.indent(" unlabDo |-> ");
            seq(w, unlab_do, stmt);
            w.raw("]");
            w.end_indent();
            w.end_indent();
        }
        Stmt::Either { ors } => {
            w.indent("");
            w.raw("[type |-> \"either\", ");
            w.new_line();
            w.indent(" ors  |-> ");
            seq_of_seqs(w, ors);
            w.raw("]");
            w.end_indent();
            w.end_indent();
        }
        Stmt::LabelEither { clauses } => {
            w.indent("");
            w.raw("[type    |-> \"labelEither\",");
            w.new_line();
            w.indent(" clauses |-> ");
            seq(w, clauses, clause);
            w.raw("]");
            w.end_indent();
            w.new_line();
            w.end_indent();
        }
        Stmt::With {
            var,
            eq_or_in: eq,
            exp,
            do_,
        } => {
            w.indent("");
            w.raw("[type   |-> \"with\", ");
            w.new_line();
            w.raw(&format!(" var    |-> \"{}\",", var));
            w.new_line();
            w.raw(&format!(" eqOrIn |-> {},", eq_or_in(eq)));
            w.new_line();
            w.raw(" exp    |-> ");
            w.raw(&exp.dump());
            w.raw(",");
            w.new_line();
            w.indent(" do     |-> ");
            seq(w, do_, stmt);
            w.raw("]");
            w.end_indent();
            w.end_indent();
        }
        Stmt::When { exp } => simple(w, "when", exp),
        Stmt::Print { exp } => simple(w, "print", exp),
        Stmt::Assert { exp, .. } => simple(w, "assert", exp),
        Stmt::Skip => {
            w.raw("[type |-> \"skip\"]");
        }
        Stmt::Call {
            return_to,
            to,
            args,
        } => {
            w.indent("");
            w.raw("[type     |-> \"call\",");
            w.new_line();
            w.raw(&format!(" returnTo |-> \"{}\",", return_to));
            w.new_line();
            w.raw(&format!(" to       |-> \"{}\",", to));
            w.new_line();
            w.indent(" args     |-> ");
            expr_seq(w, args);
            w.raw("]");
            w.end_indent();
            w.end_indent();
        }
        Stmt::CallReturn { from, to, args } => {
            w.indent("");
            w.raw("[type     |-> \"callReturn\",");
            w.new_line();
            w.raw(&format!(" from     |-> \"{}\",", from));
            w.new_line();
            w.raw(&format!(" to       |-> \"{}\",", to));
            w.new_line();
            w.indent("args     |-> ");
            expr_seq(w, args);
            w.raw("]");
            w.new_line();
            w.end_indent();
            w.end_indent();
        }
        Stmt::CallGoto { after, to, args } => {
            w.indent("");
            w.raw("[type     |-> \"callGoto\",");
            w.new_line();
            w.raw(&format!(" after    |-> \"{}\",", after));
            w.new_line();
            w.raw(&format!(" to       |-> \"{}\",", to));
            w.new_line();
            w.indent("args     |-> ");
            expr_seq(w, args);
            w.raw("]");
            w.new_line();
            w.end_indent();
            w.end_indent();
        }
        Stmt::Return { from } => {
            w.raw(&format!("[type |-> \"return\", from |-> \"{}\"]", from));
        }
        Stmt::Goto { to } => {
            w.raw(&format!("[type |-> \"goto\",  to |-> \"{}\"]", to));
        }
    }
}

/// When/PrintS/Assert têm o mesmo corpo, só muda o tipo (AST.java:673-704).
fn simple(w: &mut Writer, kind: &str, exp: &Expr) {
    w.indent("");
    w.raw(&format!("[type |-> \"{kind}\", "));
    w.new_line();
    w.raw(" exp |-> ");
    w.raw(&exp.dump());
    w.raw("]");
    w.end_indent();
}

/// AST.SingleAssign.toString (AST.java:549-555).
fn assign(w: &mut Writer, node: &Assign) {
    w.indent("");
    w.raw(&format!(
        "[lhs |-> [var |-> \"{}\", sub |-> {}],",
        node.var,
        node.sub.dump()
    ));
    w.new_line();
    w.raw(" rhs |-> ");
    w.raw(&node.rhs.dump());
    w.raw("]");
    w.end_indent();
}

/// boolToEqOrIn (AST.java:913-918): o = e o \in quotados.
fn eq_or_in(value: &str) -> String {
    if value == "\\in" {
        "\"\\\\in\"".to_string()
    } else {
        "\"=\"".to_string()
    }
}

/// VectorToSeqString (AST.java:994-1010).
fn seq<T>(w: &mut Writer, items: &[T], print: impl Fn(&mut Writer, &T)) {
    w.indent("<<");
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            w.raw(", ");
            w.new_line();
        }
        print(w, item);
    }
    w.raw(">>");
    w.end_indent();
}

/// VectorToSeqQuotedString (AST.java:1012-1028): sem quebra de linha entre elementos.
fn quoted_seq(w: &mut Writer, items: &[String]) {
    w.indent("<<");
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            w.raw(", ");
        }
        w.raw(&format!("\"{item}\""));
    }
    w.raw(">>");
    w.end_indent();
}

/// VectorOfVectorsToSeqString (AST.java:1030-1045): "<< " e " >>", com espaço.
fn seq_of_seqs(w: &mut Writer, items: &[Vec<Stmt>]) {
    w.indent("<< ");
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            w.raw(", ");
            w.new_line();
        }
        seq(w, item, stmt);
    }
    w.raw(" >>");
    w.end_indent();
}

/// Uma sequência de TLAExpr: o toString da expressão não toca a indentação.
fn expr_seq(w: &mut Writer, items: &[Expr]) {
    seq(w, items, |w, item| w.raw(&item.dump()));
}
