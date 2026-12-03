//! `INSTANCE M WITH ...` e `Name(args) == INSTANCE M WITH ...`: as substituições, as definições
//! que a instância importa (com o nome qualificado, no segundo caso) e o `InstanceNode`.
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use tla_syntax::parser::kinds as k;

use super::{us_of, GenResult, Generator};
use crate::ast::*;
use crate::context::Cid;
use crate::graph::*;
use crate::syntax::Stn;

impl Generator<'_> {
    /// `instanceeCtxt.getByClass(...)`: os símbolos da tabela do contexto que passam no teste,
    /// na ordem de enumeração.
    pub(super) fn context_symbols(&self, context: Cid, wanted: fn(&Data) -> bool) -> Vec<Nid> {
        self.s
            .ctx(context)
            .table_symbols()
            .into_iter()
            .filter(|&symbol| wanted(&self.s.node(symbol).data))
            .collect()
    }

    /// `generateSubst(instanceeCtxt, substTarget, substValue, mn)`.
    fn generate_subst(
        &mut self,
        instancee: Cid,
        target: &Stn,
        value: &Stn,
        mn: Nid,
    ) -> GenResult<Nid> {
        let name = us_of(target);
        let symbol = self
            .s
            .ctx(instancee)
            .get_symbol(&crate::context::CtxKey::Name(name.clone()))
            .unwrap_or(Nid::NULL);
        if symbol.is_null() || !matches!(self.s.node(symbol).data, Data::OpDecl(_)) {
            let text = format!(
                "Identifier '{name}' is not a legal target of a substitution. \nA legal target must be a declared CONSTANT or VARIABLE in the module being instantiated. \n(Also, check for warnings about multiple declarations of this same identifier.)"
            );
            self.error(target, &text);
            return Ok(self.null_oan);
        }
        if self.s.arity(symbol) == 0 {
            return self.generate_expression(value, mn);
        }
        let result = self.generate_op_arg(symbol, value, mn)?;
        if self.s.arity(result) != self.s.arity(symbol) {
            let text = format!(
                "An operator must be substituted for symbol '{}', and it must have arity {}.",
                self.s.name(symbol),
                self.s.arity(symbol)
            );
            self.error(value, &text);
        }
        Ok(result)
    }

    /// `generateOpArg(targetSymbol, opArgSyntaxNode, mn)`.
    fn generate_op_arg(&mut self, target: Nid, node: &Stn, mn: Nid) -> GenResult<Nid> {
        if node.is_kind(k::N_Lambda) {
            let lambda = self.generate_lambda(node, mn)?;
            return Ok(self.s.new_op_arg(lambda, node.clone(), mn));
        }
        let allowed = node.is_kind(k::N_GeneralId)
            || node.is_kind(k::N_GenInfixOp)
            || node.is_kind(k::N_GenPrefixOp)
            || node.is_kind(k::N_GenNonExpPrefixOp)
            || node.is_kind(k::N_GenPostfixOp);
        if !allowed {
            let text = format!(
                "Arity {} operator (not an expression) is expected \nto substitute for CONSTANT '{}'.",
                self.s.arity(target),
                self.s.name(target)
            );
            self.error(node, &text);
            return Ok(self.null_op_arg);
        }
        if node.kind() == k::N_GeneralId {
            if self.s.arity(target) <= 0 {
                return self.abort(node, "Internal error: expected to find arity > 0.");
            }
            let selector = self.gen_id_to_selector(node)?;
            let found = self.selector_to_node(&selector, self.s.arity(target), false, false, mn)?;
            if self.s.kind(found) != OP_ARG_KIND {
                if self.s.errors.num_errors() > 0 {
                    return Ok(self.null_op_arg);
                }
                return self.abort(
                    node,
                    "Internal error: Expected an operator argument but found something else.",
                );
            }
            return Ok(found);
        }
        let gen_id = self.generate_gen_id(node, mn, false)?;
        if !gen_id.fully_qualified_op.is_null() && gen_id.args_vector.is_empty() {
            Ok(self
                .s
                .new_op_arg(gen_id.fully_qualified_op, node.clone(), mn))
        } else if !gen_id.args_vector.is_empty() {
            let text = format!(
                "Arity {} operator (not an expression) is expected to substitute for CONSTANT '{}'.",
                self.s.arity(target),
                self.s.name(target)
            );
            self.error(node, &text);
            Ok(self.null_op_arg)
        } else {
            Ok(self.null_op_arg)
        }
    }

    /// `processSubst(treeNode, substNodes, instancerST, instanceeCtxt, instanceeModule, mn)`.
    pub(super) fn process_subst(
        &mut self,
        tree_node: &Stn,
        subst_nodes: &[Stn],
        instancee: Cid,
        instancee_module: Nid,
        mn: Nid,
    ) -> GenResult<Nid> {
        let decls = self.context_symbols(instancee, |data| matches!(data, Data::OpDecl(_)));
        let subst_in = self.s.new_subst_in_implicit(
            tree_node.clone(),
            &self.st,
            &decls,
            mn,
            instancee_module,
        )?;
        let mut i = 3;
        while i < subst_nodes.len() {
            let sc = subst_nodes[i].heirs();
            let rhs = self.generate_subst(instancee, &sc[0], &sc[2], mn)?;
            self.s
                .add_explicit_substitute(subst_in, instancee, &us_of(&sc[0]), &sc[2], rhs);
            i += 2;
        }
        self.s.match_all_substs(subst_in, &decls);
        Ok(subst_in)
    }

    /// `generateInstance(treeNode, cm, topLevel)`.
    pub(crate) fn generate_instance(
        &mut self,
        tree_node: &Stn,
        cm: Nid,
        top_level: bool,
    ) -> GenResult<Nid> {
        let children = if top_level {
            tree_node
                .one()
                .expect("NullPointerException: INSTANCE sem filhos")[0]
                .heirs()
        } else {
            tree_node.heirs()
        };
        let module_id = us_of(&children[1]);
        let local = tree_node.local();
        let Some(instancee_ctxt) = self.module_context(&module_id) else {
            let text = format!("Internal error: No context available for module `{module_id}'.");
            return self.abort(&children[1], &text);
        };
        let mut instancee_module = self
            .st
            .resolve_module(self.s, &module_id)
            .unwrap_or(Nid::NULL);
        if instancee_module.is_null() {
            instancee_module = self.s.modules.module(&module_id).unwrap_or(Nid::NULL);
        }
        if instancee_module.is_null() {
            let text = format!("Could not find module {module_id}");
            self.abort_soft(&children[1], &text);
        }
        self.s.set_instantiated(instancee_module);
        let subst =
            self.process_subst(tree_node, &children, instancee_ctxt, instancee_module, cm)?;
        let substs = self.s.subst_in_substs(subst);
        let parameter_free = self.s.module_is_parameter_free(instancee_module);

        let defs = self.context_symbols(instancee_ctxt, |data| matches!(data, Data::OpDef(_)));
        for odn in defs {
            let kind = self.s.kind(odn);
            if kind == BUILT_IN_KIND || kind == MODULE_INSTANCE_KIND || self.s.is_local(odn) {
                continue;
            }
            let name = self.s.name(odn);
            let (params, body, origin, labels) = {
                let def = self.s.op_def(odn);
                (
                    def.params.clone(),
                    def.body,
                    def.sym.originally_defined_in,
                    def.labels.clone(),
                )
            };
            let source = self.s.op_def_source(odn);
            let new_odn;
            if !parameter_free {
                let origin_free = self.s.module_is_parameter_free(origin);
                if origin_free {
                    if local && top_level {
                        new_odn = self.s.new_op_def(
                            &name,
                            USER_DEFINED_OP_KIND,
                            params,
                            local,
                            body,
                            origin,
                            Some(&self.st),
                            tree_node.clone(),
                            true,
                            source,
                        );
                        self.s.op_def_mut(new_odn).labels = labels;
                    } else {
                        new_odn = odn;
                        self.st.add_symbol(self.s, &name, odn);
                    }
                } else {
                    let template = self.s.new_subst_in(
                        tree_node.clone(),
                        substs.clone(),
                        body,
                        cm,
                        instancee_module,
                    );
                    new_odn = self.s.new_op_def(
                        &name,
                        USER_DEFINED_OP_KIND,
                        params,
                        local,
                        template,
                        cm,
                        Some(&self.st),
                        tree_node.clone(),
                        true,
                        source,
                    );
                    self.s.op_def_mut(new_odn).labels = labels;
                }
            } else if local {
                new_odn = self.s.new_op_def(
                    &name,
                    USER_DEFINED_OP_KIND,
                    params,
                    local,
                    body,
                    origin,
                    Some(&self.st),
                    tree_node.clone(),
                    true,
                    source,
                );
                self.s.op_def_mut(new_odn).labels = labels;
            } else {
                new_odn = odn;
                self.st.add_symbol(self.s, &name, odn);
            }
            self.s.append_def(cm, new_odn);
            self.set_op_def_node_recursion_fields(new_odn, cm);
        }

        let tadefs = self.context_symbols(instancee_ctxt, |data| {
            matches!(data, Data::ThmOrAssumpDef(_))
        });
        for tadn in tadefs {
            if self.s.is_local(tadn) {
                continue;
            }
            let name = self.s.name(tadn);
            let (params, body, theorem, origin, labels) = {
                let def = self.s.thm_def(tadn);
                (
                    def.params.clone(),
                    def.body,
                    def.theorem,
                    def.originally_defined_in,
                    def.labels.clone(),
                )
            };
            let source = self.s.thm_source(tadn);
            let new_tadn;
            if !parameter_free {
                let origin_free = self.s.module_is_parameter_free(origin);
                if origin_free {
                    if local && top_level {
                        new_tadn = self.s.new_thm_or_assump_def(
                            &name,
                            theorem,
                            body,
                            cm,
                            Some(&self.st),
                            tree_node.clone(),
                            Some(params),
                            instancee_module,
                            source,
                        );
                        self.s.thm_def_mut(new_tadn).local = true;
                    } else {
                        new_tadn = tadn;
                    }
                } else {
                    let template = self.s.new_ap_subst_in(
                        tree_node.clone(),
                        substs.clone(),
                        body,
                        cm,
                        instancee_module,
                    );
                    new_tadn = self.s.new_thm_or_assump_def(
                        &name,
                        theorem,
                        template,
                        cm,
                        Some(&self.st),
                        tree_node.clone(),
                        Some(params),
                        instancee_module,
                        source,
                    );
                    let def = self.s.thm_def_mut(new_tadn);
                    def.local = local;
                    def.labels = labels;
                }
            } else if local && top_level {
                new_tadn = self.s.new_thm_or_assump_def(
                    &name,
                    theorem,
                    body,
                    origin,
                    Some(&self.st),
                    tree_node.clone(),
                    Some(params),
                    instancee_module,
                    source,
                );
                let def = self.s.thm_def_mut(new_tadn);
                def.local = local;
                def.labels = labels;
            } else {
                new_tadn = tadn;
                self.st.add_symbol(self.s, &name, tadn);
            }
            if top_level {
                self.s.append_def(cm, new_tadn);
            }
        }
        let instance = self.s.new_instance(
            None,
            local,
            Vec::new(),
            instancee_module,
            substs,
            tree_node.clone(),
        );
        if top_level {
            self.s.append_instance(cm, instance);
        }
        Ok(instance)
    }
}
