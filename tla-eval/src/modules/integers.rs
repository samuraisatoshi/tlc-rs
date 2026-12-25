//! O módulo `Integers`: o que `Naturals` faz, a negação, a divisão e o módulo para operandos negativos, e o conjunto `Int`.
//!
//! Derivado de `tlc2/module/Integers.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::any::Any;

use tla_msg::ec;
use tla_value::error::VResult;
use tla_value::Value;

use super::naturals::{self, NatSet};
use super::support::{eval_error, int_arg, ppr};
use crate::values::{UserObj, UserValue};

/// `Integers` como `UserObj`: o conjunto `Int`.
#[derive(Debug)]
pub struct IntSet;

impl UserObj for IntSet {
    fn compare_to(&self, val: &Value) -> VResult<i32> {
        if UserValue::obj_of::<IntSet>(val).is_some() {
            return Ok(0);
        }
        if UserValue::obj_of::<NatSet>(val).is_some() {
            return Ok(1);
        }
        if UserValue::obj_of::<super::reals::RealSet>(val).is_some() {
            return Ok(-1);
        }
        if matches!(val, Value::Model(_)) {
            return Ok(1);
        }
        Err(eval_error(
            ec::TLC_MODULE_COMPARE_VALUE,
            &["Int", &ppr(val)?],
        ))
    }

    fn member(&self, val: &Value) -> VResult<bool> {
        if let Some(real) = super::reals::RealValue::of(val) {
            return Ok(real.is_integer());
        }
        if super::reals::RealInfinity::of(val).is_some() {
            return Ok(false);
        }
        match val {
            Value::Int(_) => Ok(true),
            Value::Model(model) => model.model_value_member_of("Int"),
            _ => Err(eval_error(
                ec::TLC_MODULE_CHECK_MEMBER_OF,
                &[&ppr(val)?, "Int"],
            )),
        }
    }

    fn is_finite(&self) -> bool {
        false
    }

    fn print(&self, out: &mut String, _offset: i32, _swallow: bool) -> VResult<()> {
        out.push_str("Int");
        Ok(())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub fn int(_args: &[Value]) -> VResult<Value> {
    Ok(super::int_value())
}

/// `Integers.Nat()` devolve o `Nat` de `Naturals`.
pub fn nat(args: &[Value]) -> VResult<Value> {
    naturals::nat(args)
}

pub fn plus(args: &[Value]) -> VResult<Value> {
    naturals::plus(args)
}

pub fn minus(args: &[Value]) -> VResult<Value> {
    naturals::minus(args)
}

pub fn times(args: &[Value]) -> VResult<Value> {
    naturals::times(args)
}

pub fn lt(args: &[Value]) -> VResult<Value> {
    naturals::compare(args, "<", |x, y| x < y)
}

pub fn le(args: &[Value]) -> VResult<Value> {
    naturals::compare(args, "<=", |x, y| x <= y)
}

pub fn gt(args: &[Value]) -> VResult<Value> {
    naturals::compare(args, ">", |x, y| x > y)
}

/// `GEQ` de `Integers` mostra `>=` nas mensagens.
pub fn geq(args: &[Value]) -> VResult<Value> {
    naturals::compare(args, ">=", |x, y| x >= y)
}

pub fn dot_dot(args: &[Value]) -> VResult<Value> {
    naturals::dot_dot(args)
}

pub fn neg(args: &[Value]) -> VResult<Value> {
    let n = int_arg(args, 0)?;
    if n == i32::MIN {
        return Err(eval_error(ec::TLC_MODULE_OVERFLOW, &["--2147483648"]));
    }
    Ok(Value::Int(0 - n))
}

pub fn divide(args: &[Value]) -> VResult<Value> {
    let (x, y) = (int_arg(args, 0)?, int_arg(args, 1)?);
    if y == 0 {
        return Err(eval_error(ec::TLC_MODULE_DIVISION_BY_ZERO, &[]));
    }
    if x == i32::MIN && y == -1 {
        return Err(eval_error(
            ec::TLC_MODULE_OVERFLOW,
            &["-2147483648 \\div -1"],
        ));
    }
    let mut q = x / y;
    if ((x < 0 && y > 0) || (x > 0 && y < 0)) && q.wrapping_mul(y) != x {
        q -= 1;
    }
    Ok(Value::Int(q))
}

pub fn modulo(args: &[Value]) -> VResult<Value> {
    naturals::modulo(args)
}

pub fn expt(args: &[Value]) -> VResult<Value> {
    naturals::power(args, "natural number")
}
