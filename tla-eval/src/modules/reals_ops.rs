use std::cmp::Ordering;

use tla_msg::ec;
use tla_value::error::VResult;
use tla_value::exact_num::{active_exact_port, ExactRatio};
use tla_value::Value;

use super::reals::{map_exact_err, RealInfinity, RealSet, RealValue};
use super::support::{eval_error, ppr};
use super::{init, method, naturals, registry_put, JavaModule, ModuleMethod};
use crate::values::UserValue;

const MAX_EXPONENT: u32 = 4096;

thread_local! {
    static REAL_SET: Value = UserValue::new(Box::new(RealSet));
    static INFINITY: Value = Value::ext(RealInfinity);
}

pub fn real_set(_args: &[Value]) -> VResult<Value> {
    Ok(REAL_SET.with(Value::clone))
}

pub fn infinity(_args: &[Value]) -> VResult<Value> {
    Ok(INFINITY.with(Value::clone))
}

pub fn ext_plus(args: &[Value]) -> VResult<Value> {
    let a = to_ratio(&args[0], "first", "+")?;
    let b = to_ratio(&args[1], "second", "+")?;
    RealValue::from_ratio(map_exact_err(active_exact_port().add(&a, &b))?)
}

pub fn ext_minus(args: &[Value]) -> VResult<Value> {
    let a = to_ratio(&args[0], "first", "-")?;
    let b = to_ratio(&args[1], "second", "-")?;
    RealValue::from_ratio(map_exact_err(active_exact_port().sub(&a, &b))?)
}

pub fn ext_times(args: &[Value]) -> VResult<Value> {
    let a = to_ratio(&args[0], "first", "*")?;
    let b = to_ratio(&args[1], "second", "*")?;
    RealValue::from_ratio(map_exact_err(active_exact_port().mul(&a, &b))?)
}

pub fn ext_neg(args: &[Value]) -> VResult<Value> {
    let a = to_ratio(&args[0], "first", "-.")?;
    let zero = map_exact_err(ExactRatio::from_i128(0, 1))?;
    RealValue::from_ratio(map_exact_err(active_exact_port().sub(&zero, &a))?)
}

pub fn ext_real_div(args: &[Value]) -> VResult<Value> {
    let a = to_ratio(&args[0], "first", "/")?;
    let b = to_ratio(&args[1], "second", "/")?;
    RealValue::from_ratio(map_exact_err(active_exact_port().div(&a, &b))?)
}

pub fn ext_int_div(args: &[Value]) -> VResult<Value> {
    let a = to_int_ratio(&args[0], "first", "\\div")?;
    let b = to_int_ratio(&args[1], "second", "\\div")?;
    let (q, _) = map_exact_err(active_exact_port().floor_div_mod(&a, &b))?;
    RealValue::from_ratio(q)
}

pub fn ext_mod(args: &[Value]) -> VResult<Value> {
    let a = to_int_ratio(&args[0], "first", "%")?;
    let b = to_int_ratio(&args[1], "second", "%")?;
    let norm_b = map_exact_err(active_exact_port().normalize(&b))?;
    if norm_b.is_negative() || norm_b.numerator() == "0" {
        return Err(eval_error(
            ec::TLC_MODULE_ARGUMENT_ERROR,
            &["second", "%", "positive number", norm_b.numerator()],
        ));
    }
    let (_, r) = map_exact_err(active_exact_port().floor_div_mod(&a, &norm_b))?;
    RealValue::from_ratio(r)
}

pub fn ext_expt(args: &[Value]) -> VResult<Value> {
    let base = to_ratio(&args[0], "first", "^")?;
    let exp = to_int_ratio(&args[1], "second", "^")?;
    let norm_exp = map_exact_err(active_exact_port().normalize(&exp))?;
    if norm_exp.is_negative() {
        return Err(eval_error(
            ec::TLC_MODULE_ARGUMENT_ERROR,
            &["second", "^", "natural number", norm_exp.numerator()],
        ));
    }
    let norm_base = map_exact_err(active_exact_port().normalize(&base))?;
    let is_zero_exp = norm_exp.numerator() == "0";
    if is_zero_exp {
        if norm_base.numerator() == "0" {
            return Err(eval_error(ec::TLC_MODULE_NULL_POWER_NULL, &[]));
        }
        return Ok(Value::Int(1));
    }
    if norm_base.is_integer() {
        match norm_base.numerator() {
            "0" => return Ok(Value::Int(0)),
            "1" => return Ok(Value::Int(1)),
            "-1" => {
                let even = norm_exp
                    .numerator()
                    .as_bytes()
                    .last()
                    .is_some_and(|b| (b - b'0').is_multiple_of(2));
                return Ok(Value::Int(if even { 1 } else { -1 }));
            }
            _ => {}
        }
    }
    let n = norm_exp
        .numerator()
        .parse::<u32>()
        .ok()
        .filter(|&v| v <= MAX_EXPONENT)
        .ok_or_else(|| {
            eval_error(
                ec::TLC_MODULE_OVERFLOW,
                &[&format!("exponent {}", norm_exp.numerator())],
            )
        })?;
    let port = active_exact_port();
    let mut acc = map_exact_err(ExactRatio::from_i128(1, 1))?;
    let mut sq = norm_base;
    let mut k = n;
    while k > 0 {
        if (k & 1) == 1 {
            acc = map_exact_err(port.mul(&acc, &sq))?;
        }
        k >>= 1;
        if k > 0 {
            sq = map_exact_err(port.mul(&sq, &sq))?;
        }
    }
    RealValue::from_ratio(acc)
}

fn compare_ext(args: &[Value], symbol: &str, test: fn(Ordering) -> bool) -> VResult<Value> {
    let ord = match (RealInfinity::of(&args[0]), RealInfinity::of(&args[1])) {
        (Some(_), Some(_)) => Ordering::Equal,
        (Some(_), None) => {
            let _ = to_ratio(&args[1], "second", symbol)?;
            Ordering::Greater
        }
        (None, Some(_)) => {
            let _ = to_ratio(&args[0], "first", symbol)?;
            Ordering::Less
        }
        (None, None) => {
            let a = to_ratio(&args[0], "first", symbol)?;
            let b = to_ratio(&args[1], "second", symbol)?;
            map_exact_err(active_exact_port().cmp_exact(&a, &b))?
        }
    };
    Ok(Value::Bool(test(ord)))
}

pub fn ext_lt(args: &[Value]) -> VResult<Value> {
    compare_ext(args, "<", |o| o == Ordering::Less)
}

pub fn ext_le(args: &[Value]) -> VResult<Value> {
    compare_ext(args, "<=", |o| o != Ordering::Greater)
}

pub fn ext_gt(args: &[Value]) -> VResult<Value> {
    compare_ext(args, ">", |o| o == Ordering::Greater)
}

pub fn ext_geq(args: &[Value]) -> VResult<Value> {
    compare_ext(args, ">=", |o| o != Ordering::Less)
}

fn to_ratio(value: &Value, position: &str, symbol: &str) -> VResult<ExactRatio> {
    match value {
        Value::Int(n) => map_exact_err(ExactRatio::from_i128(i128::from(*n), 1)),
        _ => match RealValue::of(value) {
            Some(real) => Ok(real.ratio().clone()),
            None => Err(eval_error(
                ec::TLC_MODULE_ARGUMENT_ERROR_AN,
                &[position, symbol, "real", &ppr(value)?],
            )),
        },
    }
}

fn to_int_ratio(value: &Value, position: &str, symbol: &str) -> VResult<ExactRatio> {
    match value {
        Value::Int(n) => map_exact_err(ExactRatio::from_i128(i128::from(*n), 1)),
        _ => match RealValue::of(value) {
            Some(real) if real.is_integer() => Ok(real.ratio().clone()),
            _ => Err(eval_error(
                ec::TLC_MODULE_ARGUMENT_ERROR_AN,
                &[position, symbol, "integer", &ppr(value)?],
            )),
        },
    }
}

fn init_reals() {
    registry_put("RealDiv", "/");
}

static EXT_REALS_METHODS: &[ModuleMethod] = &[
    method("Real", 0, true, real_set, "tlcrs.ext.Reals.Real()"),
    method(
        "RealDiv",
        2,
        false,
        ext_real_div,
        "tlcrs.ext.Reals.RealDiv(Value,Value)",
    ),
    method("Infinity", 0, true, infinity, "tlcrs.ext.Reals.Infinity()"),
];

static EXT_INTEGERS_METHODS: &[ModuleMethod] = &[
    method("LE", 2, false, ext_le, "tlcrs.ext.Integers.LE(Value,Value)"),
    method("Nat", 0, false, naturals::nat, "tlcrs.ext.Integers.Nat()"),
    method(
        "Plus",
        2,
        false,
        ext_plus,
        "tlcrs.ext.Integers.Plus(Value,Value)",
    ),
    method(
        "Minus",
        2,
        false,
        ext_minus,
        "tlcrs.ext.Integers.Minus(Value,Value)",
    ),
    method(
        "Times",
        2,
        false,
        ext_times,
        "tlcrs.ext.Integers.Times(Value,Value)",
    ),
    method(
        "GEQ",
        2,
        false,
        ext_geq,
        "tlcrs.ext.Integers.GEQ(Value,Value)",
    ),
    method(
        "DotDot",
        2,
        false,
        naturals::dot_dot,
        "tlcrs.ext.Integers.DotDot(IntValue,IntValue)",
    ),
    method(
        "Divide",
        2,
        false,
        ext_int_div,
        "tlcrs.ext.Integers.Divide(Value,Value)",
    ),
    method(
        "Mod",
        2,
        false,
        ext_mod,
        "tlcrs.ext.Integers.Mod(Value,Value)",
    ),
    method(
        "Expt",
        2,
        false,
        ext_expt,
        "tlcrs.ext.Integers.Expt(Value,Value)",
    ),
    method(
        "Int",
        0,
        false,
        super::integers::int,
        "tlcrs.ext.Integers.Int()",
    ),
    method("LT", 2, false, ext_lt, "tlcrs.ext.Integers.LT(Value,Value)"),
    method("GT", 2, false, ext_gt, "tlcrs.ext.Integers.GT(Value,Value)"),
    method("Neg", 1, false, ext_neg, "tlcrs.ext.Integers.Neg(Value)"),
];

static EXT_NATURALS_METHODS: &[ModuleMethod] = &[
    method("LE", 2, false, ext_le, "tlcrs.ext.Naturals.LE(Value,Value)"),
    method("Nat", 0, false, naturals::nat, "tlcrs.ext.Naturals.Nat()"),
    method(
        "Plus",
        2,
        false,
        ext_plus,
        "tlcrs.ext.Naturals.Plus(Value,Value)",
    ),
    method(
        "Minus",
        2,
        false,
        ext_minus,
        "tlcrs.ext.Naturals.Minus(Value,Value)",
    ),
    method(
        "Times",
        2,
        false,
        ext_times,
        "tlcrs.ext.Naturals.Times(Value,Value)",
    ),
    method(
        "GEQ",
        2,
        false,
        ext_geq,
        "tlcrs.ext.Naturals.GEQ(Value,Value)",
    ),
    method(
        "DotDot",
        2,
        false,
        naturals::dot_dot,
        "tlcrs.ext.Naturals.DotDot(IntValue,IntValue)",
    ),
    method(
        "Divide",
        2,
        false,
        ext_int_div,
        "tlcrs.ext.Naturals.Divide(Value,Value)",
    ),
    method(
        "Mod",
        2,
        false,
        ext_mod,
        "tlcrs.ext.Naturals.Mod(Value,Value)",
    ),
    method(
        "Expt",
        2,
        false,
        ext_expt,
        "tlcrs.ext.Naturals.Expt(Value,Value)",
    ),
    method("LT", 2, false, ext_lt, "tlcrs.ext.Naturals.LT(Value,Value)"),
    method("GT", 2, false, ext_gt, "tlcrs.ext.Naturals.GT(Value,Value)"),
];

pub static EXT_REALS: JavaModule = JavaModule {
    name: "RealsExt",
    init: init_reals,
    methods: EXT_REALS_METHODS,
};

pub static EXT_INTEGERS: JavaModule = JavaModule {
    name: "Integers",
    init: init::integers,
    methods: EXT_INTEGERS_METHODS,
};

pub static EXT_NATURALS: JavaModule = JavaModule {
    name: "Naturals",
    init: init::naturals,
    methods: EXT_NATURALS_METHODS,
};
