//! O fecho de `selectorToNode`: depois de percorrer o seletor, monta o nó que ele nomeia
//! (aplicação do operador, argumento de operador, `LAMBDA` sobre os parâmetros abertos, com as
//! substituições de instâncias em volta).
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use super::selector::Selector;
use super::selector_node::{Walk, FINDING_OP_NAME};
use super::{GenResult, Generator};
use crate::ast::*;
use crate::graph::*;
use crate::syntax::Stn;

impl Generator<'_> {
    /// As verificações e a montagem que seguem o laço de `selectorToNode`.
    pub(crate) fn finish_selection(
        &mut self,
        sel: &Selector,
        mut w: Walk,
        expected_arity: i32,
        is_fact: bool,
        is_def: bool,
        cm: Nid,
    ) -> GenResult<Nid> {
        let null = self.null_oan;
        let stn = sel.sel_stn.clone();
        let mut kind = self.s.kind(w.cur_node);
        if kind == ASSUME_PROVE_KIND {
            if is_fact {
                return Ok(w.cur_node);
            }
            self.error(&stn, "Selected ASSUME/PROVE instead of expression.");
            return Ok(null);
        }
        if kind == NEW_SYMB_KIND {
            if is_fact {
                return Ok(w.cur_node);
            }
            self.error(
                &stn,
                "Selected a NEW declaration as an expression or operator.",
            );
            return Ok(null);
        }
        if expected_arity < 0 {
            let defined_operator = kind == USER_DEFINED_OP_KIND
                || kind == THM_OR_ASSUMP_DEF_KIND
                || kind == NUMBERED_PROOF_STEP_KIND
                || (kind == MODULE_INSTANCE_KIND && is_def);
            if w.prev_mode != FINDING_OP_NAME || !defined_operator {
                self.error(&stn, "DEF clause entry should describe a defined operator.");
                return Ok(null);
            }
            if kind == NUMBERED_PROOF_STEP_KIND {
                let step = self.s.op_def(w.cur_node).step_node;
                if self.s.kind(step) != DEF_STEP_KIND {
                    self.error(&stn, "DEF clause entry refers to a non-definition step.");
                    return Ok(null);
                }
            }
            return Ok(w.cur_node);
        }
        if kind == NUMBERED_PROOF_STEP_KIND {
            let text = if is_fact {
                "Step number of non-fact used as a fact"
            } else {
                "Step number of non-expression step used as an expression."
            };
            self.error(&stn, text);
            return Ok(null);
        }
        if expected_arity > 0 {
            let mut temp = w.params.len() as i32;
            if kind == OP_ARG_KIND || w.prev_mode == FINDING_OP_NAME {
                temp += self.s.arity(w.cur_node);
            }
            if expected_arity != temp {
                let text =
                    format!("Expected arity {expected_arity} but found operator of arity {temp}.");
                self.error(&stn, &text);
                return Ok(null);
            }
        }
        let op_def_args = w.op_def_args.clone();
        if w.prev_mode == FINDING_OP_NAME && w.params.len() + w.subst_in_prefix.len() > 0 {
            let node_params = if kind == USER_DEFINED_OP_KIND {
                self.s.op_def(w.cur_node).params.clone().unwrap_or_default()
            } else {
                if kind != THM_OR_ASSUMP_DEF_KIND {
                    let at = sel.ops_stn[sel.ops_stn.len() - 1].clone();
                    return self.abort(
                        &at,
                        "Internal Error:  Found unexpected node kind after FindingOpName",
                    );
                }
                self.s.thm_params(w.cur_node)
            };
            w.all_args.extend(op_def_args.iter().copied());
            let mut temp = Vec::with_capacity(node_params.len());
            for pm in node_params {
                let name = self.s.name(pm);
                let arity = self.s.arity(pm);
                let pm_stn = self.s.node(pm).stn.clone();
                let new_pm = self.s.new_formal_param(&name, arity, pm_stn, None, cm);
                let argument = if arity == 0 {
                    self.s
                        .new_op_appl_matching(new_pm, Vec::new(), stn.clone(), cm)?
                } else {
                    self.s.new_op_arg(new_pm, stn.clone(), cm)
                };
                temp.push(argument);
                w.params.push(new_pm);
            }
            w.cur_node = self
                .s
                .new_op_appl_matching(w.cur_node, temp, stn.clone(), cm)?;
            kind = self.s.kind(w.cur_node);
        }
        if kind == OP_ARG_KIND {
            if expected_arity == 0 {
                self.error(&stn, "Selected operator argument when expression expected.");
                return Ok(null);
            }
            let arg_arity = self.s.arity(w.cur_node);
            let temp = w.params.len() as i32 + arg_arity;
            if expected_arity != temp {
                let text = format!(
                    "Expected operator of arity {expected_arity} but selected operator has arity {temp}."
                );
                self.error(&stn, &text);
                return Ok(null);
            }
            if w.params.len() + w.subst_in_prefix.len() > 0 {
                for n in 0..arg_arity {
                    let name = Us::from(format!("NewParam{n}"));
                    tla_intern::intern(&name);
                    let param =
                        self.s
                            .new_formal_param(&name, 0, Some(Stn::builtin(&name)), None, cm);
                    w.params.push(param);
                }
                let op = match &self.s.node(w.cur_node).data {
                    Data::OpArg(arg) => arg.op,
                    other => panic!("ClassCastException: {other:?} não é OpArgNode"),
                };
                w.cur_node =
                    self.s
                        .new_op_appl_matching(op, op_def_args.clone(), stn.clone(), cm)?;
                kind = self.s.kind(w.cur_node);
            }
        }
        if !is_fact
            && ((kind == THM_OR_ASSUMP_DEF_KIND
                && self.s.kind(self.s.thm_body(w.cur_node)) == ASSUME_PROVE_KIND)
                || (kind == LABEL_KIND && self.s.label_is_assume_prove(w.cur_node)))
        {
            self.error(&stn, "ASSUME/PROVE used where an expression is required.");
            return Ok(null);
        }
        if !is_fact && kind == THM_OR_ASSUMP_DEF_KIND {
            let body = self.s.thm_body(w.cur_node);
            if self.s.kind(body) == OP_APPL_KIND {
                let kind_text = match &*self.s.operator_name(body) {
                    OP_QED => Some("QED step"),
                    OP_PFCASE => Some("CASE"),
                    OP_HAVE => Some("HAVE"),
                    OP_TAKE => Some("TAKE"),
                    OP_PICK => Some("PICK"),
                    OP_WITNESS => Some("WITNESS"),
                    OP_SUFFICES => Some("SUFFICES"),
                    _ => None,
                };
                if let Some(text) = kind_text {
                    self.error(
                        &stn,
                        &format!("{text} proof step selected instead of expression."),
                    );
                    return Ok(null);
                }
            }
        }
        if matches!(
            kind,
            USER_DEFINED_OP_KIND
                | CONSTANT_DECL_KIND
                | VARIABLE_DECL_KIND
                | FORMAL_PARAM_KIND
                | BUILT_IN_KIND
                | BOUND_SYMBOL_KIND
                | THM_OR_ASSUMP_DEF_KIND
                | NEW_CONSTANT_KIND
                | NEW_VARIABLE_KIND
                | NEW_STATE_KIND
                | NEW_ACTION_KIND
                | NEW_TEMPORAL_KIND
        ) {
            if expected_arity > 0 {
                return Ok(self.s.new_op_arg(w.cur_node, stn, cm));
            }
            let oan = self
                .s
                .new_op_appl_matching(w.cur_node, op_def_args, stn, cm)?;
            self.s.op_appl_mut(oan).sub_expression_of = w.sub_expr_of;
            return Ok(oan);
        }
        if kind == OP_ARG_KIND {
            return Ok(w.cur_node);
        }
        if kind == MODULE_INSTANCE_KIND {
            if is_fact || is_def {
                return Ok(w.cur_node);
            }
            self.error(&stn, "Module instantiation selected instead of expression.");
            return Ok(null);
        }
        if !self.s.is_expr_node(w.cur_node) {
            return self.abort(&stn, "Internal error: Expected expression node.");
        }
        self.finish_with_lambda(sel, w, expected_arity, cm)
    }

    /// A parte final: envolve a expressão nas substituições e, se há parâmetros abertos, num
    /// `LAMBDA`.
    fn finish_with_lambda(
        &mut self,
        sel: &Selector,
        w: Walk,
        expected_arity: i32,
        cm: Nid,
    ) -> GenResult<Nid> {
        let stn = sel.sel_stn.clone();
        let null = self.null_oan;
        let mut expr = w.cur_node;
        for &prefix in w.subst_in_prefix.iter().rev() {
            expr = self.s.subst_in_around(prefix, expr);
        }
        let params = w.params.clone();
        let lambda = if params.is_empty() {
            Nid::NULL
        } else {
            self.s.new_op_def(
                &Us::from("LAMBDA"),
                USER_DEFINED_OP_KIND,
                Some(params.clone()),
                false,
                expr,
                cm,
                None,
                stn.clone(),
                true,
                Nid::NULL,
            )
        };
        if expected_arity > 0 {
            if params.len() as i32 != expected_arity {
                let text = format!(
                    "Expected operator argument with arity {expected_arity} but found one of arity {}.",
                    params.len()
                );
                self.error(&stn, &text);
                return Ok(null);
            }
            return Ok(self.s.new_op_arg(lambda, stn, cm));
        }
        if params.len() != w.all_args.len() {
            let text = format!(
                "Expected {} arguments but found {}.",
                params.len(),
                w.all_args.len()
            );
            self.error(&stn, &text);
            return Ok(null);
        }
        if params.is_empty() {
            let nop = self.s.new_op_appl_builtin(OP_NOP, vec![expr], stn);
            self.s.op_appl_mut(nop).sub_expression_of = w.sub_expr_of;
            return Ok(nop);
        }
        let oan = self.s.new_op_appl_matching(lambda, w.all_args, stn, cm)?;
        self.s.op_appl_mut(oan).sub_expression_of = w.sub_expr_of;
        Ok(oan)
    }
}
