//! A construção de substituições de instância: as implícitas (símbolos de mesmo nome na
//! instanciadora), as explícitas do `WITH` e a conferência de que todo parâmetro tem uma.
//!
//! Derivado de `SubstInNode.java` e `APSubstInNode.java` em `tla2sany/semantic` do TLA+ Tools,
//! tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use crate::ast::*;
use crate::context::{Cid, CtxKey};
use crate::errors::AbortException;
use crate::graph::*;
use crate::sema::Sema;
use crate::symtab::SymbolTable;
use crate::syntax::Stn;

impl Sema {
    /// `new APSubstInNode(treeNode, subs, expr, ingmn, edmn)`.
    pub fn new_ap_subst_in(
        &mut self,
        stn: Stn,
        substs: Vec<Subst>,
        body: Nid,
        instantiating: Nid,
        instantiated: Nid,
    ) -> Nid {
        if body.is_null() {
            let location = stn.location();
            self.errors.add_error(
                &location,
                "Substitution error, probably due to error in module being instantiated.",
            );
        }
        self.new_node(
            AP_SUBST_IN_KIND,
            Some(stn),
            Data::ApSubstIn(SubstIn {
                substs,
                body,
                instantiating_module: instantiating,
                instantiated_module: instantiated,
            }),
        )
    }

    /// `new SubstInNode(treeNode, instancerST, instanceeDecls, ingmn, edmn)`: só as
    /// substituições implícitas, sem corpo.
    pub fn new_subst_in_implicit(
        &mut self,
        stn: Stn,
        instancer: &SymbolTable,
        instancee_decls: &[Nid],
        instantiating: Nid,
        instantiated: Nid,
    ) -> Result<Nid, AbortException> {
        let mut substs = Vec::new();
        for &decl in instancee_decls {
            let name = self.name(decl);
            let Some(symbol) = instancer.resolve_symbol(self, &name) else {
                continue;
            };
            let kind = self.kind(decl);
            let expr = if kind == VARIABLE_DECL_KIND
                || (kind == CONSTANT_DECL_KIND && self.arity(decl) == 0)
            {
                self.new_op_appl_matching(symbol, Vec::new(), stn.clone(), instantiating)?
            } else {
                self.new_op_arg(symbol, stn.clone(), instantiating)
            };
            substs.push(Subst {
                op: decl,
                expr,
                expr_stn: None,
                implicit: true,
            });
        }
        Ok(self.new_node(
            SUBST_IN_KIND,
            Some(stn),
            Data::SubstIn(SubstIn {
                substs,
                body: Nid::NULL,
                instantiating_module: instantiating,
                instantiated_module: instantiated,
            }),
        ))
    }

    /// As substituições de um `SubstInNode`.
    pub fn subst_in_substs(&self, id: Nid) -> Vec<Subst> {
        match &self.node(id).data {
            Data::SubstIn(subst) | Data::ApSubstIn(subst) => subst.substs.clone(),
            other => panic!("ClassCastException: {other:?} não é SubstInNode"),
        }
    }

    /// `addExplicitSubstitute(instanceCtxt, lhs, stn, sub)`.
    pub fn add_explicit_substitute(
        &mut self,
        subst_in: Nid,
        instance_ctxt: Cid,
        lhs: &Us,
        stn: &Stn,
        sub: Nid,
    ) {
        let substs = self.subst_in_substs(subst_in);
        let index = substs.iter().position(|s| self.name(s.op) == *lhs);
        match index {
            Some(index) => {
                if !substs[index].implicit {
                    let text =
                        format!("Multiple substitutions for symbol '{lhs}' in substitution.");
                    self.errors.add_error(&stn.location(), &text);
                } else if let Data::SubstIn(node) | Data::ApSubstIn(node) =
                    &mut self.node_mut(subst_in).data
                {
                    node.substs[index].expr = sub;
                    node.substs[index].implicit = false;
                    node.substs[index].expr_stn = Some(stn.clone());
                }
            }
            None => {
                let Some(symbol) = self
                    .ctx(instance_ctxt)
                    .get_symbol(&CtxKey::Name(lhs.clone()))
                else {
                    return;
                };
                if !matches!(self.node(symbol).data, Data::OpDecl(_)) {
                    return;
                }
                if let Data::SubstIn(node) | Data::ApSubstIn(node) =
                    &mut self.node_mut(subst_in).data
                {
                    node.substs.push(Subst {
                        op: symbol,
                        expr: sub,
                        expr_stn: Some(stn.clone()),
                        implicit: false,
                    });
                }
            }
        }
    }

    /// `matchAll(decls)`: todo parâmetro do módulo instanciado precisa de uma substituição.
    pub fn match_all_substs(&mut self, subst_in: Nid, decls: &[Nid]) {
        let substs = self.subst_in_substs(subst_in);
        // O `Location` só nasce onde o Java chama `getLocation()`, na falta de uma substituição
        // (decisão D20: a classe `Location` interna "--unknown--" ao ser usada pela primeira vez).
        let instantiating = match &self.node(subst_in).data {
            Data::SubstIn(node) => node.instantiating_module,
            other => panic!("ClassCastException: {other:?} não é SubstInNode"),
        };
        for &decl in decls {
            let name = self.name(decl);
            if !substs.iter().any(|s| self.name(s.op) == name) {
                let text = format!(
                    "Substitution missing for symbol {name} declared at {} \nand instantiated in module {}.",
                    self.tree_location(decl),
                    self.name(instantiating)
                );
                let location = self.tree_location(subst_in);
                self.errors.add_error(&location, &text);
            }
        }
    }

    /// `ModuleNode.isParameterFree()`.
    pub fn module_is_parameter_free(&mut self, module: Nid) -> bool {
        self.constant_decls(module).is_empty() && self.variable_decls(module).is_empty()
    }

    /// `ModuleNode.setInstantiated(true)`.
    pub fn set_instantiated(&mut self, module: Nid) {
        self.module_mut(module).is_instantiated = true;
    }

    /// `new ThmOrAssumpDefNode(name, thm, exp, oModNode, st, stn, parms, iFrom, src)`.
    #[allow(clippy::too_many_arguments)]
    pub fn new_thm_or_assump_def(
        &mut self,
        name: &Us,
        theorem: bool,
        body: Nid,
        module: Nid,
        table: Option<&SymbolTable>,
        stn: Stn,
        params: Option<Vec<Nid>>,
        instantiated_from: Nid,
        source: Nid,
    ) -> Nid {
        let id = self.new_node(
            THM_OR_ASSUMP_DEF_KIND,
            Some(stn),
            Data::ThmOrAssumpDef(Box::new(ThmOrAssumpDef {
                name: name.clone(),
                theorem,
                body,
                originally_defined_in: module,
                suffices: false,
                labels: None,
                arity: 0,
                params: Vec::new(),
                proof: Nid::NULL,
                instantiated_from,
                source,
                local: false,
                thm_or_assump: Nid::NULL,
                max_levels: Vec::new(),
                weights: Vec::new(),
                min_max_level: None,
                is_leibniz_arg: Vec::new(),
                is_leibniz: false,
                op_level_cond: None,
            })),
        );
        // Em Java o nome entra na tabela antes de a aridade ser atribuída: o símbolo novo
        // chega à comparação com aridade 0.
        if let Some(table) = table {
            table.add_symbol(self, name, id);
        }
        if let Some(params) = params {
            let def = self.thm_def_mut(id);
            def.arity = params.len() as i32;
            def.params = params;
        }
        id
    }

    /// `ThmOrAssumpDefNode.getSource()`: o próprio nó, se não houver fonte.
    pub fn thm_source(&self, id: Nid) -> Nid {
        match &self.node(id).data {
            Data::ThmOrAssumpDef(def) if def.source.is_null() => id,
            Data::ThmOrAssumpDef(def) => def.source,
            other => panic!("ClassCastException: {other:?} não é ThmOrAssumpDefNode"),
        }
    }

    pub(crate) fn thm_def(&self, id: Nid) -> &ThmOrAssumpDef {
        match &self.node(id).data {
            Data::ThmOrAssumpDef(def) => def,
            other => panic!("ClassCastException: {other:?} não é ThmOrAssumpDefNode"),
        }
    }

    pub(crate) fn thm_def_mut(&mut self, id: Nid) -> &mut ThmOrAssumpDef {
        match &mut self.node_mut(id).data {
            Data::ThmOrAssumpDef(def) => def,
            other => panic!("ClassCastException: {other:?} não é ThmOrAssumpDefNode"),
        }
    }
}
