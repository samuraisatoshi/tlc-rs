use std::any::Any;
use std::cmp::Ordering;

use tla_msg::ec;
use tla_value::error::{fail, VResult};
use tla_value::exact_num::{active_exact_port, ExactError, ExactRatio};
use tla_value::fp64::Fp64;
use tla_value::kind;
use tla_value::perm::MVPerm;
use tla_value::{ExtKind, ExtValue, Value, ValueExcept};

use super::integers::IntSet;
use super::naturals::NatSet;
use super::support::{eval_error, ppr};
use crate::values::{UserObj, UserValue};

#[derive(Debug, Clone)]
pub struct RealValue {
    ratio: ExactRatio,
}

impl RealValue {
    pub fn of(value: &Value) -> Option<&RealValue> {
        match value {
            Value::Ext(ext) => ext.cast::<RealValue>(),
            _ => None,
        }
    }

    pub(super) fn ratio(&self) -> &ExactRatio {
        &self.ratio
    }

    pub fn is_integer(&self) -> bool {
        self.ratio.is_integer()
    }

    pub fn is_negative(&self) -> bool {
        self.ratio.is_negative()
    }

    pub fn from_ratio(ratio: ExactRatio) -> VResult<Value> {
        let norm = map_exact_err(active_exact_port().normalize(&ratio))?;
        if let Some(n) = norm.as_i32() {
            return Ok(Value::Int(n));
        }
        Ok(Value::ext(RealValue { ratio: norm }))
    }

    pub fn from_decimal_image(image: &str) -> VResult<Value> {
        let Some((int_part, frac_part)) = image.split_once('.') else {
            return fail(format!("Invalid decimal literal: {image}"));
        };
        let combined = format!("{int_part}{frac_part}");
        let trimmed = combined.trim_start_matches('0');
        let numerator = if trimmed.is_empty() { "0" } else { trimmed };
        let mut denominator = String::with_capacity(frac_part.len() + 1);
        denominator.push('1');
        for _ in 0..frac_part.len() {
            denominator.push('0');
        }
        let ratio = map_exact_err(ExactRatio::new(numerator, denominator))?;
        Self::from_ratio(ratio)
    }
}

impl ExtKind for RealValue {
    const KIND: u8 = kind::REALVALUE;
}

impl ExtValue for RealValue {
    fn kind(&self) -> u8 {
        kind::REALVALUE
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn compare_to(&self, me: &Value, other: &Value) -> VResult<i32> {
        if let Some(rhs) = RealValue::of(other) {
            return Ok(ord_to_i32(map_exact_err(
                active_exact_port().cmp_exact(&self.ratio, &rhs.ratio),
            )?));
        }
        if let Value::Int(n) = other {
            let rhs = map_exact_err(ExactRatio::from_i128(i128::from(*n), 1))?;
            return Ok(ord_to_i32(map_exact_err(
                active_exact_port().cmp_exact(&self.ratio, &rhs),
            )?));
        }
        if RealInfinity::of(other).is_some() {
            return Ok(-1);
        }
        if matches!(other, Value::Model(_)) {
            return Ok(1);
        }
        fail(format!(
            "Attempted to compare real {} with non-real:\n{}",
            me.ppr()?,
            other.ppr()?
        ))
    }

    fn equals(&self, me: &Value, other: &Value) -> VResult<bool> {
        if let Some(rhs) = RealValue::of(other) {
            let ord = map_exact_err(active_exact_port().cmp_exact(&self.ratio, &rhs.ratio))?;
            return Ok(ord == Ordering::Equal);
        }
        if let Value::Int(n) = other {
            let rhs = map_exact_err(ExactRatio::from_i128(i128::from(*n), 1))?;
            let ord = map_exact_err(active_exact_port().cmp_exact(&self.ratio, &rhs))?;
            return Ok(ord == Ordering::Equal);
        }
        if RealInfinity::of(other).is_some() {
            return Ok(false);
        }
        if let Value::Model(model) = other {
            return model.model_value_equals(me);
        }
        fail(format!(
            "Attempted to check equality of real {} with non-real:\n{}",
            me.ppr()?,
            other.ppr()?
        ))
    }

    fn member(&self, me: &Value, elem: &Value) -> VResult<bool> {
        fail(format!(
            "Attempted to check if the value:\n{}\nis an element of the real {}",
            elem.ppr()?,
            me.ppr()?
        ))
    }

    fn is_finite(&self, me: &Value) -> VResult<bool> {
        fail(format!(
            "Attempted to check if the real {} is a finite set.",
            me.ppr()?
        ))
    }

    fn size(&self, me: &Value) -> VResult<i32> {
        fail(format!(
            "Attempted to compute the number of elements in the real {}.",
            me.ppr()?
        ))
    }

    fn is_normalized(&self) -> bool {
        true
    }

    fn normalize(&self) -> VResult<()> {
        Ok(())
    }

    fn deep_normalize(&self) -> VResult<()> {
        Ok(())
    }

    fn is_defined(&self) -> bool {
        true
    }

    fn take_except(&self, me: &Value, ex: &ValueExcept) -> VResult<Value> {
        if ex.has_more() {
            return fail(format!(
                "Attempted to apply EXCEPT to the real {}.",
                me.ppr()?
            ));
        }
        Ok(ex.value.clone())
    }

    fn take_excepts(&self, me: &Value, exs: &[ValueExcept]) -> VResult<Value> {
        if !exs.is_empty() {
            return fail(format!(
                "Attempted to apply EXCEPT to the real {}.",
                me.ppr()?
            ));
        }
        Ok(me.clone())
    }

    fn print(&self, _me: &Value, out: &mut String, _offset: i32, _swallow: bool) -> VResult<()> {
        out.push_str(self.ratio.numerator());
        if !self.ratio.is_integer() {
            out.push('/');
            out.push_str(self.ratio.denominator());
        }
        Ok(())
    }

    fn fingerprint(&self, _me: &Value, fp64: &Fp64, fp: u64) -> VResult<u64> {
        let num = self.ratio.numerator().as_bytes();
        let den = self.ratio.denominator().as_bytes();
        let fp = fp64.extend_byte_int(fp, kind::REALVALUE, num.len() as i32);
        let fp = fp64.extend_bytes(fp, num);
        let fp = fp64.extend_byte(fp, b'/');
        let fp = fp64.extend_int(fp, den.len() as i32);
        Ok(fp64.extend_bytes(fp, den))
    }

    fn permute(&self, me: &Value, _perm: &MVPerm) -> VResult<Value> {
        Ok(me.clone())
    }
}

#[derive(Debug)]
pub struct RealInfinity;

impl RealInfinity {
    pub fn of(value: &Value) -> Option<&RealInfinity> {
        match value {
            Value::Ext(ext) => ext.cast::<RealInfinity>(),
            _ => None,
        }
    }
}

impl ExtKind for RealInfinity {
    const KIND: u8 = kind::REALVALUE;
}

impl ExtValue for RealInfinity {
    fn kind(&self) -> u8 {
        kind::REALVALUE
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn compare_to(&self, me: &Value, other: &Value) -> VResult<i32> {
        if RealInfinity::of(other).is_some() {
            return Ok(0);
        }
        if matches!(other, Value::Int(_) | Value::Model(_)) || RealValue::of(other).is_some() {
            return Ok(1);
        }
        fail(format!(
            "Attempted to compare {} with:\n{}",
            me.ppr()?,
            other.ppr()?
        ))
    }

    fn equals(&self, me: &Value, other: &Value) -> VResult<bool> {
        if RealInfinity::of(other).is_some() {
            return Ok(true);
        }
        if matches!(other, Value::Int(_)) || RealValue::of(other).is_some() {
            return Ok(false);
        }
        if let Value::Model(model) = other {
            return model.model_value_equals(me);
        }
        fail(format!(
            "Attempted to check equality of {} with:\n{}",
            me.ppr()?,
            other.ppr()?
        ))
    }

    fn member(&self, me: &Value, elem: &Value) -> VResult<bool> {
        fail(format!(
            "Attempted to check if {} is an element of {}.",
            elem.ppr()?,
            me.ppr()?
        ))
    }

    fn is_finite(&self, me: &Value) -> VResult<bool> {
        fail(format!(
            "Attempted to check if {} is a finite set.",
            me.ppr()?
        ))
    }

    fn size(&self, me: &Value) -> VResult<i32> {
        fail(format!(
            "Attempted to compute the number of elements in {}.",
            me.ppr()?
        ))
    }

    fn is_normalized(&self) -> bool {
        true
    }

    fn normalize(&self) -> VResult<()> {
        Ok(())
    }

    fn deep_normalize(&self) -> VResult<()> {
        Ok(())
    }

    fn is_defined(&self) -> bool {
        true
    }

    fn take_except(&self, me: &Value, ex: &ValueExcept) -> VResult<Value> {
        if ex.has_more() {
            return fail(format!("Attempted to apply EXCEPT to {}.", me.ppr()?));
        }
        Ok(ex.value.clone())
    }

    fn take_excepts(&self, me: &Value, exs: &[ValueExcept]) -> VResult<Value> {
        if !exs.is_empty() {
            return fail(format!("Attempted to apply EXCEPT to {}.", me.ppr()?));
        }
        Ok(me.clone())
    }

    fn print(&self, _me: &Value, out: &mut String, _offset: i32, _swallow: bool) -> VResult<()> {
        out.push_str("Infinity");
        Ok(())
    }

    fn fingerprint(&self, _me: &Value, fp64: &Fp64, fp: u64) -> VResult<u64> {
        let fp = fp64.extend_byte_int(fp, kind::REALVALUE, 0);
        Ok(fp64.extend_bytes(fp, b"Infinity"))
    }

    fn permute(&self, me: &Value, _perm: &MVPerm) -> VResult<Value> {
        Ok(me.clone())
    }
}

#[derive(Debug)]
pub struct RealSet;

impl UserObj for RealSet {
    fn compare_to(&self, val: &Value) -> VResult<i32> {
        if UserValue::obj_of::<RealSet>(val).is_some() {
            return Ok(0);
        }
        if UserValue::obj_of::<IntSet>(val).is_some()
            || UserValue::obj_of::<NatSet>(val).is_some()
            || matches!(val, Value::Model(_))
        {
            return Ok(1);
        }
        Err(eval_error(
            ec::TLC_MODULE_COMPARE_VALUE,
            &["Real", &ppr(val)?],
        ))
    }

    fn member(&self, val: &Value) -> VResult<bool> {
        match val {
            Value::Int(_) => Ok(true),
            Value::Model(model) => model.model_value_member_of("Real"),
            _ if RealValue::of(val).is_some() => Ok(true),
            _ if RealInfinity::of(val).is_some() => Ok(false),
            _ => Err(eval_error(
                ec::TLC_MODULE_CHECK_MEMBER_OF,
                &[&ppr(val)?, "Real"],
            )),
        }
    }

    fn is_finite(&self) -> bool {
        false
    }

    fn print(&self, out: &mut String, _offset: i32, _swallow: bool) -> VResult<()> {
        out.push_str("Real");
        Ok(())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub(crate) fn is_real_ext(val: &Value) -> bool {
    RealValue::of(val).is_some()
        || RealInfinity::of(val).is_some()
        || UserValue::obj_of::<RealSet>(val).is_some()
}

pub(super) fn map_exact_err<T>(res: Result<T, ExactError>) -> VResult<T> {
    match res {
        Ok(v) => Ok(v),
        Err(ExactError::DivisionByZero) => Err(eval_error(ec::TLC_MODULE_DIVISION_BY_ZERO, &[])),
        Err(ExactError::Overflow(msg)) => Err(eval_error(ec::TLC_MODULE_OVERFLOW, &[&msg])),
        Err(ExactError::InvalidInput(msg)) => fail(msg),
    }
}

fn ord_to_i32(ord: Ordering) -> i32 {
    match ord {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}
