//! A tabela de símbolos de um módulo: a pilha de contextos (o do módulo e os de cada definição,
//! `LET` e quantificador em andamento), a resolução de nomes de dentro para fora e a inserção com
//! os erros e avisos de definição repetida.
//!
//! Derivado de `tla2sany/semantic/SymbolTable.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use crate::ast::*;
use crate::context::{Cid, CtxKey};
use crate::graph::*;
use crate::location::BUILTINS_MODULE;
use crate::sema::Sema;

pub struct SymbolTable {
    stack: Vec<Cid>,
    top: Option<Cid>,
    base: Cid,
    pub mod_node: Nid,
}

impl SymbolTable {
    /// `new SymbolTable(mt, errs)`: o contexto de cima é uma cópia do global.
    pub fn new(sema: &mut Sema) -> SymbolTable {
        let top = sema.duplicate_context(sema.global_context);
        SymbolTable {
            stack: vec![top],
            top: Some(top),
            base: top,
            mod_node: Nid::NULL,
        }
    }

    /// `new SymbolTable(mt, errs, st)`: partilha os contextos de `st` (módulo interno). O contexto
    /// de cima só vale depois de `push_context`.
    pub fn nested(parent: &SymbolTable) -> SymbolTable {
        SymbolTable {
            stack: parent.stack.clone(),
            top: None,
            base: parent.stack[0],
            mod_node: parent.mod_node,
        }
    }

    /// `getExternalContext()`.
    pub fn external_context(&self) -> Cid {
        self.base
    }

    /// `getContext()`.
    pub fn context(&self) -> Cid {
        self.top
            .expect("NullPointerException: tabela sem contexto de cima")
    }

    pub fn push_context(&mut self, context: Cid) {
        self.stack.push(context);
        self.top = Some(context);
    }

    pub fn pop_context(&mut self) {
        self.stack.pop();
        self.top = self.stack.last().copied();
    }

    /// `resolveSymbol(name)`: do contexto mais interno para o mais externo.
    pub fn resolve_symbol(&self, sema: &Sema, name: &Us) -> Option<Nid> {
        let key = CtxKey::Name(name.clone());
        self.stack
            .iter()
            .rev()
            .find_map(|&context| sema.ctx(context).get_symbol(&key))
    }

    /// `resolveModule(name)`: os contextos e, por fim, a tabela de módulos externos.
    pub fn resolve_module(&self, sema: &Sema, name: &Us) -> Option<Nid> {
        let key = CtxKey::Module(name.clone());
        self.stack
            .iter()
            .rev()
            .find_map(|&context| sema.ctx(context).get_symbol(&key))
            .or_else(|| sema.modules.module(name))
    }

    /// `addSymbol(name, symbol)`: `false` se houve erro.
    pub fn add_symbol(&self, sema: &mut Sema, name: &Us, symbol: Nid) -> bool {
        let current = self.resolve_symbol(sema, name);
        if current == Some(symbol) {
            return true;
        }
        let Some(current) = current else {
            sema.ctx_mut(self.context())
                .add_symbol(CtxKey::Name(name.clone()), symbol);
            return true;
        };
        let kind = sema.kind(symbol);
        if kind == FORMAL_PARAM_KIND
            || kind == BOUND_SYMBOL_KIND
            || sema.kind(current) != kind
            || sema.arity(current) != sema.arity(symbol)
        {
            let text = format!(
                "Multiply-defined symbol '{name}': this definition or declaration conflicts \nwith the one at {}.",
                sema.tree_location(current)
            );
            let location = sema.tree_location(symbol);
            sema.errors.add_error(&location, &text);
            return false;
        }
        if sema.tree_location(current).source() == BUILTINS_MODULE {
            let text = format!("Symbol {name} is a built-in operator, and cannot be redefined.");
            let location = sema.tree_location(symbol);
            sema.errors.add_error(&location, &text);
            return false;
        }
        if sema.same_originally_defined_in_module(symbol, current) {
            return true;
        }
        let text = format!(
            "Multiple declarations or definitions for symbol {name}.  \nThis duplicates the one at {}.",
            sema.tree_location(current)
        );
        let location = sema.tree_location(symbol);
        sema.errors.add_warning(&location, &text);
        true
    }

    /// `addModule(name, symbol)`.
    pub fn add_module(&self, sema: &mut Sema, name: &Us, module: Nid) -> bool {
        let current = self.resolve_module(sema, name);
        if current == Some(module) {
            return true;
        }
        if current.is_none() {
            sema.ctx_mut(self.context())
                .add_symbol(CtxKey::Module(name.clone()), module);
            return true;
        }
        let text = format!(
            "Multiply-defined module '{name}': this definition or declaration conflicts \nwith the one at {}.",
            sema.tree_location(current.expect("módulo existente"))
        );
        let location = sema.tree_location(module);
        sema.errors.add_error(&location, &text);
        false
    }
}
