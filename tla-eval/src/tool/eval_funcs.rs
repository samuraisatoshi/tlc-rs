//! A avaliação dos operadores de função, registro e tupla: `EXCEPT`, `f[x]`, `[x \in S |-> e]`, `[a |-> 1]`, `r.a`, `<<a, b>>` e `DOMAIN`.
//!
//! Derivado de `tlc2/tool/impl/Tool.java (evalAppl)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use tla_msg::ec;
use tla_sema::ast::{OP_APPL_KIND, VARIABLE_DECL_KIND};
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
                if args.len() == 2 {
                    let pair_args = &self.sema.op_appl(args[1]).operands;
                    let cmpts = &self.sema.op_appl(pair_args[0]).operands;
                    let rhs_node = pair_args[1];
                    let has_at = self.info(rhs_node).is_none_or(|info| info.has_at);
                    if cmpts.len() == 1 {
                        if let Some(Value::Fcn(fcn)) =
                            self.eval_borrowed(args[0], c, s0, s1, control)?
                        {
                            if fcn.intv.is_none() {
                                let k = self.eval(cmpts[0], c, s0, s1, control)?;
                                match fcn.find_domain_index(&k)? {
                                    Some(i)
                                        if !fcn
                                            .with_value(i, |v| Ok(matches!(v, Value::Null)))? =>
                                    {
                                        let rhs = if has_at {
                                            let c1 = c.cons(EXCEPT_AT, Obj::Value(fcn.value_at(i)));
                                            self.eval(rhs_node, &c1, s0, s1, control)?
                                        } else {
                                            self.eval(rhs_node, c, s0, s1, control)?
                                        };
                                        return Ok(Value::Fcn(std::sync::Arc::new(
                                            tla_value::fcn_rcd::FcnRcd::with_shared_domain(
                                                fcn.domain_for_copy(),
                                                fcn.replace_value(i, rhs),
                                                fcn.is_normalized(),
                                            ),
                                        )));
                                    }
                                    _ => {
                                        tla_msg::sink::print_warning(
                                            ec::TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD,
                                            &[self.node_text(args[0])],
                                        );
                                        return Ok(Value::Fcn(std::sync::Arc::clone(fcn)));
                                    }
                                }
                            }
                        }
                    } else if cmpts.len() == 2 {
                        if let Some(Value::Fcn(fcn)) =
                            self.eval_borrowed(args[0], c, s0, s1, control)?
                        {
                            if fcn.intv.is_none() {
                                let k1 = self.eval(cmpts[0], c, s0, s1, control)?;
                                let k2 = self.eval(cmpts[1], c, s0, s1, control)?;
                                let Some(i) = fcn.find_domain_index(&k1)? else {
                                    tla_msg::sink::print_warning(
                                        ec::TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD,
                                        &[self.node_text(args[0])],
                                    );
                                    return Ok(Value::Fcn(std::sync::Arc::clone(fcn)));
                                };
                                enum Fast2 {
                                    Done(Value),
                                    UnknownField,
                                    Fallback,
                                }
                                let step = fcn.with_value(i, |inner_val| {
                                    let Value::Fcn(inner_fcn) = inner_val else {
                                        return Ok(Fast2::Fallback);
                                    };
                                    if inner_fcn.intv.is_some() {
                                        return Ok(Fast2::Fallback);
                                    }
                                    let Some(j) = inner_fcn.find_domain_index(&k2)? else {
                                        return Ok(Fast2::UnknownField);
                                    };
                                    if inner_fcn.with_value(j, |v| Ok(matches!(v, Value::Null)))? {
                                        return Ok(Fast2::UnknownField);
                                    }
                                    let rhs = if has_at {
                                        let c1 =
                                            c.cons(EXCEPT_AT, Obj::Value(inner_fcn.value_at(j)));
                                        self.eval(rhs_node, &c1, s0, s1, control)?
                                    } else {
                                        self.eval(rhs_node, c, s0, s1, control)?
                                    };
                                    let new_inner = Value::Fcn(std::sync::Arc::new(
                                        tla_value::fcn_rcd::FcnRcd::with_shared_domain(
                                            inner_fcn.domain_for_copy(),
                                            inner_fcn.replace_value(j, rhs),
                                            inner_fcn.is_normalized(),
                                        ),
                                    ));
                                    Ok(Fast2::Done(Value::Fcn(std::sync::Arc::new(
                                        tla_value::fcn_rcd::FcnRcd::with_shared_domain(
                                            fcn.domain_for_copy(),
                                            fcn.replace_value(i, new_inner),
                                            fcn.is_normalized(),
                                        ),
                                    ))))
                                })?;
                                match step {
                                    Fast2::Done(updated) => return Ok(updated),
                                    Fast2::UnknownField => {
                                        tla_msg::sink::print_warning(
                                            ec::TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD,
                                            &[self.node_text(args[0])],
                                        );
                                        return Ok(Value::Fcn(std::sync::Arc::clone(fcn)));
                                    }
                                    Fast2::Fallback => {
                                        let mut result = Value::Fcn(std::sync::Arc::clone(fcn));
                                        let lhs = vec![k1, k2];
                                        match result.select(&lhs)? {
                                            None => tla_msg::sink::print_warning(
                                                ec::TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD,
                                                &[self.node_text(args[0])],
                                            ),
                                            Some(at_val) => {
                                                let c1 = c.cons(EXCEPT_AT, Obj::Value(at_val));
                                                let rhs =
                                                    self.eval(rhs_node, &c1, s0, s1, control)?;
                                                let vex = ValueExcept::new(lhs, rhs);
                                                result = result.take_except(&vex)?;
                                            }
                                        }
                                        return Ok(result);
                                    }
                                }
                            }
                        }
                    }
                }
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
                if args.len() == 2 {
                    if let Some(borrowed) = self.eval_borrowed(
                        args[0],
                        c,
                        s0,
                        s1,
                        eval_control::set_keep_lazy(control),
                    )? {
                        match borrowed {
                            Value::Fcn(fcn) => {
                                let arg_val = self.eval(args[1], c, s0, s1, control)?;
                                if let Some(selected) = fcn.select_ref(&arg_val)? {
                                    return match selected {
                                        Some(val) if !matches!(val, Value::Null) => {
                                            Ok(val.clone())
                                        }
                                        _ => fail(format!(
                                            "Attempted to apply function:\n{}\nto argument {}, which is not in the domain of the function.",
                                            borrowed.ppr()?,
                                            arg_val.ppr()?
                                        )),
                                    };
                                }
                            }
                            Value::Tuple(_) | Value::Record(_) => {
                                let aval = self.eval(args[1], c, s0, s1, control)?;
                                return borrowed.apply_with(&aval, control);
                            }
                            _ => {}
                        }
                    }
                }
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
                let domains = &appl.ranges;
                if opcode != OPCODE_RFS
                    && !eval_control::is_keep_lazy(control)
                    && domains.len() == 1
                {
                    if let (Some(formals), Some(is_tuples)) =
                        (&appl.bounded_bound_symbols, &appl.tuple_ors)
                    {
                        if formals.len() == 1 && formals[0].len() == 1 && !is_tuples[0] {
                            let domain_val = self.eval(domains[0], c, s0, s1, control)?;
                            let var = formals[0][0];
                            let fbody = args[0];
                            match &domain_val {
                                Value::Interval(intv) => {
                                    let size = intv.size()? as usize;
                                    let mut dom = Vec::with_capacity(size);
                                    let mut vals = Vec::with_capacity(size);
                                    for v in intv.low..=intv.high {
                                        let arg = Value::Int(v);
                                        let c1 = c.cons(var, Obj::Value(arg.clone()));
                                        dom.push(arg);
                                        vals.push(self.eval(fbody, &c1, s0, s1, control)?);
                                    }
                                    return Ok(set_source(expr, Value::fcn(dom, vals, true)));
                                }
                                Value::Set(set) => {
                                    let size = set.size()?;
                                    let mut dom = Vec::with_capacity(size);
                                    let mut vals = Vec::with_capacity(size);
                                    for i in 0..set.raw_len() {
                                        let arg = set.raw_at(i);
                                        let c1 = c.cons(var, Obj::Value(arg.clone()));
                                        dom.push(arg);
                                        vals.push(self.eval(fbody, &c1, s0, s1, control)?);
                                    }
                                    return Ok(set_source(
                                        expr,
                                        Value::fcn(dom, vals, set.is_normalized()),
                                    ));
                                }
                                _ => {}
                            }
                        }
                    }
                }
                let formals = appl.bounded_bound_symbols.clone().unwrap_or_default();
                let is_tuples = appl.tuple_ors.clone().unwrap_or_default();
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
                if let Some(Value::Record(record)) =
                    self.eval_borrowed(args[0], c, s0, s1, control)?
                {
                    if let Some(Obj::Value(Value::Str(tok))) =
                        self.info(args[1]).and_then(|info| info.tail.as_ref())
                    {
                        if let Some(result) = record.select(*tok) {
                            if !matches!(result, Value::Null) {
                                return Ok(result);
                            }
                        }
                    }
                }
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
        if let Some(Obj::Value(Value::Str(tok))) =
            self.info(name_node).and_then(|info| info.tail.as_ref())
        {
            return *tok;
        }
        match self.tool_object(name_node) {
            Some(Obj::Value(Value::Str(tok))) => tok,
            _ => panic!("ClassCastException: o nome de campo não é uma cadeia"),
        }
    }

    /// Tenta obter o valor de `expr` por empréstimo direto do estado `s0`, do contexto `c` ou da
    /// tabela congelada, sem clonar funções intermediárias numa cadeia `f[p][q]`.
    pub(super) fn eval_borrowed<'a>(
        &'a self,
        expr: Nid,
        c: &'a Context,
        s0: &'a State,
        s1: Option<&'a State>,
        control: i32,
    ) -> VResult<Option<&'a Value>> {
        if crate::callstack::recording_threads()
            || crate::coverage::enabled()
            || crate::tool::ir_stats::enabled()
        {
            return Ok(None);
        }
        let Some(info) = self.info(expr) else {
            return Ok(None);
        };
        if info.kind != OP_APPL_KIND {
            return info.literal.as_ref().map_or(Ok(None), |lit| Ok(Some(lit)));
        }
        if let Some((var, slot)) = info.appl_var_slot {
            if !c.may_bind(var) {
                if let Some(Some(value)) = s0.value_ref_at(slot as usize) {
                    if !matches!(value, Value::Ext(_)) {
                        return Ok(Some(value));
                    }
                }
            }
        }
        let appl = self.sema.op_appl(expr);
        let args = &appl.operands;
        let op_node = appl.operator;
        let opcode = info.appl_opcode;
        if opcode == 0 && args.is_empty() {
            if let Some(op_info) = self.info(op_node) {
                let cutoff = eval_control::is_primed(control) && op_info.kind == VARIABLE_DECL_KIND;
                if let Some(Obj::Value(value)) = c
                    .lookup_cutoff_ref(op_node, cutoff)
                    .or(op_info.tail.as_ref())
                {
                    if !matches!(value, Value::Ext(_)) {
                        return Ok(Some(value));
                    }
                }
            }
            return Ok(None);
        }
        if opcode == OPCODE_FA && args.len() == 2 {
            if let Some(Value::Fcn(fcn)) =
                self.eval_borrowed(args[0], c, s0, s1, eval_control::set_keep_lazy(control))?
            {
                let arg_val = self.eval(args[1], c, s0, s1, control)?;
                if let Some(selected) = fcn.select_ref(&arg_val)? {
                    return match selected {
                        Some(val) if !matches!(val, Value::Null) => Ok(Some(val)),
                        _ => fail(format!(
                            "Attempted to apply function:\n{}\nto argument {}, which is not in the domain of the function.",
                            Value::Fcn(std::sync::Arc::clone(fcn)).ppr()?,
                            arg_val.ppr()?
                        )),
                    };
                }
            }
        }
        Ok(None)
    }
}
