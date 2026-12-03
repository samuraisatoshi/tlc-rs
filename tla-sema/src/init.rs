//! A inicialização do front-end: o contexto global com os operadores embutidos e os níveis deles
//! (`SANY.frontEndInitialize`: `Context.reInit`, `Configuration.load` e `BuiltInLevel.load`).
//!
//! Derivado de `tla2sany/configuration/Configuration.java` e de
//! `tla2sany/semantic/BuiltInLevel.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT
//! do original: veja NOTICE.

use crate::errors::Errors;
use crate::generated::builtin_levels::BUILTIN_LEVELS;
use crate::generated::builtin_table::BUILTINS;
use crate::graph::*;
use crate::sema::{ModuleTable, Sema, Sink};

impl Sema {
    /// Uma análise nova: o contexto global populado com os embutidos, já com os dados de nível.
    pub fn new() -> Sema {
        let mut sema = Sema {
            nodes: Vec::new(),
            contexts: Vec::new(),
            global_context: crate::context::Cid(0),
            errors: Errors::new(),
            global_errors: Errors::new(),
            modules: ModuleTable::default(),
        };
        sema.global_context = sema.new_context(Sink::Global);
        sema.load_builtins();
        sema.load_builtin_levels();
        sema
    }

    /// `Configuration.load`: as linhas `builtin` de `defaultConfig`, na ordem do arquivo.
    fn load_builtins(&mut self) {
        for (name, kind) in BUILTINS {
            let params = match *kind {
                "infix" => Some(2),
                "prefix" | "postfix" => Some(1),
                "constant" => Some(0),
                number => match number.parse::<i32>().expect("aridade de embutido") {
                    -1 => None,
                    n => Some(n as usize),
                },
            };
            let symbol = self.new_builtin_op_def(&Us::from(*name), params);
            // O contexto global não tem repetidos; o aborto só existiria numa tabela quebrada.
            let _ = self.add_global_symbol(name, symbol);
        }
    }

    /// `BuiltInLevel.load`.
    fn load_builtin_levels(&mut self) {
        for (name, arity, level, max_levels, weights) in BUILTIN_LEVELS {
            let key = crate::context::CtxKey::name(name);
            let Some(symbol) = self.ctx(self.global_context).get_symbol(&key) else {
                continue;
            };
            assert!(
                self.arity(symbol) == *arity,
                "WrongInvocationException: Level data for {name} has the wrong arity"
            );
            let def = self.op_def_mut(symbol);
            if *arity == -1 {
                if max_levels.is_empty() {
                    def.max_levels = Vec::new();
                    def.weights = Vec::new();
                } else {
                    def.max_levels = vec![max_levels[0]];
                    def.weights = vec![weights[0]];
                }
            } else {
                def.max_levels = max_levels.to_vec();
                def.weights = weights.to_vec();
            }
            def.is_leibniz_arg = weights.iter().map(|&w| w > 0).collect();
            def.is_leibniz = def.is_leibniz_arg.iter().all(|&b| b);
            let node = self.node_mut(symbol);
            node.lvl.level = *level;
            node.lvl.checked = 99;
        }
    }
}

impl Default for Sema {
    fn default() -> Sema {
        Sema::new()
    }
}
