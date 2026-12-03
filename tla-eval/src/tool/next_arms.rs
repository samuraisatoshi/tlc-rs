//! Os braços de operador de `getNextStatesAppl`: disjunção, quantificadores, aplicação de função, ações, `IF`, `CASE`, igualdade, pertinência, implicação e a expressão booleana comum.
//!
//! Derivado de `tlc2/tool/impl/Tool.java (getNextStatesAppl)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE. Separado de `next_appl` só para respeitar o limite de tamanho por arquivo; o despacho continua lá.

use crate::action::{item_kind, Action, ActionItemList};
use crate::context::Context;
use crate::opcode::*;
use crate::state::{State, StateMut};
use crate::tool::{NextStateFunctor, ToolInner};
use crate::values::FcnLambdaValue;
use std::sync::Arc;
use tla_msg::ec;
use tla_sema::graph::Nid;
use tla_value::error::{fail, fail_params, VResult};
use tla_value::Value;

type Next<'a> = &'a mut dyn NextStateFunctor;

impl ToolInner {
    pub(super) fn next_disjunction(
        &self,
        action: &Action,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        for arg in &self.sema.op_appl(pred).operands {
            self.get_next_states_node(action, *arg, acts, c, s0, s1, nss)?;
        }
        Ok(())
    }

    pub(super) fn next_exists(
        &self,
        action: &Action,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        let body = self.sema.op_appl(pred).operands[0];
        let visited = self.for_each_range_value(
            pred,
            c,
            s0,
            Some(&State::Mut(Arc::clone(s1))),
            eval_control::CLEAR,
            |c1| {
                self.get_next_states_node(action, body, acts, &c1, s0, s1, nss)?;
                Ok(false)
            },
        )?;
        if visited.is_some() {
            return Ok(());
        }
        let mut contexts = self.contexts(
            pred,
            c,
            s0,
            Some(&State::Mut(Arc::clone(s1))),
            eval_control::CLEAR,
        )?;
        while let Some(c1) = contexts.next_context()? {
            self.get_next_states_node(action, body, acts, &c1, s0, s1, nss)?;
        }
        Ok(())
    }

    pub(super) fn next_forall(
        &self,
        action: &Action,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        let body = self.sema.op_appl(pred).operands[0];
        let mut first = None;
        let mut acts1 = acts.clone();
        let visited = self.for_each_range_value(
            pred,
            c,
            s0,
            Some(&State::Mut(Arc::clone(s1))),
            eval_control::CLEAR,
            |c1| {
                if first.is_none() {
                    first = Some(c1);
                } else {
                    acts1 = acts1.cons(body, c1, item_kind::PRED);
                }
                Ok(false)
            },
        )?;
        if visited.is_some() {
            return match first {
                None => self.get_next_states_acts(action, acts, s0, s1, nss),
                Some(c1) => self.get_next_states_node(action, body, &acts1, &c1, s0, s1, nss),
            };
        }
        let mut contexts = self.contexts(
            pred,
            c,
            s0,
            Some(&State::Mut(Arc::clone(s1))),
            eval_control::CLEAR,
        )?;
        match contexts.next_context()? {
            None => self.get_next_states_acts(action, acts, s0, s1, nss),
            Some(c1) => {
                let mut acts1 = acts.clone();
                while let Some(c2) = contexts.next_context()? {
                    acts1 = acts1.cons(body, c2, item_kind::PRED);
                }
                self.get_next_states_node(action, body, &acts1, &c1, s0, s1, nss)
            }
        }
    }

    pub(super) fn next_function_application(
        &self,
        action: &Action,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        let args = &self.sema.op_appl(pred).operands;
        let mut fval = self.eval(
            args[0],
            c,
            s0,
            Some(&State::Mut(Arc::clone(s1))),
            eval_control::KEEP_LAZY,
        )?;
        if let Some(fcn) = FcnLambdaValue::of(&fval) {
            match fcn.cached_rcd() {
                None => {
                    let c1 = self.get_fcn_context(
                        fcn,
                        &fval,
                        args,
                        c,
                        s0,
                        Some(&State::Mut(Arc::clone(s1))),
                        eval_control::CLEAR,
                    )?;
                    return self.get_next_states_node(action, fcn.body, acts, &c1, s0, s1, nss);
                }
                Some(rcd) => fval = rcd,
            }
        }
        if !fval.is_applicable() {
            return fail(format!(
                "In computing next states, a non-function ({}) was applied as a function.\n{}",
                fval.kind_string(),
                self.node_text(pred)
            ));
        }
        let arg_val = self.eval(
            args[1],
            c,
            s0,
            Some(&State::Mut(Arc::clone(s1))),
            eval_control::CLEAR,
        )?;
        let bval = fval.apply_with(&arg_val, eval_control::CLEAR)?;
        let Value::Bool(flag) = bval else {
            return fail_params(
                ec::TLC_EXPECTED_EXPRESSION_IN_COMPUTING2,
                &[
                    "next states".to_string(),
                    "boolean".to_string(),
                    self.node_text(pred),
                ],
            );
        };
        if flag {
            return self.get_next_states_acts(action, acts, s0, s1, nss);
        }
        Ok(())
    }

    pub(super) fn next_angle_action(
        &self,
        action: &Action,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        let args = &self.sema.op_appl(pred).operands;
        let acts1 = acts.cons(args[1], c.clone(), item_kind::CHANGED);
        self.get_next_states_node(action, args[0], &acts1, c, s0, s1, nss)
    }

    pub(super) fn next_square_action(
        &self,
        action: &Action,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        let args = &self.sema.op_appl(pred).operands;
        self.get_next_states_node(action, args[0], acts, c, s0, s1, nss)?;
        self.process_unchanged(action, args[1], acts, c, s0, s1, nss)
    }

    pub(super) fn next_if_then_else(
        &self,
        action: &Action,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        let args = &self.sema.op_appl(pred).operands;
        let guard = self.eval(
            args[0],
            c,
            s0,
            Some(&State::Mut(Arc::clone(s1))),
            eval_control::CLEAR,
        )?;
        let Value::Bool(flag) = guard else {
            return fail(format!(
                "In computing next states, a non-boolean expression ({}) was used as the condition of an IF.{}",
                guard.kind_string(),
                self.node_text(pred)
            ));
        };
        let branch = if flag { args[1] } else { args[2] };
        self.get_next_states_node(action, branch, acts, c, s0, s1, nss)
    }

    pub(super) fn next_case(
        &self,
        action: &Action,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        let mut other: Option<Nid> = None;
        for pair_node in &self.sema.op_appl(pred).operands {
            let pair_args = &self.sema.op_appl(*pair_node).operands;
            if pair_args[0].is_null() {
                other = Some(pair_args[1]);
            } else {
                let bval = self.eval(
                    pair_args[0],
                    c,
                    s0,
                    Some(&State::Mut(Arc::clone(s1))),
                    eval_control::CLEAR,
                )?;
                let Value::Bool(flag) = bval else {
                    return fail(format!(
                        "In computing next states, a non-boolean expression ({}) was used as a guard condition of a CASE.\n{}",
                        bval.kind_string(),
                        self.node_text(pair_args[1])
                    ));
                };
                if flag {
                    return self.get_next_states_node(action, pair_args[1], acts, c, s0, s1, nss);
                }
            }
        }
        let Some(other) = other else {
            return fail(format!(
                "In computing next states, TLC encountered a CASE with no conditions true.\n{}",
                self.node_text(pred)
            ));
        };
        self.get_next_states_node(action, other, acts, c, s0, s1, nss)
    }

    pub(super) fn next_equals(
        &self,
        action: &Action,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        let args = &self.sema.op_appl(pred).operands;
        let var = self.get_primed_var(args[0], c, false);
        match var {
            None => {
                let bval = self.eval(
                    pred,
                    c,
                    s0,
                    Some(&State::Mut(Arc::clone(s1))),
                    eval_control::CLEAR,
                )?;
                if !Self::bool_cast(&bval) {
                    return Ok(());
                }
            }
            Some(var) => {
                let var_name = self.name_tok(var);
                let lval = s1.lookup_owned(var_name);
                let rval = self.eval(
                    args[1],
                    c,
                    s0,
                    Some(&State::Mut(Arc::clone(s1))),
                    eval_control::CLEAR,
                )?;
                match lval {
                    None => {
                        Arc::make_mut(s1).bind(var_name, rval);
                        self.get_next_states_acts(action, acts, s0, s1, nss)?;
                        Arc::make_mut(s1).unbind(var_name);
                        return Ok(());
                    }
                    Some(lval) => {
                        if !lval.equals(&rval)? {
                            return Ok(());
                        }
                    }
                }
            }
        }
        self.get_next_states_acts(action, acts, s0, s1, nss)
    }

    pub(super) fn next_member(
        &self,
        action: &Action,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        let args = &self.sema.op_appl(pred).operands;
        let var = self.get_primed_var(args[0], c, false);
        match var {
            None => {
                let bval = self.eval(
                    pred,
                    c,
                    s0,
                    Some(&State::Mut(Arc::clone(s1))),
                    eval_control::CLEAR,
                )?;
                if !Self::bool_cast(&bval) {
                    return Ok(());
                }
            }
            Some(var) => {
                let var_name = self.name_tok(var);
                let lval = s1.lookup_owned(var_name);
                let rval = self.eval(
                    args[1],
                    c,
                    s0,
                    Some(&State::Mut(Arc::clone(s1))),
                    eval_control::CLEAR,
                )?;
                match lval {
                    None => {
                        if !rval.is_enumerable() {
                            return self.next_not_enumerable(pred);
                        }
                        let mut elements = rval.elements()?.expect("enumerável");
                        while let Some(elem) = elements.next_element()? {
                            Arc::make_mut(s1).bind(var_name, elem);
                            self.get_next_states_acts(action, acts, s0, s1, nss)?;
                            Arc::make_mut(s1).unbind(var_name);
                        }
                        return Ok(());
                    }
                    Some(lval) => {
                        if !rval.member(&lval)? {
                            return Ok(());
                        }
                    }
                }
            }
        }
        self.get_next_states_acts(action, acts, s0, s1, nss)
    }

    #[cold]
    #[inline(never)]
    fn next_not_enumerable(&self, pred: Nid) -> VResult<()> {
        fail(format!(
            "In computing next states, the right side of \\IN is not enumerable.\n{}",
            self.node_text(pred)
        ))
    }

    pub(super) fn next_implies(
        &self,
        action: &Action,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        let args = &self.sema.op_appl(pred).operands;
        let bval = self.eval(
            args[0],
            c,
            s0,
            Some(&State::Mut(Arc::clone(s1))),
            eval_control::CLEAR,
        )?;
        let Value::Bool(flag) = bval else {
            return fail(format!(
                "In computing next states of a predicate of the form P => Q, P was\n{}.\n{}",
                bval.kind_string(),
                self.node_text(pred)
            ));
        };
        if flag {
            self.get_next_states_node(action, args[1], acts, c, s0, s1, nss)
        } else {
            self.get_next_states_acts(action, acts, s0, s1, nss)
        }
    }

    /// Qualquer outro operador: a fórmula inteira é um booleano que se avalia.
    pub(super) fn next_boolean_expression(
        &self,
        action: &Action,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        let bval = self.eval(
            pred,
            c,
            s0,
            Some(&State::Mut(Arc::clone(s1))),
            eval_control::CLEAR,
        )?;
        let Value::Bool(flag) = bval else {
            return fail_params(
                ec::TLC_EXPECTED_EXPRESSION_IN_COMPUTING,
                &[
                    "next states".to_string(),
                    "boolean".to_string(),
                    bval.text()?,
                    self.node_text(pred),
                ],
            );
        };
        if flag {
            return self.get_next_states_acts(action, acts, s0, s1, nss);
        }
        Ok(())
    }
}
