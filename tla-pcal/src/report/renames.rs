//! O aviso `Warning: symbols were renamed.` do `pcal.trans`.
//!
//! Porte de `pcal/PcalSymTab.java`: `PCalTLAGenerator.removeNameConflicts` monta a tabela de
//! símbolos, chama `Disambiguate` e avisa quando ele renomeou algum nome (`disambiguateReport`
//! não ficou vazio). O relatório do T09 imprime as renomeações; aqui só a condição.

use crate::ast::{Ast, Labelled, Stmt};

const GLOBAL: usize = 0;
const LABEL: usize = 1;
const PROCEDURE: usize = 2;
const PROCESS: usize = 3;
const PROCESSVAR: usize = 4;
const PROCEDUREVAR: usize = 5;
const PARAMETER: usize = 6;
/// `PcalSymTab.num_vtypes`.
const NUM_VTYPES: usize = 7;

struct Symbol {
    vtype: usize,
    id: String,
    context: String,
}

impl Symbol {
    fn new(vtype: usize, id: &str, context: &str) -> Symbol {
        Symbol {
            vtype,
            id: id.to_string(),
            context: context.to_string(),
        }
    }
}

/// `PcalSymTab.Disambiguate` com o relatório: houve alguma renomeação?
pub(crate) fn symbols_were_renamed(ast: &Ast) -> bool {
    disambiguate(&table(ast).0)
}

/// `PcalSymTab.errorReport`: cada `InsertSym`/`InsertProc`/`InsertProcess` que falha acumula a
/// mensagem do jar, e o construtor lança o relatório inteiro antes do `Disambiguate` — por isso
/// não há aviso de renomeação junto com o erro.
pub(crate) fn symbol_table_errors(ast: &Ast) -> Option<String> {
    let (_, report) = table(ast);
    (!report.is_empty()).then_some(report)
}

/// O `PcalSymTab` em construção: a tabela e o relatório de erros.
#[derive(Default)]
struct Table {
    symbols: Vec<Symbol>,
    report: String,
}

impl Table {
    /// `InsertSym`: a tabela tem o símbolo? Variável de processo, variável de procedimento e
    /// parâmetro também falham quando o nome já é global ou já existe no mesmo contexto.
    fn insert(&mut self, vtype: usize, id: &str, context: &str) -> bool {
        let duplicated = if matches!(vtype, PROCESSVAR | PROCEDUREVAR | PARAMETER) {
            self.symbols
                .iter()
                .any(|known| known.vtype == GLOBAL && known.id == id)
                || self
                    .symbols
                    .iter()
                    .any(|known| known.id == id && known.context == context)
        } else {
            self.symbols
                .iter()
                .any(|known| known.vtype == vtype && known.id == id && known.context == context)
        };
        if duplicated {
            return false;
        }
        self.symbols.push(Symbol::new(vtype, id, context));
        true
    }

    /// O texto de `errorReport`: quebra a linha, o tipo, o nome e a posição.
    fn redefined(&mut self, kind: &str, id: &str, line: usize, col: usize) {
        self.report.push_str(&format!(
            "\n{kind} {id} redefined at line {line}, column {col}"
        ));
    }
}

/// `PcalSymTab` construído: `pc`, `stack`, as declarações globais, os procedimentos com as suas
/// variáveis, parâmetros e rótulos, e os processos com as suas variáveis e rótulos. O segundo
/// valor é o `errorReport` dos nomes repetidos.
fn table(ast: &Ast) -> (Vec<Symbol>, String) {
    let mut table = Table::default();
    let _ = table.insert(GLOBAL, "pc", "");
    if !ast.prcds.is_empty() {
        let _ = table.insert(GLOBAL, "stack", "");
    }
    for decl in &ast.decls {
        if !table.insert(GLOBAL, &decl.var, "") {
            table.redefined("Global variable", &decl.var, decl.line, decl.col);
        }
    }
    for procedure in &ast.prcds {
        let context = procedure.name.as_str();
        // `InsertProc`: só o nome do procedimento entra na tabela dos procedimentos; o
        // `InsertSym(PROCEDURE, ...)` do jar não reporta nada.
        let _ = table.insert(PROCEDURE, &procedure.name, "");
        for decl in &procedure.decls {
            if !table.insert(PROCEDUREVAR, &decl.var, context) {
                table.redefined("Procedure variable", &decl.var, decl.line, decl.col);
            }
        }
        for param in &procedure.params {
            if !table.insert(PARAMETER, &param.var, context) {
                table.redefined("Parameter", &param.var, param.line, param.col);
            }
        }
        extract_labels(&mut table, &procedure.body, context);
    }
    for process in &ast.procs {
        let context = process.name.as_str();
        let _ = table.insert(PROCESS, &process.name, "");
        for decl in &process.decls {
            if !table.insert(PROCESSVAR, &decl.var, context) {
                table.redefined("Process variable", &decl.var, decl.line, decl.col);
            }
        }
        extract_labels(&mut table, &process.body, context);
    }
    if ast.procs.is_empty() {
        extract_labels(&mut table, &ast.body, "");
    }
    (table.symbols, table.report)
}

fn extract_labels(table: &mut Table, body: &[Labelled], context: &str) {
    for labelled in body {
        if !table.insert(LABEL, &labelled.label, context) {
            table.redefined("Label", &labelled.label, labelled.line, labelled.col);
        }
        for stmt in &labelled.stmts {
            extract_stmt(table, stmt, context);
        }
    }
}

fn extract_stmt(table: &mut Table, stmt: &Stmt, context: &str) {
    match stmt {
        Stmt::If { then, els, .. } => {
            for inner in then.iter().chain(els.iter()) {
                extract_stmt(table, inner, context);
            }
        }
        Stmt::LabelIf {
            unlab_then,
            lab_then,
            unlab_else,
            lab_else,
            ..
        } => {
            for inner in unlab_then {
                extract_stmt(table, inner, context);
            }
            extract_labels(table, lab_then, context);
            for inner in unlab_else {
                extract_stmt(table, inner, context);
            }
            extract_labels(table, lab_else, context);
        }
        Stmt::Either { ors } => {
            for clause in ors {
                for inner in clause {
                    extract_stmt(table, inner, context);
                }
            }
        }
        Stmt::LabelEither { clauses } => {
            for clause in clauses {
                for inner in &clause.unlab_or {
                    extract_stmt(table, inner, context);
                }
                extract_labels(table, &clause.lab_or, context);
            }
        }
        Stmt::While {
            unlab_do, lab_do, ..
        } => {
            for inner in unlab_do {
                extract_stmt(table, inner, context);
            }
            extract_labels(table, lab_do, context);
        }
        Stmt::With { do_, .. } => {
            for inner in do_ {
                extract_stmt(table, inner, context);
            }
        }
        _ => {}
    }
}

/// `Disambiguate`: do tipo global para o parâmetro, o primeiro nome igual a outro do mesmo tipo
/// ganha sufixo. Houve renomeação quando algum nome saiu diferente do que o usuário escreveu.
fn disambiguate(symbols: &[Symbol]) -> bool {
    let mut use_this: Vec<String> = symbols.iter().map(|symbol| symbol.id.clone()).collect();
    let mut renamed = false;
    for vtype in 0..=NUM_VTYPES {
        for (index, symbol) in symbols.iter().enumerate() {
            if symbol.vtype != vtype {
                continue;
            }
            use_this[index] = symbol.id.clone();
            let context: Vec<char> = symbol.context.chars().collect();
            let mut suffix = 0;
            while vtype > 0 && ambiguous(&use_this, index) {
                suffix += 1;
                if suffix == 1 {
                    use_this[index].push('_');
                } else if suffix > context.len() + 1 {
                    use_this[index].push_str(&vtype.to_string());
                } else {
                    use_this[index].push(context[suffix - 2]);
                }
            }
            if symbol.id != use_this[index] {
                renamed = true;
            }
        }
    }
    renamed
}

/// `PcalSymTab.Ambiguous`: outro símbolo da tabela já usa este nome.
fn ambiguous(use_this: &[String], index: usize) -> bool {
    let name = &use_this[index];
    use_this
        .iter()
        .enumerate()
        .filter(|(other, candidate)| *other != index && *candidate == name)
        .count()
        > 0
}
