//! A geração de expressões: o despacho por espécie de nó da árvore sintática.
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use tla_syntax::parser::kinds as k;

use super::{us_of, GenResult, Generator};
use crate::ast::*;
use crate::graph::*;
use crate::syntax::Stn;

fn resolve(name: &str) -> Us {
    Us::from(tla_syntax::parser::resolve_synonym(name))
}

impl Generator<'_> {
    /// `generateExpression(treeNode, cm)`: `Nid::NULL` é o `null` de Java.
    pub(crate) fn generate_expression(&mut self, tree_node: &Stn, cm: Nid) -> GenResult<Nid> {
        self.generate_expression_or_lap(tree_node, cm, false)
    }

    /// `functions.recursionCheck(name)`: se `name` é uma função em definição, a aplicação passa
    /// a ser recursiva.
    pub(crate) fn recursion_check(&mut self, name: &Us) -> bool {
        let found = self
            .functions
            .iter()
            .rev()
            .find(|(known, _)| known == name)
            .map(|&(_, oan)| oan);
        match found {
            Some(oan) => {
                self.s.reset_operator(oan, OP_RFS);
                true
            }
            None => false,
        }
    }

    /// Uma aplicação de operador de símbolo resolvido (`InfixExpr`, `PrefixExpr`, `PostfixExpr`).
    fn generate_symbol_application(
        &mut self,
        tree_node: &Stn,
        operator: Us,
        operands: &[&Stn],
        what: &str,
        cm: Nid,
    ) -> GenResult<Nid> {
        let Some(op) = self.st.resolve_symbol(self.s, &resolve(&operator)) else {
            let text = format!("Couldn't resolve {what} operator symbol `{operator}'.");
            self.error(tree_node, &text);
            return Ok(Nid::NULL);
        };
        let mut sns = Vec::with_capacity(operands.len());
        for operand in operands {
            sns.push(self.generate_expression(operand, cm)?);
        }
        self.s.new_op_appl_matching(op, sns, tree_node.clone(), cm)
    }

    /// `generateExpressionOrLAP(treeNode, cm, allowLabeledAP)`.
    pub(crate) fn generate_expression_or_lap(
        &mut self,
        tree_node: &Stn,
        cm: Nid,
        allow_labeled_ap: bool,
    ) -> GenResult<Nid> {
        let children = tree_node.heirs();
        match tree_node.kind() {
            k::N_Real => Ok(self.s.new_decimal(
                &children[0].image(),
                &children[2].image(),
                tree_node.clone(),
            )),
            k::N_Number => Ok(self
                .s
                .new_numeral(&children[0].image(), tree_node.clone())?),
            k::N_String => Ok(self.s.new_string(tree_node.clone(), true)),
            k::N_ParenExpr => self.generate_expression(&children[1], cm),
            k::N_InfixExpr => {
                let gen_id = self.generate_gen_id(&children[1], cm, false)?;
                let operator = gen_id.compound_us();
                let (left, right) = (&children[0], &children[2]);
                self.generate_infix(tree_node, operator, left, right, cm)
            }
            k::N_PrefixExpr => {
                let gen_id = self.generate_gen_id(&children[0], cm, true)?;
                let operator = gen_id.compound_us();
                self.generate_symbol_application(tree_node, operator, &[&children[1]], "prefix", cm)
            }
            k::N_PostfixExpr => {
                let gen_id = self.generate_gen_id(&children[1], cm, false)?;
                let operator = gen_id.compound_us();
                self.generate_symbol_application(
                    tree_node,
                    operator,
                    &[&children[0]],
                    "postfix",
                    cm,
                )
            }
            k::N_Times => {
                let count = children.len().div_ceil(2);
                let mut sns = Vec::with_capacity(count);
                for lvi in 0..count {
                    sns.push(self.generate_expression(&children[2 * lvi], cm)?);
                }
                Ok(self.s.new_op_appl_builtin(OP_CP, sns, tree_node.clone()))
            }
            k::N_SetEnumerate => {
                let size = (children.len() - 1) / 2;
                let mut sns = Vec::with_capacity(size);
                for lvi in 0..size {
                    sns.push(self.generate_expression(&children[2 * lvi + 1], cm)?);
                }
                Ok(self.s.new_op_appl_builtin(OP_SE, sns, tree_node.clone()))
            }
            k::N_GeneralId => self.generate_general_id(tree_node, cm),
            k::N_OpApplication => {
                let (gen_id_node, op_args) = (&children[0], &children[1]);
                if gen_id_node.kind() != k::N_GeneralId || op_args.kind() != k::N_OpArgs {
                    self.s.errors.add_abort(
                        &tree_node.location(),
                        "Internal error: OpAppl node with unexpected children.",
                        true,
                    )?;
                }
                let mut sel = self.gen_id_to_selector(gen_id_node)?;
                let last = sel.args.len() - 1;
                sel.args[last] = Some(op_args.clone());
                sel.sel_stn = tree_node.clone();
                self.selector_to_node(&sel, 0, false, false, cm)
            }
            k::N_Tuple => {
                let size = (children.len() - 1) / 2;
                let mut sns = Vec::with_capacity(size);
                for lvi in 0..size {
                    sns.push(self.generate_expression(&children[2 * lvi + 1], cm)?);
                }
                Ok(self.s.new_op_appl_builtin(OP_TUP, sns, tree_node.clone()))
            }
            k::N_FcnAppl => self.generate_function_application(tree_node, &children, cm),
            k::N_UnboundOrBoundChoose => self.process_choose(tree_node, &children, cm),
            k::N_BoundQuant => self.process_bound_quant(tree_node, &children, cm),
            k::N_UnboundQuant => self.process_unbound_quant(tree_node, &children, cm),
            k::N_IfThenElse => {
                let sns = vec![
                    self.generate_expression(&children[1], cm)?,
                    self.generate_expression(&children[3], cm)?,
                    self.generate_expression(&children[5], cm)?,
                ];
                Ok(self.s.new_op_appl_builtin(OP_ITE, sns, tree_node.clone()))
            }
            k::N_Case => self.process_case(tree_node, &children, cm),
            k::N_DisjList | k::N_ConjList => {
                let mut sns = Vec::with_capacity(children.len());
                for child in &children {
                    sns.push(self.generate_expression(&child.heirs()[1], cm)?);
                }
                let name = if tree_node.is_kind(k::N_DisjList) {
                    OP_DL
                } else {
                    OP_CL
                };
                Ok(self.s.new_op_appl_builtin(name, sns, tree_node.clone()))
            }
            k::N_RecordComponent => {
                let record = self.generate_expression(&children[0], cm)?;
                let field = self.s.new_string(children[2].clone(), false);
                Ok(self
                    .s
                    .new_op_appl_builtin(OP_RS, vec![record, field], tree_node.clone()))
            }
            k::N_SetOfFcns => {
                let sns = vec![
                    self.generate_expression(&children[1], cm)?,
                    self.generate_expression(&children[3], cm)?,
                ];
                Ok(self.s.new_op_appl_builtin(OP_SOF, sns, tree_node.clone()))
            }
            k::N_SubsetOf => self.process_subset_of(tree_node, &children, cm),
            k::N_SetOfAll => self.process_set_of_all(tree_node, &children, cm),
            k::N_RcdConstructor => self.process_rcd_forms(OP_RC, tree_node, &children, cm),
            k::N_SetOfRcds => self.process_rcd_forms(OP_SOR, tree_node, &children, cm),
            k::N_FcnConst => self.process_fcn_const(tree_node, &children, cm),
            k::N_ActionExpr | k::N_FairnessExpr => self.process_action(tree_node, &children, cm),
            k::N_Except => self.process_except(tree_node, &children, cm),
            k::N_LetIn => self.process_let_in(tree_node, &children, cm),
            k::N_Lambda => {
                self.error(
                    tree_node,
                    "LAMBDA expression used where an expression is required.",
                );
                Ok(Nid::NULL)
            }
            k::N_Label => {
                let label = self.generate_label(tree_node, cm)?;
                if self.s.label_is_assume_prove(label) && !allow_labeled_ap {
                    self.error(
                        tree_node,
                        "Labeled ASSUME/PROVE used where an expression is required.",
                    );
                }
                Ok(label)
            }
            _ => {
                let text = format!("Unsupported expression type `{}'.", tree_node.image());
                self.error(tree_node, &text);
                Ok(Nid::NULL)
            }
        }
    }

    fn generate_infix(
        &mut self,
        tree_node: &Stn,
        operator: Us,
        left: &Stn,
        right: &Stn,
        cm: Nid,
    ) -> GenResult<Nid> {
        self.generate_symbol_application(tree_node, operator, &[left, right], "infix", cm)
    }

    /// `N_GeneralId`: o `@` de um `EXCEPT` ou um identificador qualificado.
    fn generate_general_id(&mut self, tree_node: &Stn, cm: Nid) -> GenResult<Nid> {
        let heirs = tree_node.heirs();
        if heirs[1].kind() == k::IDENTIFIER
            && &*us_of(&heirs[1]) == "@"
            && heirs[0].heirs().is_empty()
        {
            return match (self.exc_stack.last(), self.exc_spec_stack.last()) {
                (Some(&exc), Some(&spec)) => Ok(self.s.new_at(exc, spec)),
                _ => {
                    self.error(tree_node, "@ used where its meaning is not defined.");
                    Ok(self.null_oan)
                }
            };
        }
        let selector = self.gen_id_to_selector(tree_node)?;
        let result = self.selector_to_node(&selector, 0, false, false, cm)?;
        if self.s.kind(result) == OP_APPL_KIND {
            let name = self.s.operator_name(result);
            self.recursion_check(&name);
        }
        Ok(result)
    }

    /// `N_FcnAppl`: `f[a]` ou `f[a, b]`, com a checagem da aridade de funções definidas.
    fn generate_function_application(
        &mut self,
        tree_node: &Stn,
        children: &[Stn],
        cm: Nid,
    ) -> GenResult<Nid> {
        let num_args = (children.len() - 2) / 2;
        let function = self.generate_expression(&children[0], cm)?;
        if function.is_null() {
            return Ok(Nid::NULL);
        }
        if self.s.kind(function) == OP_APPL_KIND {
            let name = self.s.operator_name(function);
            self.recursion_check(&name);
        }
        if matches!(self.s.node(function).data, Data::OpAppl(_)) {
            let func_operator = self.s.op_appl(function).operator;
            if self.s.is_op_def(func_operator) && self.s.kind(func_operator) == USER_DEFINED_OP_KIND
            {
                let body = self.s.op_def(func_operator).body;
                if !body.is_null()
                    && matches!(self.s.node(body).data, Data::OpAppl(_))
                    && matches!(&*self.s.operator_name(body), OP_NRFS | OP_RFS)
                {
                    let num_params = self.s.number_of_bounded_bound_symbols(body);
                    if num_args >= 2 && num_params != num_args {
                        let text = format!(
                            "Function '{}' is defined with {num_params} parameters, but is applied to {num_args} arguments.",
                            self.s.operator_name(function)
                        );
                        self.error(tree_node, &text);
                        return Ok(self.null_oan);
                    }
                }
            }
        }
        let argument = if num_args == 1 {
            self.generate_expression(&children[2], cm)?
        } else {
            let mut exprs = Vec::with_capacity(num_args);
            for lvi in 0..num_args {
                exprs.push(self.generate_expression(&children[2 + 2 * lvi], cm)?);
            }
            self.s.new_op_appl_builtin(OP_TUP, exprs, tree_node.clone())
        };
        Ok(self
            .s
            .new_op_appl_builtin(OP_FA, vec![function, argument], tree_node.clone()))
    }
}
