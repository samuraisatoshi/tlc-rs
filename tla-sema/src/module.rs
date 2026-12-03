//! O que um `ModuleNode` responde a partir do contexto dele: constantes, variáveis, definições,
//! teoremas e módulos internos, com o mesmo cache de primeira chamada que o Java tem (uma
//! consulta cedo demais congela a lista).
//!
//! Derivado de `tla2sany/semantic/ModuleNode.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use crate::ast::*;
use crate::graph::*;
use crate::sema::Sema;

impl Sema {
    /// `getConstantDecls()`: as declarações `CONSTANT` do contexto, na ordem inversa da
    /// enumeração da tabela.
    pub fn constant_decls(&mut self, module: Nid) -> Vec<Nid> {
        if let Some(found) = &self.module(module).constant_decls {
            return found.clone();
        }
        let found = self.decls_of_kind(module, CONSTANT_DECL_KIND);
        self.module_mut(module).constant_decls = Some(found.clone());
        found
    }

    /// `getVariableDecls()`.
    pub fn variable_decls(&mut self, module: Nid) -> Vec<Nid> {
        if let Some(found) = &self.module(module).variable_decls {
            return found.clone();
        }
        let found = self.decls_of_kind(module, VARIABLE_DECL_KIND);
        self.module_mut(module).variable_decls = Some(found.clone());
        found
    }

    fn decls_of_kind(&self, module: Nid, kind: i32) -> Vec<Nid> {
        let mut found: Vec<Nid> = self
            .ctx(self.module(module).context)
            .table_symbols()
            .into_iter()
            .filter(|&symbol| {
                matches!(self.node(symbol).data, Data::OpDecl(_)) && self.kind(symbol) == kind
            })
            .collect();
        found.reverse();
        found
    }

    /// `getOpDefs()`: as definições do contexto, na ordem em que foram escritas.
    pub fn module_op_defs(&mut self, module: Nid) -> Vec<Nid> {
        if let Some(found) = &self.module(module).op_defs {
            return found.clone();
        }
        let mut found: Vec<Nid> = self
            .ctx(self.module(module).context)
            .list_symbols()
            .into_iter()
            .filter(|&symbol| {
                self.is_op_def(symbol)
                    && self.kind(symbol) != MODULE_INSTANCE_KIND
                    && self.kind(symbol) != BUILT_IN_KIND
            })
            .collect();
        found.reverse();
        self.module_mut(module).op_defs = Some(found.clone());
        found
    }

    /// `getThmOrAssDefs()`.
    pub fn module_thm_or_ass_defs(&mut self, module: Nid) -> Vec<Nid> {
        if let Some(found) = &self.module(module).thm_or_ass_defs {
            return found.clone();
        }
        let mut found: Vec<Nid> = self
            .ctx(self.module(module).context)
            .list_symbols()
            .into_iter()
            .filter(|&symbol| self.kind(symbol) == THM_OR_ASSUMP_DEF_KIND)
            .collect();
        found.reverse();
        self.module_mut(module).thm_or_ass_defs = Some(found.clone());
        found
    }

    /// `getInnerModules()`: os módulos do contexto, na ordem da tabela.
    pub fn inner_modules(&self, module: Nid) -> Vec<Nid> {
        self.ctx(self.module(module).context)
            .table_symbols()
            .into_iter()
            .filter(|&symbol| self.kind(symbol) == MODULE_KIND)
            .collect()
    }

    /// `createExtendeeArray`.
    pub fn create_extendee_array(&mut self, module: Nid, extendees: Vec<Nid>) {
        self.module_mut(module).extendees = extendees;
    }

    /// `appendDef(s)`.
    pub fn append_def(&mut self, module: Nid, definition: Nid) {
        self.module_mut(module).definitions.push(definition);
    }

    /// `copyAssumes`, `copyTheorems` e `copyTopLevel`: o módulo que estende herda as listas.
    pub fn copy_extendee_lists(&mut self, module: Nid, extendee: Nid) {
        let (assumptions, theorems, top_level) = {
            let e = self.module(extendee);
            (
                e.assumptions.clone(),
                e.theorems.clone(),
                e.top_level.clone(),
            )
        };
        let m = self.module_mut(module);
        m.assumptions.extend(assumptions);
        m.theorems.extend(theorems);
        m.top_level.extend(top_level);
    }

    /// `addTopLevel(nd)`.
    pub fn add_top_level(&mut self, module: Nid, node: Nid) {
        self.module_mut(module).top_level.push(node);
    }

    /// `appendInstance(s)`.
    pub fn append_instance(&mut self, module: Nid, instance: Nid) {
        let m = self.module_mut(module);
        m.instances.push(instance);
        m.top_level.push(instance);
    }
}
