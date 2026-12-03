//! A avaliação dos operadores de função, registro e tupla: `EXCEPT`, `f[x]`, `[x \in S |-> e]`, `[a |-> 1]`, `r.a`, `<<a, b>>` e `DOMAIN`.
//!
//! Derivado de `tlc2/tool/impl/Tool.java (evalAppl)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use tla_msg::ec;
use tla_sema::graph::Nid;
use tla_value::error::{fail, VResult};
use tla_value::{Value, ValueExcept};

use crate::callstack::set_source;
use crate::context::Context;
use crate::obj::Obj;
use crate::opcode::*;
use crate::state::State;
use crate::tool::eval::EXCEPT_AT;
use crate::tool::ToolInner;
use crate::values::{FcnLambdaValue, FcnParams};

impl ToolInner {
    pub(super) fn eval_function_op(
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
            OPCODE_EXC => {
                let mut result = self.eval(args[0], c, s0, s1, control)?;
                for pair_node in &args[1..] {
                    let pair_args = &self.sema.op_appl(*pair_node).operands;
                    let cmpts = &self.sema.op_appl(pair_args[0]).operands;
                    let mut lhs = Vec::with_capacity(cmpts.len());
                    for cmpt in cmpts {
                        lhs.push(self.eval(*cmpt, c, s0, s1, control)?);
                    }
                    match result.select(&lhs)? {
                        None => tla_msg::sink::print_warning(
                            ec::TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD,
                            &[self.node_text(args[0])],
                        ),
                        Some(at_val) => {
                            let c1 = c.cons(EXCEPT_AT, Obj::Value(at_val));
                            let rhs = self.eval(pair_args[1], &c1, s0, s1, control)?;
                            let vex = ValueExcept::new(lhs, rhs);
                            result = result.take_except(&vex)?;
                        }
                    }
                }
                Ok(result)
            }
            OPCODE_FA => {
                let fval = self.eval(args[0], c, s0, s1, eval_control::set_keep_lazy(control))?;
                let is_fcn = matches!(fval, Value::Fcn(_)) || FcnLambdaValue::of(&fval).is_some();
                if is_fcn {
                    let arg_val = self.eval(args[1], c, s0, s1, control)?;
                    return fval.apply_with(&arg_val, control);
                }
                if matches!(fval, Value::Tuple(_) | Value::Record(_)) {
                    if args.len() != 2 {
                        return fail(format!(
                            "Attempted to evaluate an expression of form f[e1, ... , eN]\nwith f a tuple or record and N > 1.\n{}",
                            self.node_text(expr)
                        ));
                    }
                    let aval = self.eval(args[1], c, s0, s1, control)?;
                    return fval.apply_with(&aval, control);
                }
                fail(format!(
                    "A non-function ({}) was applied as a function.\n{}",
                    fval.kind_string(),
                    self.node_text(expr)
                ))
            }
            OPCODE_FC | OPCODE_NRFS | OPCODE_RFS => {
                let formals = appl.bounded_bound_symbols.clone().unwrap_or_default();
                let is_tuples = appl.tuple_ors.clone().unwrap_or_default();
                let domains = &appl.ranges;
                let mut dvals = Vec::with_capacity(domains.len());
                let mut is_fcn_rcd = true;
                for domain in domains {
                    let value = self.eval(*domain, c, s0, s1, control)?;
                    is_fcn_rcd = is_fcn_rcd && value.is_reducible();
                    dvals.push(value);
                }
                let params = FcnParams::new(formals, is_tuples, dvals);
                let fbody = args[0];
                let fval = set_source(
                    expr,
                    FcnLambdaValue::new(&self.handle(), params, fbody, c.clone(), s0, s1, control),
                );
                if opcode == OPCODE_RFS {
                    let fname = appl
                        .unbounded_bound_symbols
                        .as_ref()
                        .expect("função recursiva tem nome")[0];
                    FcnLambdaValue::of(&fval)
                        .expect("acabou de criar")
                        .make_recursive(&fval, fname);
                    is_fcn_rcd = false;
                }
                if is_fcn_rcd && !eval_control::is_keep_lazy(control) {
                    return Ok(fval
                        .to_fcn_rcd()?
                        .expect("uma função preguiçosa vira função enumerada"));
                }
                Ok(fval)
            }
            OPCODE_RC => {
                let mut names = Vec::with_capacity(args.len());
                let mut vals = Vec::with_capacity(args.len());
                for pair_node in args {
                    let pair = &self.sema.op_appl(*pair_node).operands;
                    names.push(self.field_name_of(pair[0]));
                    vals.push(self.eval(pair[1], c, s0, s1, control)?);
                }
                Ok(set_source(expr, Value::record(names, vals, false)))
            }
            OPCODE_RS => {
                let rval = self.eval(args[0], c, s0, s1, control)?;
                let sval = match self.tool_object(args[1]) {
                    Some(Obj::Value(value)) => value,
                    _ => Value::Null,
                };
                if matches!(rval, Value::Record(_)) {
                    return match rval.select_one(&sval)? {
                        Some(result) => Ok(result),
                        None => fail(format!(
                            "Attempted to select nonexistent field {} from the record\n{}\n{}",
                            sval.text()?,
                            rval.ppr()?,
                            self.node_text(expr)
                        )),
                    };
                }
                match rval.to_fcn_rcd()? {
                    Some(fcn) => fcn.apply_with(&sval, control),
                    None => fail(format!(
                        "Attempted to select field {} from a non-record value {}\n{}",
                        sval.text()?,
                        rval.ppr()?,
                        self.node_text(expr)
                    )),
                }
            }
            OPCODE_TUP => {
                let mut vals = Vec::with_capacity(args.len());
                for arg in args {
                    vals.push(self.eval(*arg, c, s0, s1, control)?);
                }
                Ok(set_source(expr, Value::tuple(vals)))
            }
            OPCODE_DOMAIN => {
                let arg = self.eval(args[0], c, s0, s1, control)?;
                if !arg.is_applicable() {
                    return fail(format!(
                        "Attempted to apply the operator DOMAIN to a non-function\n({})\n{}",
                        arg.kind_string(),
                        self.node_text(expr)
                    ));
                }
                arg.get_domain().map(|value| set_source(expr, value))
            }
            _ => unreachable!("o despachante só manda operadores de função"),
        }
    }

    /// O nome de campo que o nó de um nome guarda (a cadeia que `processConstants` pôs nele).
    pub(super) fn field_name_of(&self, name_node: Nid) -> tla_intern::Tok {
        match self.tool_object(name_node) {
            Some(Obj::Value(Value::Str(tok))) => tok,
            _ => panic!("ClassCastException: o nome de campo não é uma cadeia"),
        }
    }
}
