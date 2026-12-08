use std::sync::Arc;

use tla_msg::ec;
use tla_sema::graph::Nid;
use tla_value::error::VResult;
use tla_value::fcn_rcd::FcnRcd;
use tla_value::record::Record;
use tla_value::{Value, ValueExcept};

use crate::context::Context;
use crate::obj::Obj;
use crate::state::State;
use crate::tool::eval::EXCEPT_AT;
use crate::tool::ToolInner;

enum Step2 {
    Done(Value),
    UnknownField,
    Fallback,
}

#[inline]
fn fcn_find_index(fcn: &FcnRcd, key: &Value) -> VResult<Option<usize>> {
    if fcn.intv.is_some() {
        if matches!(key, Value::Int(_)) {
            Ok(fcn.find_interval_index(key))
        } else {
            Ok(None)
        }
    } else {
        fcn.find_domain_index(key)
    }
}

#[inline]
fn fcn_copy_with(fcn: &FcnRcd, index: usize, rhs: Value) -> Value {
    if let Some(intv) = fcn.intv {
        Value::Fcn(Arc::new(FcnRcd::from_interval(
            intv,
            fcn.replace_value(index, rhs),
        )))
    } else {
        Value::Fcn(Arc::new(FcnRcd::with_shared_domain(
            fcn.domain_for_copy(),
            fcn.replace_value(index, rhs),
            fcn.is_normalized(),
        )))
    }
}

#[inline]
fn rcd_copy_with(rcd: &Record, index: usize, rhs: Value) -> Value {
    Value::Record(Arc::new(Record::with_shared_names(
        rcd.names_for_copy(),
        rcd.replace_value(index, rhs),
        rcd.is_normalized(),
    )))
}

impl ToolInner {
    fn eval_except_key(
        &self,
        cmpt: Nid,
        c: &Context,
        s0: &State,
        s1: Option<&State>,
        control: i32,
    ) -> VResult<Value> {
        if let Some(Obj::Value(val @ Value::Str(_))) =
            self.info(cmpt).and_then(|info| info.tail.as_ref())
        {
            return Ok(val.clone());
        }
        self.eval(cmpt, c, s0, s1, control)
    }

    fn eval_rhs_with_at(
        &self,
        rhs_node: Nid,
        has_at: bool,
        at_val: Option<Value>,
        c: &Context,
        s0: &State,
        s1: Option<&State>,
        control: i32,
    ) -> VResult<Value> {
        if has_at {
            let c1 = c.cons(EXCEPT_AT, Obj::Value(at_val.unwrap_or(Value::Null)));
            self.eval(rhs_node, &c1, s0, s1, control)
        } else {
            self.eval(rhs_node, c, s0, s1, control)
        }
    }

    pub(super) fn eval_except_op(
        &self,
        args: &[Nid],
        c: &Context,
        s0: &State,
        s1: Option<&State>,
        control: i32,
    ) -> VResult<Value> {
        if args.len() == 2 {
            let pair_args = &self.sema.op_appl(args[1]).operands;
            let cmpts = &self.sema.op_appl(pair_args[0]).operands;
            let rhs_node = pair_args[1];
            let has_at = self
                .info(rhs_node)
                .is_none_or(super::resolved::NodeInfo::has_at);
            if cmpts.len() == 1 {
                if let Some(borrowed) = self.eval_borrowed(args[0], c, s0, s1, control)? {
                    match borrowed {
                        Value::Fcn(fcn) => {
                            let k = self.eval_except_key(cmpts[0], c, s0, s1, control)?;
                            if fcn.intv.is_none() || matches!(k, Value::Int(_)) {
                                match fcn_find_index(fcn, &k)? {
                                    Some(i)
                                        if !fcn
                                            .with_value(i, |v| Ok(matches!(v, Value::Null)))? =>
                                    {
                                        let at = has_at.then(|| fcn.value_at(i));
                                        let rhs = self.eval_rhs_with_at(
                                            rhs_node, has_at, at, c, s0, s1, control,
                                        )?;
                                        return Ok(fcn_copy_with(fcn, i, rhs));
                                    }
                                    _ => {
                                        tla_msg::sink::print_warning(
                                            ec::TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD,
                                            &[self.node_text(args[0])],
                                        );
                                        return Ok(Value::Fcn(Arc::clone(fcn)));
                                    }
                                }
                            }
                        }
                        Value::Record(rcd) => {
                            let k = self.eval_except_key(cmpts[0], c, s0, s1, control)?;
                            if let Value::Str(tok) = k {
                                match rcd.find_field_index(tok) {
                                    Some(i)
                                        if !rcd
                                            .with_value(i, |v| Ok(matches!(v, Value::Null)))? =>
                                    {
                                        let at = has_at.then(|| rcd.value_at(i));
                                        let rhs = self.eval_rhs_with_at(
                                            rhs_node, has_at, at, c, s0, s1, control,
                                        )?;
                                        return Ok(rcd_copy_with(rcd, i, rhs));
                                    }
                                    _ => {
                                        tla_msg::sink::print_warning(
                                            ec::TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD,
                                            &[self.node_text(args[0])],
                                        );
                                        return Ok(Value::Record(Arc::clone(rcd)));
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            } else if cmpts.len() == 2 {
                if let Some(Value::Fcn(fcn)) = self.eval_borrowed(args[0], c, s0, s1, control)? {
                    let k1 = self.eval_except_key(cmpts[0], c, s0, s1, control)?;
                    if fcn.intv.is_none() || matches!(k1, Value::Int(_)) {
                        let k2 = self.eval_except_key(cmpts[1], c, s0, s1, control)?;
                        let Some(i) = fcn_find_index(fcn, &k1)? else {
                            tla_msg::sink::print_warning(
                                ec::TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD,
                                &[self.node_text(args[0])],
                            );
                            return Ok(Value::Fcn(Arc::clone(fcn)));
                        };
                        let step = fcn.with_value(i, |inner_val| match inner_val {
                            Value::Fcn(inner_fcn)
                                if inner_fcn.intv.is_none() || matches!(k2, Value::Int(_)) =>
                            {
                                let Some(j) = fcn_find_index(inner_fcn, &k2)? else {
                                    return Ok(Step2::UnknownField);
                                };
                                if inner_fcn.with_value(j, |v| Ok(matches!(v, Value::Null)))? {
                                    return Ok(Step2::UnknownField);
                                }
                                let at = has_at.then(|| inner_fcn.value_at(j));
                                let rhs = self
                                    .eval_rhs_with_at(rhs_node, has_at, at, c, s0, s1, control)?;
                                let new_inner = fcn_copy_with(inner_fcn, j, rhs);
                                Ok(Step2::Done(fcn_copy_with(fcn, i, new_inner)))
                            }
                            Value::Record(inner_rcd) => {
                                let Value::Str(tok) = k2 else {
                                    return Ok(Step2::Fallback);
                                };
                                let Some(j) = inner_rcd.find_field_index(tok) else {
                                    return Ok(Step2::UnknownField);
                                };
                                if inner_rcd.with_value(j, |v| Ok(matches!(v, Value::Null)))? {
                                    return Ok(Step2::UnknownField);
                                }
                                let at = has_at.then(|| inner_rcd.value_at(j));
                                let rhs = self
                                    .eval_rhs_with_at(rhs_node, has_at, at, c, s0, s1, control)?;
                                let new_inner = rcd_copy_with(inner_rcd, j, rhs);
                                Ok(Step2::Done(fcn_copy_with(fcn, i, new_inner)))
                            }
                            _ => Ok(Step2::Fallback),
                        })?;
                        match step {
                            Step2::Done(updated) => return Ok(updated),
                            Step2::UnknownField => {
                                tla_msg::sink::print_warning(
                                    ec::TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD,
                                    &[self.node_text(args[0])],
                                );
                                return Ok(Value::Fcn(Arc::clone(fcn)));
                            }
                            Step2::Fallback => {
                                let mut result = Value::Fcn(Arc::clone(fcn));
                                let lhs = vec![k1, k2];
                                match result.select(&lhs)? {
                                    None => tla_msg::sink::print_warning(
                                        ec::TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD,
                                        &[self.node_text(args[0])],
                                    ),
                                    Some(at_val) => {
                                        let rhs = self.eval_rhs_with_at(
                                            rhs_node,
                                            has_at,
                                            Some(at_val),
                                            c,
                                            s0,
                                            s1,
                                            control,
                                        )?;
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
        let mut at_ctx = Context::empty();
        for pair_node in &args[1..] {
            let pair_args = &self.sema.op_appl(*pair_node).operands;
            let cmpts = &self.sema.op_appl(pair_args[0]).operands;
            let rhs_node = pair_args[1];
            let has_at = self
                .info(rhs_node)
                .is_none_or(super::resolved::NodeInfo::has_at);
            if cmpts.len() == 1 {
                let k = self.eval_except_key(cmpts[0], c, s0, s1, control)?;
                match &result {
                    Value::Record(rcd) => {
                        if let Value::Str(tok) = k {
                            match rcd.find_field_index(tok) {
                                Some(i)
                                    if !rcd.with_value(i, |v| Ok(matches!(v, Value::Null)))? =>
                                {
                                    let rhs = if has_at {
                                        at_ctx.rebind_top(
                                            EXCEPT_AT,
                                            Obj::Value(rcd.value_at(i)),
                                            c,
                                        );
                                        self.eval(rhs_node, &at_ctx, s0, s1, control)?
                                    } else {
                                        self.eval(rhs_node, c, s0, s1, control)?
                                    };
                                    result = rcd_copy_with(rcd, i, rhs);
                                    continue;
                                }
                                _ => {
                                    tla_msg::sink::print_warning(
                                        ec::TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD,
                                        &[self.node_text(args[0])],
                                    );
                                    continue;
                                }
                            }
                        }
                    }
                    Value::Fcn(fcn) if fcn.intv.is_none() || matches!(k, Value::Int(_)) => {
                        match fcn_find_index(fcn, &k)? {
                            Some(i) if !fcn.with_value(i, |v| Ok(matches!(v, Value::Null)))? => {
                                let rhs = if has_at {
                                    at_ctx.rebind_top(EXCEPT_AT, Obj::Value(fcn.value_at(i)), c);
                                    self.eval(rhs_node, &at_ctx, s0, s1, control)?
                                } else {
                                    self.eval(rhs_node, c, s0, s1, control)?
                                };
                                result = fcn_copy_with(fcn, i, rhs);
                                continue;
                            }
                            _ => {
                                tla_msg::sink::print_warning(
                                    ec::TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD,
                                    &[self.node_text(args[0])],
                                );
                                continue;
                            }
                        }
                    }
                    _ => {}
                }
                let lhs = vec![k];
                match result.select(&lhs)? {
                    None => tla_msg::sink::print_warning(
                        ec::TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD,
                        &[self.node_text(args[0])],
                    ),
                    Some(at_val) => {
                        let rhs = if has_at {
                            at_ctx.rebind_top(EXCEPT_AT, Obj::Value(at_val), c);
                            self.eval(rhs_node, &at_ctx, s0, s1, control)?
                        } else {
                            self.eval(rhs_node, c, s0, s1, control)?
                        };
                        let vex = ValueExcept::new(lhs, rhs);
                        result = result.take_except(&vex)?;
                    }
                }
                continue;
            }
            let mut lhs = Vec::with_capacity(cmpts.len());
            for cmpt in cmpts {
                lhs.push(self.eval_except_key(*cmpt, c, s0, s1, control)?);
            }
            match result.select(&lhs)? {
                None => tla_msg::sink::print_warning(
                    ec::TLC_EXCEPT_APPLIED_TO_UNKNOWN_FIELD,
                    &[self.node_text(args[0])],
                ),
                Some(at_val) => {
                    let rhs = if has_at {
                        at_ctx.rebind_top(EXCEPT_AT, Obj::Value(at_val), c);
                        self.eval(rhs_node, &at_ctx, s0, s1, control)?
                    } else {
                        self.eval(rhs_node, c, s0, s1, control)?
                    };
                    let vex = ValueExcept::new(lhs, rhs);
                    result = result.take_except(&vex)?;
                }
            }
        }
        Ok(result)
    }
}
