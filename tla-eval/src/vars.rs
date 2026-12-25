//! A posição de cada variável de estado: o `loc` que `UniqueString` guarda para os nomes das variáveis (`setLoc(i)` e `getVarLoc()`).
//!
//! Derivado de `util/UniqueString.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::cell::RefCell;

use tla_intern::Tok;

/// A posição de um número de nome que não é variável.
const NOT_A_VARIABLE: u32 = u32::MAX;

#[derive(Default, Clone)]
struct VarTable {
    /// A posição de cada nome, indexada pelo número do nome (os números são sequenciais e as
    /// variáveis se internam cedo): a consulta é um índice, sem hash.
    locs: Vec<u32>,
    names: Vec<Tok>,
}

thread_local! {
    static VARS: RefCell<VarTable> = RefCell::new(VarTable::default());
}

/// `setLoc(i)` de cada variável e `setVariableCount(n)`, na ordem de declaração.
pub fn set_variables(names: &[Tok]) {
    VARS.with(|table| {
        let mut table = table.borrow_mut();
        let size = names
            .iter()
            .map(|name| name.get() as usize + 1)
            .max()
            .unwrap_or(0);
        let mut locs = vec![NOT_A_VARIABLE; size];
        for (position, name) in names.iter().enumerate() {
            locs[name.get() as usize] = position as u32;
        }
        table.locs = locs;
        table.names = names.to_vec();
    });
}

/// `getVarLoc()`: a posição do nome no estado, ou `None` se não é uma variável.
#[inline]
pub fn var_loc(name: Tok) -> Option<usize> {
    VARS.with(|table| match table.borrow().locs.get(name.get() as usize) {
        Some(&position) if position != NOT_A_VARIABLE => Some(position as usize),
        _ => None,
    })
}

/// O número de variáveis de estado.
pub fn var_count() -> usize {
    VARS.with(|table| table.borrow().names.len())
}

/// Os nomes das variáveis, na ordem de declaração.
pub fn var_names() -> Vec<Tok> {
    VARS.with(|table| table.borrow().names.clone())
}

pub fn var_name(loc: usize) -> Option<Tok> {
    VARS.with(|table| table.borrow().names.get(loc).copied())
}

/// A tabela desta thread, para uma thread da busca em paralelo partir da mesma (CD-TLARS-091).
#[derive(Default, Clone)]
pub struct Variables(VarTable);

/// A tabela desta thread.
pub fn snapshot() -> Variables {
    VARS.with(|table| Variables(table.borrow().clone()))
}

/// Põe na thread corrente a tabela que outra montou.
pub fn install(variables: Variables) {
    VARS.with(|table| *table.borrow_mut() = variables.0);
}

/// Esquece as variáveis: o equivalente de uma JVM nova.
pub fn reset() {
    VARS.with(|table| *table.borrow_mut() = VarTable::default());
}
