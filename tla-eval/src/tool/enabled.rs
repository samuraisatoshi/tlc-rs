//! O cálculo de `ENABLED`: há algum estado seguinte que satisfaz a ação? Percorre a ação como `getNextStates`, mas com uma lista persistente de ligações (`TLCStateFun`) e parando no primeiro sucesso.
//!
//! Derivado de `tlc2/tool/impl/Tool.java (enabled, enabledAppl, enabledUnchanged)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use tla_msg::ec;
use tla_sema::ast::*;
use tla_sema::graph::{Data, Nid};
use tla_value::error::{fail, fail_params, VResult};
use tla_value::Value;

use crate::action::{item_kind, ActionItemList};
use crate::context::Context;
use crate::obj::Obj;
use crate::opcode::*;
use crate::state::{State, StateFun};
use crate::tool::ToolInner;
use crate::values::{FcnLambdaValue, LazyValue, MethodValue};

impl ToolInner {
    /// `enabled(pred, acts, c, s0, s1)`: o estado de ligações que mostra a ação habilitada, ou
    /// `None`.
    pub fn enabled(
        &self,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &StateFun,
    ) -> VResult<Option<StateFun>> {
        crate::callstack::guard()?;
        let _frame = crate::callstack::enter(pred);
        let result = self.enabled_impl(pred, acts, c, s0, s1);
        if let Err(error) = &result {
            crate::callstack::note_error(error.class);
        }
        result
    }

    fn enabled_impl(
        &self,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &StateFun,
    ) -> VResult<Option<StateFun>> {
        match self.sema.kind(pred) {
            OP_APPL_KIND => self.enabled_appl(pred, acts, c, s0, s1),
            LET_IN_KIND => {
                let Data::LetIn(let_in) = &self.sema.node(pred).data else {
                    unreachable!("LetInNode")
                };
                let mut c1 = c.clone();
                for op_def in &let_in.op_defs {
                    if self.sema.arity(*op_def) == 0 {
                        let body = self.sema.op_def(*op_def).body;
                        let rhs = LazyValue::new(&self.handle(), body, c1.clone(), true);
                        c1 = c1.cons(*op_def, Obj::Value(rhs));
                    }
                }
                self.enabled(let_in.body, acts, &c1, s0, s1)
            }
            SUBST_IN_KIND | AP_SUBST_IN_KIND => {
                let (substs, body) = match &self.sema.node(pred).data {
                    Data::SubstIn(subst) | Data::ApSubstIn(subst) => (&subst.substs, subst.body),
                    _ => unreachable!("SubstInNode"),
                };
                let mut c1 = c.clone();
                for sub in substs {
                    c1 = c1.cons(sub.op, self.get_val(sub.expr, c, false));
                }
                self.enabled(body, acts, &c1, s0, s1)
            }
            LABEL_KIND => {
                let body = self.sema.label_body(pred);
                self.enabled(body, acts, c, s0, s1)
            }
            _ => fail(format!(
                "Attempted to compute ENABLED on a non-boolean expression.\n{}",
                self.node_text(pred)
            )),
        }
    }

    /// `enabled(acts, s0, s1)`: o que falta fazer.
    pub(super) fn enabled_acts(
        &self,
        acts: &ActionItemList,
        s0: &State,
        s1: &StateFun,
    ) -> VResult<Option<StateFun>> {
        if acts.is_empty() {
            return Ok(Some(s1.clone()));
        }
        let kind = acts.car_kind();
        let pred = acts.car_pred();
        let c = acts.car_context();
        let acts1 = acts.cdr();
        if kind > item_kind::CONJUNCT || kind == item_kind::PRED {
            return self.enabled(pred, &acts1, &c, s0, s1);
        }
        if kind == item_kind::UNCHANGED {
            return self.enabled_unchanged(pred, &acts1, &c, s0, s1);
        }
        let empty = self.empty_state();
        let v1 = self.eval(pred, &c, s0, Some(&empty), eval_control::ENABLED)?;
        let s1_state = State::Fun(s1.clone());
        let v2 = self.eval(pred, &c, &s1_state, None, eval_control::PRIMED)?;
        if v1.equals(&v2)? {
            return Ok(None);
        }
        self.enabled_acts(&acts1, s0, s1)
    }

    fn enabled_appl(
        &self,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &StateFun,
    ) -> VResult<Option<StateFun>> {
        crate::callstack::guard()?;
        let _frame = crate::callstack::enter(pred);
        let result = self.enabled_appl_impl(pred, acts, c, s0, s1);
        if let Err(error) = &result {
            crate::callstack::note_error(error.class);
        }
        result
    }

    fn enabled_appl_impl(
        &self,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &StateFun,
    ) -> VResult<Option<StateFun>> {
        let appl = self.sema.op_appl(pred);
        let args = &appl.operands;
        let alen = args.len();
        let op_node = appl.operator;
        let mut opcode = self.op_code_of(op_node);
        let s1_state = State::Fun(s1.clone());
        if opcode == 0 {
            let val = self.lookup_in_state(op_node, c, s0, false);
            if let Obj::Node(node) = &val {
                if self.is_op_def(*node) {
                    opcode = self.op_code_of(*node);
                    if opcode == 0 {
                        let c1 = self.get_op_context(*node, args, c, true);
                        let body = self.op_body(*node);
                        return self.enabled(body, acts, &c1, s0, s1);
                    }
                }
                if let Some(body) = self.thm_body(*node) {
                    let c1 = self.get_thm_op_context(*node, args, c, true);
                    return self.enabled(body, acts, &c1, s0, s1);
                }
            }
            if let Obj::Value(value) = &val {
                if let Some(lazy) = LazyValue::of(value) {
                    return self.enabled(lazy.expr, acts, &lazy.con, s0, s1);
                }
            }
            let mut bval = val.clone();
            if let Obj::Value(value) = &val {
                if alen == 0 {
                    if MethodValue::of(value).is_some() {
                        bval = Obj::Value(value.apply_args_with(&[], eval_control::CLEAR)?);
                    }
                } else if value.is_op_value() {
                    bval = Obj::Value(self.apply_op_value(
                        value,
                        args,
                        c,
                        s0,
                        Some(&s1_state),
                        eval_control::ENABLED,
                    )?);
                }
            }
            if opcode == 0 {
                let flag = match &bval {
                    Obj::Value(Value::Bool(flag)) => *flag,
                    other => {
                        let shown = match other {
                            Obj::Value(value) => value.text()?,
                            Obj::Node(node) => self.node_text(*node),
                        };
                        return fail_params(
                            ec::TLC_EXPECTED_EXPRESSION_IN_COMPUTING,
                            &[
                                "ENABLED".to_string(),
                                "boolean".to_string(),
                                shown,
                                self.node_text(pred),
                            ],
                        );
                    }
                };
                if flag {
                    return self.enabled_acts(acts, s0, s1);
                }
                return Ok(None);
            }
        }
        match opcode {
            OPCODE_AA => {
                let acts1 = acts.cons(args[1], c.clone(), item_kind::CHANGED);
                self.enabled(args[0], &acts1, c, s0, s1)
            }
            OPCODE_BE => {
                let body = args[0];
                let mut contexts = self.contexts(pred, c, s0, Some(&s1_state), eval_control::ENABLED)?;
                while let Some(c1) = contexts.next_context()? {
                    if let Some(s2) = self.enabled(body, acts, &c1, s0, s1)? {
                        return Ok(Some(s2));
                    }
                }
                Ok(None)
            }
            OPCODE_BF => {
                let body = args[0];
                let mut contexts = self.contexts(pred, c, s0, Some(&s1_state), eval_control::ENABLED)?;
                let Some(c1) = contexts.next_context()? else {
                    return self.enabled_acts(acts, s0, s1);
                };
                let mut acts1 = acts.clone();
                while let Some(c2) = contexts.next_context()? {
                    acts1 = acts1.cons(body, c2, item_kind::PRED);
                }
                self.enabled(body, &acts1, &c1, s0, s1)
            }
            OPCODE_CASE => {
                let mut other: Option<Nid> = None;
                for pair_node in args {
                    let pair_args = &self.sema.op_appl(*pair_node).operands;
                    if pair_args[0].is_null() {
                        other = Some(pair_args[1]);
                    } else {
                        let bval = self.eval(pair_args[0], c, s0, Some(&s1_state), eval_control::ENABLED)?;
                        let Value::Bool(flag) = bval else {
                            return fail(format!(
                                "In computing ENABLED, a non-boolean expression({}) was used as a guard condition of a CASE.\n{}",
                                bval.kind_string(),
                                self.node_text(pair_args[1])
                            ));
                        };
                        if flag {
                            return self.enabled(pair_args[1], acts, c, s0, s1);
                        }
                    }
                }
                let Some(other) = other else {
                    return fail(format!(
                        "In computing ENABLED, TLC encountered a CASE with no conditions true.\n{}",
                        self.node_text(pred)
                    ));
                };
                self.enabled(other, acts, c, s0, s1)
            }
            OPCODE_CL | OPCODE_LAND => {
                let mut acts1 = acts.clone();
                for i in (1..alen).rev() {
                    acts1 = acts1.cons(args[i], c.clone(), i as i32);
                }
                self.enabled(args[0], &acts1, c, s0, s1)
            }
            OPCODE_DL | OPCODE_LOR => {
                for arg in args {
                    if let Some(s2) = self.enabled(*arg, acts, c, s0, s1)? {
                        return Ok(Some(s2));
                    }
                }
                Ok(None)
            }
            OPCODE_FA => {
                let mut fval = self.eval(
                    args[0],
                    c,
                    s0,
                    Some(&s1_state),
                    eval_control::set_keep_lazy(eval_control::ENABLED),
                )?;
                if let Some(fcn) = FcnLambdaValue::of(&fval) {
                    match fcn.cached_rcd() {
                        None => {
                            let c1 = self.get_fcn_context(fcn, &fval, args, c, s0, Some(&s1_state), eval_control::ENABLED)?;
                            return self.enabled(fcn.body, acts, &c1, s0, s1);
                        }
                        Some(rcd) => fval = rcd,
                    }
                }
                if fval.is_applicable() {
                    let arg_val = self.eval(args[1], c, s0, Some(&s1_state), eval_control::ENABLED)?;
                    let bval = fval.apply_with(&arg_val, eval_control::ENABLED)?;
                    let Value::Bool(flag) = bval else {
                        return fail_params(
                            ec::TLC_EXPECTED_EXPRESSION_IN_COMPUTING2,
                            &["ENABLED".to_string(), "boolean".to_string(), self.node_text(pred)],
                        );
                    };
                    if !flag {
                        return Ok(None);
                    }
                } else {
                    return fail(format!(
                        "In computing ENABLED, a non-function ({}) was applied as a function.\n{}",
                        fval.kind_string(),
                        self.node_text(pred)
                    ));
                }
                self.enabled_acts(acts, s0, s1)
            }
            OPCODE_ITE => {
                let guard = self.eval(args[0], c, s0, Some(&s1_state), eval_control::ENABLED)?;
                let Value::Bool(flag) = guard else {
                    return fail(format!(
                        "In computing ENABLED, a non-boolean expression({}) was used as the guard condition of an IF.\n{}",
                        guard.kind_string(),
                        self.node_text(pred)
                    ));
                };
                let idx = if flag { 1 } else { 2 };
                self.enabled(args[idx], acts, c, s0, s1)
            }
            OPCODE_SA => {
                if let Some(s2) = self.enabled(args[0], acts, c, s0, s1)? {
                    return Ok(Some(s2));
                }
                self.enabled_unchanged(args[1], acts, c, s0, s1)
            }
            OPCODE_TE | OPCODE_TF => fail(format!(
                "In computing ENABLED, TLC encountered temporal quantifier.\n{}",
                self.node_text(pred)
            )),
            OPCODE_UC => fail(format!(
                "In computing ENABLED, TLC encountered unbounded CHOOSE. Make sure that the expression is of form CHOOSE x \\in S: P(x).\n{}",
                self.node_text(pred)
            )),
            OPCODE_UE => fail(format!(
                "In computing ENABLED, TLC encountered unbounded quantifier. Make sure that the expression is of form \\E x \\in S: P(x).\n{}",
                self.node_text(pred)
            )),
            OPCODE_UF => fail(format!(
                "In computing ENABLED, TLC encountered unbounded quantifier. Make sure that the expression is of form \\A x \\in S: P(x).\n{}",
                self.node_text(pred)
            )),
            OPCODE_SF | OPCODE_WF | OPCODE_BOX | OPCODE_DIAMOND => {
                let what = match opcode {
                    OPCODE_SF => "SF",
                    OPCODE_WF => "WF",
                    OPCODE_BOX => "[]",
                    _ => "<>",
                };
                fail_params(ec::TLC_ENABLED_WRONG_FORMULA, &[what.to_string(), self.node_text(pred)])
            }
            OPCODE_UNCHANGED => self.enabled_unchanged(args[0], acts, c, s0, s1),
            OPCODE_EQ => {
                let var = self.get_primed_var(args[0], c, true);
                match var {
                    None => {
                        let bval = self.eval(pred, c, s0, Some(&s1_state), eval_control::ENABLED)?;
                        if !Self::bool_cast(&bval) {
                            return Ok(None);
                        }
                    }
                    Some(var) => {
                        let var_name = self.name_tok(var);
                        let lval = s1.lookup(var_name);
                        let rval = self.eval(args[1], c, s0, Some(&s1_state), eval_control::ENABLED)?;
                        match lval {
                            None => {
                                let s2 = s1.bind(var, var_name, rval);
                                return self.enabled_acts(acts, s0, &s2);
                            }
                            Some(lval) => {
                                if !lval.equals(&rval)? {
                                    return Ok(None);
                                }
                            }
                        }
                    }
                }
                self.enabled_acts(acts, s0, s1)
            }
            OPCODE_IMPLIES => {
                let bval = self.eval(args[0], c, s0, Some(&s1_state), eval_control::ENABLED)?;
                let Value::Bool(flag) = bval else {
                    return fail(format!(
                        "While computing ENABLED of an expression of the form P => Q, P was {}.\n{}",
                        bval.kind_string(),
                        self.node_text(pred)
                    ));
                };
                if flag {
                    return self.enabled(args[1], acts, c, s0, s1);
                }
                self.enabled_acts(acts, s0, s1)
            }
            OPCODE_CDOT => fail("The current version of TLC does not support action composition."),
            OPCODE_LEADTO => fail(format!(
                "In computing ENABLED, TLC encountered a temporal formula (a ~> b).\n{}",
                self.node_text(pred)
            )),
            OPCODE_ARROW => fail(format!(
                "In computing ENABLED, TLC encountered a temporal formula (a -+-> formula).\n{}",
                self.node_text(pred)
            )),
            OPCODE_IN => {
                let var = self.get_primed_var(args[0], c, true);
                match var {
                    None => {
                        let bval = self.eval(pred, c, s0, Some(&s1_state), eval_control::ENABLED)?;
                        if !Self::bool_cast(&bval) {
                            return Ok(None);
                        }
                    }
                    Some(var) => {
                        let var_name = self.name_tok(var);
                        let lval = s1.lookup(var_name);
                        let rval = self.eval(args[1], c, s0, Some(&s1_state), eval_control::ENABLED)?;
                        match lval {
                            None => {
                                if !rval.is_enumerable() {
                                    return fail(format!(
                                        "The right side of \\IN is not enumerable.\n{}",
                                        self.node_text(pred)
                                    ));
                                }
                                let mut elements = rval.elements()?.expect("enumerável");
                                while let Some(val) = elements.next_element()? {
                                    let s2 = s1.bind(var, var_name, val);
                                    if let Some(found) = self.enabled_acts(acts, s0, &s2)? {
                                        return Ok(Some(found));
                                    }
                                }
                                return Ok(None);
                            }
                            Some(lval) => {
                                if !rval.member(&lval)? {
                                    return Ok(None);
                                }
                            }
                        }
                    }
                }
                self.enabled_acts(acts, s0, s1)
            }
            OPCODE_NOP => self.enabled(args[0], acts, c, s0, s1),
            _ => {
                let bval = self.eval(pred, c, s0, Some(&s1_state), eval_control::ENABLED)?;
                let Value::Bool(flag) = bval else {
                    return fail_params(
                        ec::TLC_EXPECTED_EXPRESSION_IN_COMPUTING,
                        &[
                            "ENABLED".to_string(),
                            "boolean".to_string(),
                            bval.text()?,
                            self.node_text(pred),
                        ],
                    );
                };
                if flag {
                    return self.enabled_acts(acts, s0, s1);
                }
                Ok(None)
            }
        }
    }
}
