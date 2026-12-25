//! A visão (`VIEW`) e a simetria (`SYMMETRY`) do `.cfg`: o construtor de `Tool` entrega as duas à impressão digital do estado.
//!
//! Derivado de `tlc2/tool/impl/Spec.java (getViewSpec)`, `tlc2/tool/impl/Tool.java (getSymmetryPerms)` e `tlc2/tool/TLCStateMut.java (setTool)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::lock::lock;
use std::collections::HashSet;

use tla_msg::{ec, sink};
use tla_sema::ast::*;
use tla_sema::graph::Nid;
use tla_sema::syntax::Stn;
use tla_value::error::{fail, fail_params, VResult};
use tla_value::{permutation_subgroup, MVPerm, Value};

use crate::context::Context;
use crate::obj::Obj;
use crate::opcode::eval_control;
use crate::tool::ToolInner;

const PERMUTATIONS: &str = "Permutations";

impl ToolInner {
    pub(super) fn set_view_and_symmetry(&self) -> VResult<()> {
        let view = self.get_view_spec()?;
        let alias = self.get_alias_spec()?;
        let (perms, ordinal_sym) = self.get_symmetry_or_ordinal()?;
        let mut spec = lock(&self.spec);
        spec.view = view;
        spec.alias = alias;
        spec.perms = perms;
        spec.ordinal_sym = ordinal_sym;
        Ok(())
    }

    /// `getViewSpec()`: o corpo da definição que o `.cfg` nomeia como `VIEW`.
    fn get_view_spec(&self) -> VResult<Option<Nid>> {
        let name = lock(&self.spec).config.view.clone();
        if name.is_empty() {
            return Ok(None);
        }
        let what = "view function".to_string();
        match self.defn_named(&name) {
            None => fail_params(ec::TLC_CONFIG_SPECIFIED_NOT_DEFINED, &[what, name]),
            Some(Obj::Node(def)) if self.sema.is_op_def(def) => {
                if self.sema.arity(def) != 0 {
                    return fail_params(ec::TLC_CONFIG_ID_REQUIRES_NO_ARG, &[what, name]);
                }
                Ok(Some(self.sema.op_def(def).body))
            }
            Some(_) => fail_params(ec::TLC_CONFIG_ID_MUST_NOT_BE_CONSTANT, &[what, name]),
        }
    }

    fn get_alias_spec(&self) -> VResult<Option<Nid>> {
        let name = lock(&self.spec).config.alias.clone();
        if name.is_empty() {
            return Ok(None);
        }
        let what = "alias".to_string();
        let entry = self.defn_named(&name).or_else(|| {
            lock(&self.spec)
                .unprocessed_defns
                .get(&tla_intern::intern(&name))
                .cloned()
        });
        match entry {
            None => fail_params(ec::TLC_CONFIG_SPECIFIED_NOT_DEFINED, &[what, name]),
            Some(Obj::Node(def)) if self.sema.is_op_def(def) => {
                if self.sema.arity(def) != 0 {
                    return fail_params(ec::TLC_CONFIG_ID_REQUIRES_NO_ARG, &[what, name]);
                }
                Ok(Some(self.sema.op_def(def).body))
            }
            Some(Obj::Value(_)) => {
                let raw = lock(&self.spec)
                    .unprocessed_defns
                    .get(&tla_intern::intern(&name))
                    .cloned();
                match raw {
                    Some(Obj::Node(def)) if self.sema.is_op_def(def) => {
                        if self.sema.arity(def) != 0 {
                            return fail_params(ec::TLC_CONFIG_ID_REQUIRES_NO_ARG, &[what, name]);
                        }
                        Ok(Some(self.sema.op_def(def).body))
                    }
                    _ => fail_params(ec::TLC_CONFIG_ID_MUST_NOT_BE_CONSTANT, &[what, name]),
                }
            }
            Some(_) => fail_params(ec::TLC_CONFIG_ID_MUST_NOT_BE_CONSTANT, &[what, name]),
        }
    }

    fn get_symmetry_or_ordinal(
        &self,
    ) -> VResult<(Option<Vec<MVPerm>>, Option<tla_value::OrdinalSymmetry>)> {
        if self.ext_mode() {
            if let Some(ord) = self.try_ordinal_symmetry()? {
                return Ok((None, Some(ord)));
            }
        }
        Ok((self.get_symmetry_perms()?, None))
    }

    fn try_ordinal_symmetry(&self) -> VResult<Option<tla_value::OrdinalSymmetry>> {
        let name = lock(&self.spec).config.symmetry.clone();
        if name.is_empty() {
            return Ok(None);
        }
        let unprocessed = lock(&self.spec)
            .unprocessed_defns
            .get(&tla_intern::intern(&name))
            .cloned();
        let Some(Obj::Node(op_def)) = unprocessed else {
            return Ok(None);
        };
        if !self.sema.is_op_def(op_def) {
            return Ok(None);
        }
        let body = self.sema.op_def(op_def).body;
        if self.sema.kind(body) != OP_APPL_KIND {
            return Ok(None);
        }
        let appl = self.sema.op_appl(body);
        if !self.sema.is_op_def(appl.operator)
            || &*self.sema.name(appl.operator) != "OrdinalSymmetry"
            || appl.operands.len() != 1
        {
            return Ok(None);
        }
        let dom_node = appl.operands[0];
        let empty = self.empty_state();
        let dom_val = self.eval(
            dom_node,
            &Context::empty(),
            &empty,
            Some(&empty),
            eval_control::CLEAR,
        )?;
        Ok(Some(tla_value::OrdinalSymmetry::from_domain(&dom_val)?))
    }

    fn get_symmetry_perms(&self) -> VResult<Option<Vec<MVPerm>>> {
        let name = lock(&self.spec).config.symmetry.clone();
        if name.is_empty() {
            return Ok(None);
        }
        let unprocessed = lock(&self.spec)
            .unprocessed_defns
            .get(&tla_intern::intern(&name))
            .cloned();
        let op_def = match unprocessed {
            None => {
                return fail_params(
                    ec::TLC_CONFIG_SPECIFIED_NOT_DEFINED,
                    &["symmetry function".to_string(), name],
                );
            }
            Some(Obj::Node(def)) if self.sema.is_op_def(def) => def,
            Some(_) => {
                return fail(format!(
                    "The symmetry function {name} must specify a set of permutations."
                ));
            }
        };
        let body = self.sema.op_def(op_def).body;
        let empty = self.empty_state();
        let fcns = self.eval(
            body,
            &Context::empty(),
            &empty,
            Some(&empty),
            eval_control::CLEAR,
        )?;
        if !matches!(fcns, Value::Set(_)) {
            return fail("The symmetry operator must specify a set of functions.");
        }
        let values = fcns
            .elements()?
            .expect("um conjunto é enumerável")
            .collect_all(0)?;
        if values.iter().any(|value| !matches!(value, Value::Fcn(_))) {
            return fail("The symmetry values must be function records.");
        }
        if self.sema.kind(body) != OP_APPL_KIND {
            panic!("ClassCastException: o corpo da simetria não é um OpApplNode");
        }
        let arg_nodes = self.sema.op_appl(body).operands.clone();
        let mut small_sets = String::new();
        let mut offenders = 0usize;
        // Se há tantos valores quanto conjuntos permutados, todos os conjuntos têm um elemento;
        // se há menos, alguns têm zero ou um.
        if arg_nodes.len() >= values.len() {
            for node in &arg_nodes {
                self.add_small_symmetry_set(*node, &mut small_sets);
                offenders += 1;
            }
        }
        let mut subgroup = None;
        if offenders == 0 {
            let group = permutation_subgroup(&fcns)?;
            let mut members: HashSet<(u32, u16)> = HashSet::new();
            for perm in &group {
                for model in perm.all_model_values() {
                    members.insert((model.val.get(), model.index));
                }
            }
            for node in &arg_nodes {
                if !self.symmetry_set_has_member(*node, &members)? {
                    self.add_small_symmetry_set(*node, &mut small_sets);
                    offenders += 1;
                }
            }
            subgroup = Some(group);
        }
        if offenders > 0 {
            let many = offenders > 1;
            sink::print_warning(
                ec::TLC_SYMMETRY_SET_TOO_SMALL,
                &[
                    if many { "s" } else { "" }.to_string(),
                    small_sets,
                    if many { "have" } else { "has" }.to_string(),
                    if many { "" } else { "s" }.to_string(),
                ],
            );
        }
        Ok(subgroup)
    }

    /// `getSetEnumValueFromArgumentNode(node)` e a procura de um valor de modelo do subgrupo nele.
    fn symmetry_set_has_member(&self, node: Nid, members: &HashSet<(u32, u16)>) -> VResult<bool> {
        let Some(set) = self.permuted_set_of(node) else {
            return Ok(true);
        };
        let mut elements = set.elements()?.expect("um conjunto é enumerável");
        while let Some(value) = elements.next_element()? {
            if let Value::Model(model) = &value {
                if members.contains(&(model.val.get(), model.index)) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// O conjunto enumerado que um argumento `Permutations(S)` permuta, se o argumento é isso.
    fn permuted_set_of(&self, node: Nid) -> Option<Value> {
        if self.sema.kind(node) != OP_APPL_KIND {
            return None;
        }
        let appl = self.sema.op_appl(node);
        if !self.sema.is_op_def(appl.operator) || &*self.sema.name(appl.operator) != PERMUTATIONS {
            return None;
        }
        if appl.operands.len() != 1 || self.sema.kind(appl.operands[0]) != OP_APPL_KIND {
            return None;
        }
        let inner = self.sema.op_appl(appl.operands[0]).operator;
        match self.tool_object(inner) {
            Some(Obj::Value(set @ Value::Set(_))) => Some(set),
            _ => None,
        }
    }

    /// `addToSubTwoSizedSymmetrySetList(node, list)`: o nome do conjunto como está escrito.
    fn add_small_symmetry_set(&self, node: Nid, list: &mut String) {
        let image = self.human_readable_image(node);
        let alias = if image.starts_with(PERMUTATIONS) {
            // `Permutations(S)`: o que está entre os parênteses.
            let end = image.len().saturating_sub(1).max(PERMUTATIONS.len() + 1);
            image[PERMUTATIONS.len() + 1..end].to_string()
        } else {
            image.clone()
        };
        let shown = self.overridden_spec_name(&alias).unwrap_or(alias);
        if !list.is_empty() {
            list.push_str(", and ");
        }
        list.push_str(&shown);
    }

    /// `config.getOverridenSpecNameForConfigName(name)`: o nome do lado esquerdo de `a <- name`.
    fn overridden_spec_name(&self, name: &str) -> Option<String> {
        let spec = lock(&self.spec);
        spec.config
            .overrides
            .iter()
            .find(|(_, rhs)| rhs.as_str() == name)
            .map(|(lhs, _)| lhs.clone())
    }

    /// `SyntaxTreeNode.getHumanReadableImage()` da árvore do nó.
    fn human_readable_image(&self, node: Nid) -> String {
        let stn = match &self.sema.node(node).stn {
            Some(stn) => stn.clone(),
            None => return String::new(),
        };
        readable(&stn)
    }
}

fn readable(stn: &Stn) -> String {
    let zero = stn.zero().unwrap_or_default();
    if !zero.is_empty() {
        let mut text = String::new();
        for child in &zero {
            text.push_str(&readable(child));
        }
        for child in stn.one().unwrap_or_default() {
            text.push_str(&readable(&child));
        }
        return text;
    }
    let image = stn.image();
    if image.starts_with("N_") || image.starts_with("Not a node") || image.starts_with("Token") {
        return String::new();
    }
    image
}
