//! `Name(args) == INSTANCE M WITH ...`: a definição de módulo, com as definições qualificadas
//! que ela importa.
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use tla_syntax::parser::kinds as k;

use super::{us_of, GenResult, Generator};
use crate::ast::*;
use crate::graph::*;
use crate::syntax::Stn;

impl Generator<'_> {
    /// `processModuleDefinition(treeNode, defs, insts, cm)`: `Name(args) == INSTANCE M WITH ...`.
    pub(crate) fn process_module_definition(
        &mut self,
        tree_node: &Stn,
        mut defs: Option<&mut Vec<Nid>>,
        insts: Option<&mut Vec<Nid>>,
        cm: Nid,
    ) -> GenResult<Nid> {
        let local = tree_node.zero().is_some();
        let one = tree_node
            .one()
            .expect("NullPointerException: definição de módulo sem filhos");
        let mut children = one[0].heirs();
        let name = us_of(&children[0]);
        let mut args: Vec<Nid> = Vec::new();
        let mut parameter_context = false;
        if children.len() > 1 {
            let count = children.len() / 2 - 1;
            let context = self.new_context();
            self.st.push_context(context);
            parameter_context = true;
            for i in 0..count {
                let child = &children[2 + 2 * i];
                let heirs = child.heirs();
                let (id, arity) = if child.is_kind(k::N_IdentDecl) {
                    (Some(us_of(&heirs[0])), (heirs.len() as i32 - 1) / 2)
                } else if child.is_kind(k::N_InfixDecl) {
                    (Some(us_of(&heirs[1])), 2)
                } else if child.is_kind(k::N_PrefixDecl) {
                    (Some(us_of(&heirs[0])), 1)
                } else if child.is_kind(k::N_PostfixDecl) {
                    (Some(us_of(&heirs[1])), 1)
                } else {
                    return self.abort(
                        tree_node,
                        "Internal error: Error in formal params part of parse tree.",
                    );
                };
                if let Some(id) = id {
                    args.push(self.s.new_formal_param(
                        &id,
                        arity,
                        Some(child.clone()),
                        Some(&self.st),
                        cm,
                    ));
                }
            }
        }
        children = one[2].heirs();
        let module_id = us_of(&children[1]);
        let Some(instancee_ctxt) = self.module_context(&module_id) else {
            let text = format!("Module {} does not have a context.", children[1].image());
            self.error(&children[1], &text);
            return Ok(self.null_odn);
        };
        let Some(instancee_module) = self.st.resolve_module(self.s, &module_id) else {
            let text = format!(
                "Module name {} is not known in current context.",
                children[1].image()
            );
            self.error(&children[1], &text);
            return Ok(self.null_odn);
        };
        self.s.set_instantiated(instancee_module);
        let subst_in =
            self.process_subst(tree_node, &children, instancee_ctxt, instancee_module, cm)?;
        if parameter_context {
            self.st.pop_context();
        }
        let substs = self.s.subst_in_substs(subst_in);

        let elements = self.context_symbols(instancee_ctxt, |data| matches!(data, Data::OpDef(_)));
        for odn in elements {
            let kind = self.s.kind(odn);
            if self.s.is_local(odn)
                || (kind != USER_DEFINED_OP_KIND && kind != MODULE_INSTANCE_KIND)
            {
                continue;
            }
            let qualified = Us::from(format!("{name}!{}", self.s.name(odn)));
            tla_intern::intern(&qualified);
            let (fpn, body, labels) = {
                let def = self.s.op_def(odn);
                (def.params.clone(), def.body, def.labels.clone())
            };
            let mut params = args.clone();
            params.extend(fpn.expect("NullPointerException: parâmetros do operador importado"));
            let source = self.s.op_def_source(odn);
            let new_odn = if kind == USER_DEFINED_OP_KIND {
                let new_body = if substs.is_empty() {
                    body
                } else {
                    self.s.new_subst_in(
                        tree_node.clone(),
                        substs.clone(),
                        body,
                        cm,
                        instancee_module,
                    )
                };
                let created = self.s.new_op_def(
                    &qualified,
                    USER_DEFINED_OP_KIND,
                    Some(params),
                    local,
                    new_body,
                    cm,
                    Some(&self.st),
                    tree_node.clone(),
                    true,
                    source,
                );
                self.set_op_def_node_recursion_fields(created, cm);
                self.s.op_def_mut(created).labels = labels;
                created
            } else {
                let origin = self.s.op_def(odn).sym.originally_defined_in;
                self.s.new_module_instance_def(
                    &qualified,
                    Some(params),
                    local,
                    origin,
                    Some(&self.st),
                    tree_node.clone(),
                    source,
                )
            };
            match defs.as_deref_mut() {
                None => self.s.append_def(cm, new_odn),
                Some(list) => list.push(new_odn),
            }
        }

        let thm_elements = self.context_symbols(instancee_ctxt, |data| {
            matches!(data, Data::ThmOrAssumpDef(_))
        });
        for tadn in thm_elements {
            if self.s.is_local(tadn) {
                continue;
            }
            let qualified = Us::from(format!("{name}!{}", self.s.name(tadn)));
            tla_intern::intern(&qualified);
            let (fpn, body, theorem, labels) = {
                let def = self.s.thm_def(tadn);
                (
                    def.params.clone(),
                    def.body,
                    def.theorem,
                    def.labels.clone(),
                )
            };
            let mut params = args.clone();
            params.extend(fpn);
            let source = self.s.thm_source(tadn);
            let new_body = if substs.is_empty() {
                body
            } else {
                self.s.new_ap_subst_in(
                    tree_node.clone(),
                    substs.clone(),
                    body,
                    cm,
                    instancee_module,
                )
            };
            let created = self.s.new_thm_or_assump_def(
                &qualified,
                theorem,
                new_body,
                cm,
                Some(&self.st),
                tree_node.clone(),
                Some(params),
                instancee_module,
                source,
            );
            let def = self.s.thm_def_mut(created);
            def.local = local;
            def.labels = labels;
            match defs.as_deref_mut() {
                None => self.s.append_def(cm, created),
                Some(list) => list.push(created),
            }
        }

        let instance = self.s.new_instance(
            Some(name.clone()),
            local,
            args.clone(),
            instancee_module,
            substs,
            tree_node.clone(),
        );
        match insts {
            None => self.s.append_instance(cm, instance),
            Some(list) => list.push(instance),
        }
        Ok(self.s.new_module_instance_def(
            &name,
            Some(args),
            local,
            cm,
            Some(&self.st),
            tree_node.clone(),
            Nid::NULL,
        ))
    }
}
