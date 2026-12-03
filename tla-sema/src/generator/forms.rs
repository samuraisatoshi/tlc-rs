//! As formas de expressão que ligam símbolos ou agrupam operandos: `CHOOSE`, quantificadores,
//! `CASE`, `{x \in S : P}`, `{f(x) : x \in S}`, `[x \in S |-> e]`, registros, ações e `EXCEPT`.
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use tla_syntax::parser::kinds as k;

use super::{us_of, GenResult, Generator};
use crate::ast::*;
use crate::graph::*;
use crate::syntax::Stn;

impl Generator<'_> {
    /// Os símbolos de uma ligação `x` ou `<<x, y>>`: `(símbolos, é tupla)`.
    fn bound_identifiers(&mut self, binder: &Stn, position: &Stn, cm: Nid) -> (Vec<Nid>, bool) {
        if binder.is_kind(k::N_IdentifierTuple) {
            let items = binder.heirs();
            let mut symbols = Vec::new();
            for lvj in 0..items.len() / 2 {
                let item = &items[2 * lvj + 1];
                symbols.push(self.s.new_formal_param(
                    &us_of(item),
                    0,
                    Some(item.clone()),
                    Some(&self.st),
                    cm,
                ));
            }
            (symbols, true)
        } else {
            let symbol = self.s.new_formal_param(
                &us_of(binder),
                0,
                Some(position.clone()),
                Some(&self.st),
                cm,
            );
            (vec![symbol], false)
        }
    }

    /// `processChoose(treeNode, children, cm)`.
    pub(crate) fn process_choose(
        &mut self,
        tree_node: &Stn,
        children: &[Stn],
        cm: Nid,
    ) -> GenResult<Nid> {
        let bound = children[2].heirs();
        let context = self.new_context();
        self.st.push_context(context);
        let result = if bound.is_empty() {
            // `CHOOSE x : P`: o símbolo toma a posição de `children[0]`
            let (symbols, _tuple) = self.bound_identifiers(&children[1], &children[0], cm);
            self.push_formal_params(symbols.clone());
            let body = self.generate_expression(&children[4], cm)?;
            self.pop_formal_params();
            self.s
                .new_op_appl_unbounded(OP_UC, vec![body], Some(symbols), tree_node.clone())
        } else {
            let domain = self.generate_expression(&bound[1], cm)?;
            let (symbols, tuple) = self.bound_identifiers(&children[1], &children[1], cm);
            self.push_formal_params(symbols.clone());
            let body = self.generate_expression(&children[4], cm)?;
            self.pop_formal_params();
            self.s.new_op_appl_bounded(
                OP_BC,
                None,
                vec![body],
                Some(vec![symbols]),
                Some(vec![tuple]),
                vec![domain],
                tree_node.clone(),
            )
        };
        self.st.pop_context();
        Ok(result)
    }

    /// `processBoundQuant(treeNode, children, cm)`.
    pub(crate) fn process_bound_quant(
        &mut self,
        tree_node: &Stn,
        children: &[Stn],
        cm: Nid,
    ) -> GenResult<Nid> {
        let length = (children.len() - 2) / 2;
        let context = self.new_context();
        self.st.push_context(context);
        let bounds = self.process_quant_bound_args(children, 1, length, cm)?;
        self.push_formal_params(Generator::flatten_params(&bounds.symbols));
        let body = self.generate_expression(&children[children.len() - 1], cm)?;
        self.pop_formal_params();
        self.st.pop_context();
        let quantifier = us_of(&children[0]);
        let name = if &*quantifier == "\\E" || &*quantifier == "\\exists" {
            OP_BE
        } else {
            OP_BF
        };
        Ok(self.s.new_op_appl_bounded(
            name,
            None,
            vec![body],
            Some(bounds.symbols),
            Some(bounds.tuples),
            bounds.domains,
            tree_node.clone(),
        ))
    }

    /// `processUnboundQuant(treeNode, children, cm)`.
    pub(crate) fn process_unbound_quant(
        &mut self,
        tree_node: &Stn,
        children: &[Stn],
        cm: Nid,
    ) -> GenResult<Nid> {
        let quantifier = us_of(&children[0]);
        let name = match &*quantifier {
            "\\E" | "\\exists" => OP_UE,
            "\\A" | "\\always" => OP_UF,
            "\\EE" => OP_TE,
            _ => OP_TF,
        };
        let length = (children.len() - 2) / 2;
        let context = self.new_context();
        self.st.push_context(context);
        let mut symbols = Vec::with_capacity(length);
        for lvi in 0..length {
            let item = &children[2 * lvi + 1];
            symbols.push(self.s.new_formal_param(
                &us_of(item),
                0,
                Some(item.clone()),
                Some(&self.st),
                cm,
            ));
        }
        self.push_formal_params(symbols.clone());
        let body = self.generate_expression(&children[children.len() - 1], cm)?;
        self.pop_formal_params();
        self.st.pop_context();
        Ok(self
            .s
            .new_op_appl_unbounded(name, vec![body], Some(symbols), tree_node.clone()))
    }

    /// `processCase(treeNode, children, cm)`.
    pub(crate) fn process_case(
        &mut self,
        tree_node: &Stn,
        children: &[Stn],
        cm: Nid,
    ) -> GenResult<Nid> {
        let arms = children.len() / 2;
        let mut pairs = Vec::with_capacity(arms);
        for lvi in 0..arms {
            let arm = &children[2 * lvi + 1];
            let ss = arm.heirs();
            let guard = if arm.is_kind(k::N_OtherArm) {
                Nid::NULL
            } else {
                self.generate_expression(&ss[0], cm)?
            };
            let result = self.generate_expression(&ss[2], cm)?;
            pairs.push(
                self.s
                    .new_op_appl_builtin(OP_PAIR, vec![guard, result], arm.clone()),
            );
        }
        Ok(self
            .s
            .new_op_appl_builtin(OP_CASE, pairs, tree_node.clone()))
    }

    /// `processSubsetOf(treeNode, children, cm)`: `{x \in S : P}`.
    pub(crate) fn process_subset_of(
        &mut self,
        tree_node: &Stn,
        children: &[Stn],
        cm: Nid,
    ) -> GenResult<Nid> {
        let domain = self.generate_expression(&children[3], cm)?;
        let context = self.new_context();
        self.st.push_context(context);
        let (symbols, tuple) = self.bound_identifiers(&children[1], &children[1], cm);
        self.push_formal_params(symbols.clone());
        let body = self.generate_expression(&children[5], cm)?;
        self.pop_formal_params();
        self.st.pop_context();
        Ok(self.s.new_op_appl_bounded(
            OP_SSO,
            None,
            vec![body],
            Some(vec![symbols]),
            Some(vec![tuple]),
            vec![domain],
            tree_node.clone(),
        ))
    }

    /// `processSetOfAll(treeNode, children, cm)`: `{e : x \in S}`.
    pub(crate) fn process_set_of_all(
        &mut self,
        tree_node: &Stn,
        children: &[Stn],
        cm: Nid,
    ) -> GenResult<Nid> {
        let length = (children.len() - 3) / 2;
        let context = self.new_context();
        self.st.push_context(context);
        let bounds = self.process_quant_bound_args(children, 3, length, cm)?;
        self.push_formal_params(Generator::flatten_params(&bounds.symbols));
        let body = self.generate_expression(&children[1], cm)?;
        self.pop_formal_params();
        self.st.pop_context();
        Ok(self.s.new_op_appl_bounded(
            OP_SOA,
            None,
            vec![body],
            Some(bounds.symbols),
            Some(bounds.tuples),
            bounds.domains,
            tree_node.clone(),
        ))
    }

    /// `processFcnConst(treeNode, children, cm)`: `[x \in S |-> e]`.
    pub(crate) fn process_fcn_const(
        &mut self,
        tree_node: &Stn,
        children: &[Stn],
        cm: Nid,
    ) -> GenResult<Nid> {
        let length = (children.len() - 3) / 2;
        let context = self.new_context();
        self.st.push_context(context);
        let bounds = self.process_quant_bound_args(children, 1, length, cm)?;
        self.push_formal_params(Generator::flatten_params(&bounds.symbols));
        let body = self.generate_expression(&children[children.len() - 2], cm)?;
        self.pop_formal_params();
        self.st.pop_context();
        Ok(self.s.new_op_appl_bounded(
            OP_FC,
            None,
            vec![body],
            Some(bounds.symbols),
            Some(bounds.tuples),
            bounds.domains,
            tree_node.clone(),
        ))
    }

    /// `processRcdForms(operator, treeNode, children, cm)`: `[a |-> 1]` e `[a : S]`.
    pub(crate) fn process_rcd_forms(
        &mut self,
        operator: &str,
        tree_node: &Stn,
        children: &[Stn],
        cm: Nid,
    ) -> GenResult<Nid> {
        let length = (children.len() - 1) / 2;
        let mut pairs = Vec::with_capacity(length);
        let mut labels: Vec<Us> = Vec::with_capacity(length);
        for lvi in 0..length {
            let field = children[2 * lvi + 1].heirs();
            let label = self.s.new_string(field[0].clone(), false);
            let name = match &self.s.node(label).data {
                Data::Str { value } => value.clone(),
                other => panic!("ClassCastException: {other:?} não é StringNode"),
            };
            for previous in &labels {
                if name == *previous {
                    self.error(&field[0], "Non-unique fields in constructor.");
                }
            }
            labels.push(name);
            let value = self.generate_expression(&field[2], cm)?;
            pairs.push(self.s.new_op_appl_builtin(
                OP_PAIR,
                vec![label, value],
                children[2 * lvi + 1].clone(),
            ));
        }
        Ok(self
            .s
            .new_op_appl_builtin(operator, pairs, tree_node.clone()))
    }

    /// `processAction(treeNode, children, cm)`: `[A]_v`, `<<A>>_v`, `WF_v(A)`, `SF_v(A)`.
    pub(crate) fn process_action(
        &mut self,
        tree_node: &Stn,
        children: &[Stn],
        cm: Nid,
    ) -> GenResult<Nid> {
        let image = us_of(&children[0]);
        let name = match &*image {
            "<<" => OP_AA,
            "[" => OP_SA,
            "SF_" => OP_SF,
            "WF_" => OP_WF,
            other => other,
        };
        let operands = vec![
            self.generate_expression(&children[1], cm)?,
            self.generate_expression(&children[3], cm)?,
        ];
        Ok(self
            .s
            .new_op_appl_builtin(name, operands, tree_node.clone()))
    }

    /// `processExcept(treeNode, children, cm)`.
    pub(crate) fn process_except(
        &mut self,
        tree_node: &Stn,
        children: &[Stn],
        cm: Nid,
    ) -> GenResult<Nid> {
        let num_excepts = (children.len() - 3) / 2;
        let mut operands = vec![Nid::NULL; num_excepts + 1];
        operands[0] = self.generate_expression(&children[1], cm)?;
        let exc_node = self
            .s
            .new_op_appl_builtin(OP_EXC, operands.clone(), tree_node.clone());
        for ix in 0..num_excepts {
            let spec = children[3 + 2 * ix].heirs();
            let slength = spec.len() - 3;
            let mut components = Vec::with_capacity(slength);
            for comp in 0..slength {
                let part = spec[1 + comp].heirs();
                if &*us_of(&part[0]) == "[" {
                    if part.len() > 3 {
                        let count = (part.len() - 1) / 2;
                        let mut items = Vec::with_capacity(count);
                        for arg in 0..count {
                            items.push(self.generate_expression(&part[1 + 2 * arg], cm)?);
                        }
                        components.push(self.s.new_op_appl_builtin(
                            OP_TUP,
                            items,
                            spec[2 * comp + 1].clone(),
                        ));
                    } else {
                        components.push(self.generate_expression(&part[1], cm)?);
                    }
                } else {
                    components.push(self.s.new_string(part[1].clone(), false));
                }
            }
            let sequence =
                self.s
                    .new_op_appl_builtin(OP_SEQ, components, children[3 + 2 * ix].clone());
            let spec_node = self.s.new_op_appl_builtin(
                OP_PAIR,
                vec![sequence, Nid::NULL],
                children[3 + 2 * ix].clone(),
            );
            self.exc_spec_stack.push(spec_node);
            self.exc_stack.push(exc_node);
            let value = self.generate_expression(&spec[spec.len() - 1], cm)?;
            self.s.op_appl_mut(spec_node).operands[1] = value;
            self.exc_spec_stack.pop();
            self.exc_stack.pop();
            operands[ix + 1] = spec_node;
            self.s.op_appl_mut(exc_node).operands = operands.clone();
        }
        Ok(exc_node)
    }
}
