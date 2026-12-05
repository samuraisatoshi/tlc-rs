//! A avaliação dos operadores lógicos, de igualdade e pertinência, de ação e de `ENABLED`: `IF`, `/\`, `\/`, `=>`, `<=>`, `=`, `/=`, `\in`, `\notin`, `\subseteq`, `'`, `UNCHANGED`, `<<A>>_e`, `[A]_e`, `ENABLED`, e os erros dos operadores temporais.
//!
//! Derivado de `tlc2/tool/impl/Tool.java (evalAppl)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use tla_msg::ec;
use tla_sema::graph::Nid;
use tla_value::error::{fail, fail_params, VResult};
use tla_value::Value;

use crate::action::ActionItemList;
use crate::context::Context;
use crate::opcode::*;
use crate::state::{State, StateFun};
use crate::tool::ToolInner;

impl ToolInner {
    /// O `s1` que o original usa sem testar: um estado nulo é `NullPointerException`.
    pub(super) fn require_state<'a>(&self, state: Option<&'a State>) -> &'a State {
        match state {
            Some(state) => state,
            None => panic!("NullPointerException: estado nulo"),
        }
    }

    /// Um operando booleano de `/\`, `\/` e `=>`: o erro diz qual lado (`P` ou `Q`) não era.
    fn bool_operand(&self, value: &Value, form: &str, side: &str, expr: Nid) -> VResult<bool> {
        match value {
            Value::Bool(flag) => Ok(*flag),
            _ => fail(format!(
                "Attempted to evaluate an expression of form {form} when {side} was\n{}.\n{}",
                value.kind_string(),
                self.node_text(expr)
            )),
        }
    }

    pub(super) fn eval_logic_op(
        &self,
        opcode: i32,
        expr: Nid,
        c: &Context,
        s0: &State,
        s1: Option<&State>,
        control: i32,
    ) -> VResult<Value> {
        let appl = self.sema.op_appl(expr);
        let args = &appl.operands;
        match opcode {
            OPCODE_ITE => {
                let bval = self.eval(args[0], c, s0, s1, control)?;
                let Value::Bool(flag) = bval else {
                    return fail(format!(
                        "A non-boolean expression ({}) was used as the condition of an IF.\n{}",
                        bval.kind_string(),
                        self.node_text(expr)
                    ));
                };
                if flag {
                    return self.eval(args[1], c, s0, s1, control);
                }
                self.eval(args[2], c, s0, s1, control)
            }
            OPCODE_CL => {
                for arg in args {
                    let bval = self.eval(*arg, c, s0, s1, control)?;
                    let Value::Bool(flag) = bval else {
                        return fail(format!(
                            "A non-boolean expression ({}) was used as a formula in a conjunction.\n{}",
                            bval.kind_string(),
                            self.node_text(*arg)
                        ));
                    };
                    if !flag {
                        return Ok(Value::Bool(false));
                    }
                }
                Ok(Value::Bool(true))
            }
            OPCODE_DL => {
                for arg in args {
                    let bval = self.eval(*arg, c, s0, s1, control)?;
                    let Value::Bool(flag) = bval else {
                        return fail(format!(
                            "A non-boolean expression ({}) was used as a formula in a disjunction.\n{}",
                            bval.kind_string(),
                            self.node_text(*arg)
                        ));
                    };
                    if flag {
                        return Ok(Value::Bool(true));
                    }
                }
                Ok(Value::Bool(false))
            }
            OPCODE_LNOT => {
                let arg = self.eval(args[0], c, s0, s1, control)?;
                let Value::Bool(flag) = arg else {
                    return fail(format!(
                        "Attempted to apply the operator ~ to a non-boolean\n({})\n{}",
                        arg.kind_string(),
                        self.node_text(expr)
                    ));
                };
                Ok(Value::Bool(!flag))
            }
            OPCODE_LAND => {
                let arg1 = self.eval(args[0], c, s0, s1, control)?;
                if self.bool_operand(&arg1, "P /\\ Q", "P", expr)? {
                    let arg2 = self.eval(args[1], c, s0, s1, control)?;
                    self.bool_operand(&arg2, "P /\\ Q", "Q", expr)?;
                    return Ok(arg2);
                }
                Ok(Value::Bool(false))
            }
            OPCODE_LOR => {
                let arg1 = self.eval(args[0], c, s0, s1, control)?;
                if self.bool_operand(&arg1, "P \\/ Q", "P", expr)? {
                    return Ok(Value::Bool(true));
                }
                let arg2 = self.eval(args[1], c, s0, s1, control)?;
                self.bool_operand(&arg2, "P \\/ Q", "Q", expr)?;
                Ok(arg2)
            }
            OPCODE_IMPLIES => {
                let arg1 = self.eval(args[0], c, s0, s1, control)?;
                if self.bool_operand(&arg1, "P => Q", "P", expr)? {
                    let arg2 = self.eval(args[1], c, s0, s1, control)?;
                    self.bool_operand(&arg2, "P => Q", "Q", expr)?;
                    return Ok(arg2);
                }
                Ok(Value::Bool(true))
            }
            OPCODE_EQUIV => {
                let arg1 = self.eval(args[0], c, s0, s1, control)?;
                let arg2 = self.eval(args[1], c, s0, s1, control)?;
                match (&arg1, &arg2) {
                    (Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(a == b)),
                    _ => fail(format!(
                        "Attempted to evaluate an expression of form P <=> Q when P or Q was not a boolean.\n{}",
                        self.node_text(expr)
                    )),
                }
            }
            OPCODE_EQ => {
                if let Some(arg1) = self.eval_borrowed(args[0], c, s0, s1, control)? {
                    if let Some(arg2) = self.eval_borrowed(args[1], c, s0, s1, control)? {
                        return Ok(Value::Bool(arg1.equals(arg2)?));
                    }
                    let arg2 = self.eval(args[1], c, s0, s1, control)?;
                    return Ok(Value::Bool(arg1.equals(&arg2)?));
                }
                let arg1 = self.eval(args[0], c, s0, s1, control)?;
                if let Some(arg2) = self.eval_borrowed(args[1], c, s0, s1, control)? {
                    return Ok(Value::Bool(arg1.equals(arg2)?));
                }
                let arg2 = self.eval(args[1], c, s0, s1, control)?;
                Ok(Value::Bool(arg1.equals(&arg2)?))
            }
            OPCODE_NOTEQ => {
                if let Some(arg1) = self.eval_borrowed(args[0], c, s0, s1, control)? {
                    if let Some(arg2) = self.eval_borrowed(args[1], c, s0, s1, control)? {
                        return Ok(Value::Bool(!arg1.equals(arg2)?));
                    }
                    let arg2 = self.eval(args[1], c, s0, s1, control)?;
                    return Ok(Value::Bool(!arg1.equals(&arg2)?));
                }
                let arg1 = self.eval(args[0], c, s0, s1, control)?;
                if let Some(arg2) = self.eval_borrowed(args[1], c, s0, s1, control)? {
                    return Ok(Value::Bool(!arg1.equals(arg2)?));
                }
                let arg2 = self.eval(args[1], c, s0, s1, control)?;
                Ok(Value::Bool(!arg1.equals(&arg2)?))
            }
            OPCODE_SUBSETEQ => {
                let arg1 = self.eval(args[0], c, s0, s1, control)?;
                let arg2 = self.eval(args[1], c, s0, s1, control)?;
                if !arg1.is_enumerable() {
                    return fail(format!(
                        "Attempted to evaluate an expression of form S \\subseteq T, but S was not enumerable.\n{}",
                        self.node_text(expr)
                    ));
                }
                match arg1.is_subset_eq(&arg2)? {
                    Some(flag) => Ok(Value::Bool(flag)),
                    None => panic!("ClassCastException: o valor não é enumerável"),
                }
            }
            OPCODE_IN => {
                if let Some(arg1) = self.eval_borrowed(args[0], c, s0, s1, control)? {
                    if let Some(arg2) = self.eval_borrowed(args[1], c, s0, s1, control)? {
                        return Ok(Value::Bool(arg2.member(arg1)?));
                    }
                    let arg2 = self.eval(args[1], c, s0, s1, control)?;
                    return Ok(Value::Bool(arg2.member(arg1)?));
                }
                let arg1 = self.eval(args[0], c, s0, s1, control)?;
                if let Some(arg2) = self.eval_borrowed(args[1], c, s0, s1, control)? {
                    return Ok(Value::Bool(arg2.member(&arg1)?));
                }
                let arg2 = self.eval(args[1], c, s0, s1, control)?;
                Ok(Value::Bool(arg2.member(&arg1)?))
            }
            OPCODE_NOTIN => {
                if let Some(arg1) = self.eval_borrowed(args[0], c, s0, s1, control)? {
                    if let Some(arg2) = self.eval_borrowed(args[1], c, s0, s1, control)? {
                        return Ok(Value::Bool(!arg2.member(arg1)?));
                    }
                    let arg2 = self.eval(args[1], c, s0, s1, control)?;
                    return Ok(Value::Bool(!arg2.member(arg1)?));
                }
                let arg1 = self.eval(args[0], c, s0, s1, control)?;
                if let Some(arg2) = self.eval_borrowed(args[1], c, s0, s1, control)? {
                    return Ok(Value::Bool(!arg2.member(&arg1)?));
                }
                let arg2 = self.eval(args[1], c, s0, s1, control)?;
                Ok(Value::Bool(!arg2.member(&arg1)?))
            }
            OPCODE_NOP => self.eval(args[0], c, s0, s1, control),
            OPCODE_PRIME => {
                let next = self.require_state(s1);
                self.eval(args[0], c, next, None, eval_control::set_primed_if_enabled(control))
            }
            OPCODE_UNCHANGED => {
                let empty = self.empty_state();
                let v0 = self.eval(args[0], c, s0, Some(&empty), control)?;
                let next = self.require_state(s1);
                let v1 = self.eval(args[0], c, next, None, eval_control::set_primed_if_enabled(control))?;
                Ok(Value::Bool(v0.equals(&v1)?))
            }
            OPCODE_AA => {
                let res = self.eval(args[0], c, s0, s1, control)?;
                let Value::Bool(flag) = res else {
                    return fail(format!(
                        "Attempted to evaluate an expression of form <A>_e, but A was not a boolean.\n{}",
                        self.node_text(expr)
                    ));
                };
                if !flag {
                    return Ok(Value::Bool(false));
                }
                let empty = self.empty_state();
                let v0 = self.eval(args[1], c, s0, Some(&empty), control)?;
                let next = self.require_state(s1);
                let v1 = self.eval(args[1], c, next, None, eval_control::set_primed_if_enabled(control))?;
                Ok(Value::Bool(!v0.equals(&v1)?))
            }
            OPCODE_SA => {
                let res = self.eval(args[0], c, s0, s1, control)?;
                let Value::Bool(flag) = res else {
                    return fail(format!(
                        "Attempted to evaluate an expression of form [A]_e, but A was not a boolean.\n{}",
                        self.node_text(expr)
                    ));
                };
                if flag {
                    return Ok(Value::Bool(true));
                }
                let empty = self.empty_state();
                let v0 = self.eval(args[1], c, s0, Some(&empty), control)?;
                let next = self.require_state(s1);
                let v1 = self.eval(args[1], c, next, None, eval_control::set_primed_if_enabled(control))?;
                Ok(Value::Bool(v0.equals(&v1)?))
            }
            OPCODE_ENABLED => {
                let c1 = Context::branch(c);
                let sfun = self.enabled(args[0], &ActionItemList::empty(), &c1, s0, &StateFun::empty())?;
                Ok(Value::Bool(sfun.is_some()))
            }
            OPCODE_CDOT => fail("The current version of TLC does not support action composition."),
            OPCODE_SF | OPCODE_WF | OPCODE_TE | OPCODE_TF | OPCODE_LEADTO | OPCODE_ARROW | OPCODE_BOX
            | OPCODE_DIAMOND => {
                let what = match opcode {
                    OPCODE_SF => "SF",
                    OPCODE_WF => "WF",
                    OPCODE_TE => "\\EE",
                    OPCODE_TF => "\\AA",
                    OPCODE_LEADTO => "a ~> b",
                    OPCODE_ARROW => "a -+-> formula",
                    OPCODE_BOX => "[]A",
                    _ => "<>A",
                };
                fail_params(
                    ec::TLC_ENCOUNTERED_FORMULA_IN_PREDICATE,
                    &[what.to_string(), self.node_text(expr)],
                )
            }
            OPCODE_UC => fail(format!(
                "TLC attempted to evaluate an unbounded CHOOSE.\nMake sure that the expression is of form CHOOSE x \\in S: P(x).\n{}",
                self.node_text(expr)
            )),
            OPCODE_UE => fail(format!(
                "TLC attempted to evaluate an unbounded \\E.\nMake sure that the expression is of form \\E x \\in S: P(x).\n{}",
                self.node_text(expr)
            )),
            OPCODE_UF => fail(format!(
                "TLC attempted to evaluate an unbounded \\A.\nMake sure that the expression is of form \\A x \\in S: P(x).\n{}",
                self.node_text(expr)
            )),
            _ => fail(format!("TLC BUG: could not evaluate this expression.\n{}", self.node_text(expr))),
        }
    }
}
