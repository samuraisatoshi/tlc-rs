//! O contexto de um módulo: a tabela de nomes para símbolos e a lista, da mais nova para a mais
//! antiga, na ordem em que os símbolos entraram. Os dois têm ordem observável: as definições saem
//! pela lista; as constantes e variáveis, pela enumeração da `Hashtable`.
//!
//! Derivado de `tla2sany/semantic/Context.java` e de `SymbolTable.java` do TLA+ Tools, tag v1.7.4
//! (commit 5a47802b). Licença MIT do original: veja NOTICE.

use crate::graph::{Nid, Us};
use crate::java::{string_hash, JavaHashtable, JavaKey};

/// Uma referência a um contexto da arena.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cid(pub u32);

/// A chave da tabela: um nome de símbolo ou um nome de módulo (`SymbolTable.ModuleName`), que
/// vivem em espaços separados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CtxKey {
    Name(Us),
    Module(Us),
}

impl CtxKey {
    pub fn name(name: &str) -> CtxKey {
        CtxKey::Name(Us::from(name))
    }
}

impl JavaKey for CtxKey {
    fn java_hash(&self) -> i32 {
        match self {
            CtxKey::Name(name) | CtxKey::Module(name) => string_hash(name),
        }
    }
}

#[derive(Debug, Clone)]
struct Pair {
    link: Option<usize>,
    info: Nid,
}

/// Um contexto. A lista de pares é um vetor encadeado por índice: `last` é `lastPair`.
pub struct Context {
    pairs: Vec<Pair>,
    last: Option<usize>,
    table: JavaHashtable<CtxKey, usize>,
}

impl Default for Context {
    fn default() -> Context {
        Context::new()
    }
}

impl Context {
    pub fn new() -> Context {
        Context {
            pairs: Vec::new(),
            last: None,
            table: JavaHashtable::new(),
        }
    }

    /// `addSymbolToContext(name, s)`: um par novo na frente da lista e na tabela.
    pub fn add_symbol(&mut self, key: CtxKey, symbol: Nid) {
        self.pairs.push(Pair {
            link: self.last,
            info: symbol,
        });
        let index = self.pairs.len() - 1;
        self.last = Some(index);
        self.table.put(key, index);
    }

    /// `getSymbol(name)`.
    pub fn get_symbol(&self, key: &CtxKey) -> Option<Nid> {
        self.table.get(key).map(|&index| self.pairs[index].info)
    }

    /// `occurSymbol(name)`.
    pub fn occur_symbol(&self, key: &CtxKey) -> bool {
        self.table.contains_key(key)
    }

    /// `content()`: os símbolos da tabela, na ordem de enumeração da `Hashtable`.
    pub fn table_symbols(&self) -> Vec<Nid> {
        self.table
            .values()
            .map(|&index| self.pairs[index].info)
            .collect()
    }

    /// Os símbolos da lista, do último a entrar para o primeiro (`lastPair` e os `link`).
    pub fn list_symbols(&self) -> Vec<Nid> {
        let mut found = Vec::new();
        let mut next = self.last;
        while let Some(index) = next {
            found.push(self.pairs[index].info);
            next = self.pairs[index].link;
        }
        found
    }

    /// `last` vazio: nenhum símbolo entrou.
    pub fn is_empty(&self) -> bool {
        self.last.is_none()
    }

    /// `duplicate(exMT)`: copia a lista e põe cada símbolo, sob o nome simples, na tabela nova,
    /// do último a entrar para o primeiro.
    pub fn duplicate(&self, names: &dyn Fn(Nid) -> Us) -> Context {
        let mut copy = Context::new();
        let mut previous: Option<usize> = None;
        let mut next = self.last;
        while let Some(index) = next {
            let info = self.pairs[index].info;
            copy.pairs.push(Pair { link: None, info });
            let current = copy.pairs.len() - 1;
            match previous {
                None => copy.last = Some(current),
                Some(p) => copy.pairs[p].link = Some(current),
            }
            copy.table.put(CtxKey::Name(names(info)), current);
            previous = Some(current);
            next = self.pairs[index].link;
        }
        copy
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_is_newest_first_and_the_table_follows_the_java_order() {
        let mut context = Context::new();
        for (i, name) in ["a", "b", "c"].iter().enumerate() {
            context.add_symbol(CtxKey::name(name), Nid(i as u32));
        }
        assert_eq!(context.list_symbols(), [Nid(2), Nid(1), Nid(0)]);
        // b, a, c: a ordem do java.util.Hashtable para estas chaves
        assert_eq!(context.table_symbols(), [Nid(1), Nid(0), Nid(2)]);
        assert_eq!(context.get_symbol(&CtxKey::name("b")), Some(Nid(1)));
        assert!(context.get_symbol(&CtxKey::Module(Us::from("b"))).is_none());
    }

    #[test]
    fn duplicating_inserts_from_the_last_symbol_to_the_first() {
        let mut context = Context::new();
        for (i, name) in ["a", "b", "c"].iter().enumerate() {
            context.add_symbol(CtxKey::name(name), Nid(i as u32));
        }
        let names = |id: Nid| Us::from(["a", "b", "c"][id.0 as usize]);
        let copy = context.duplicate(&names);
        assert_eq!(copy.list_symbols(), [Nid(2), Nid(1), Nid(0)]);
        assert_eq!(copy.get_symbol(&CtxKey::name("a")), Some(Nid(0)));
    }
}
