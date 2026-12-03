//! O módulo `Bags`: multiconjuntos como funções de elementos para contagens positivas.
//!
//! Derivado de `tlc2/module/Bags.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use tla_msg::ec;
use tla_value::error::VResult;
use tla_value::Value;

use super::support::{cast_int, eval_error, fcn_parts, npe, ppr};
use crate::opcode::eval_control;

/// `b.toFcnRcd()`: o domínio e os valores da função, ou `None`.
fn parts_of(value: &Value) -> VResult<Option<(Vec<Value>, Vec<Value>)>> {
    Ok(value.to_fcn_rcd()?.and_then(|fcn| fcn_parts(&fcn)))
}

pub fn empty_bag(_args: &[Value]) -> VResult<Value> {
    Ok(Value::fcn(Vec::new(), Vec::new(), true))
}

/// `IsABag(b)` com o valor já convertido; `None` é o `null` que o original passa adiante.
fn is_a_bag_parts(parts: &Option<(Vec<Value>, Vec<Value>)>) -> bool {
    let Some((_, values)) = parts else {
        return false;
    };
    values
        .iter()
        .all(|value| matches!(value, Value::Int(count) if *count > 0))
}

pub fn is_a_bag(args: &[Value]) -> VResult<Value> {
    Ok(Value::Bool(is_a_bag_parts(&parts_of(&args[0])?)))
}

pub fn bag_cardinality(args: &[Value]) -> VResult<Value> {
    let b = &args[0];
    let Some((_, values)) = parts_of(b)? else {
        return Err(eval_error(
            ec::TLC_MODULE_APPLYING_TO_WRONG_VALUE,
            &[
                "BagCardinality",
                "a function with a finite domain",
                &ppr(b)?,
            ],
        ));
    };
    let mut num: i32 = 0;
    for value in &values {
        match value {
            Value::Int(count) if *count > 0 => num = num.wrapping_add(*count),
            _ => {
                return Err(eval_error(
                    ec::TLC_MODULE_APPLYING_TO_WRONG_VALUE,
                    &["BagCardinality", "a bag", &ppr(b)?],
                ));
            }
        }
    }
    Ok(Value::Int(num))
}

/// A função de `b`, ou o `NullPointerException` de ler o campo `values` de `null`.
fn fcn_or_npe(b: &Value) -> VResult<(Vec<Value>, Vec<Value>)> {
    match parts_of(b)? {
        Some(parts) => Ok(parts),
        None => npe("Cannot read field \"values\" because \"fcn\" is null"),
    }
}

pub fn bag_in(args: &[Value]) -> VResult<Value> {
    let (e, b) = (&args[0], &args[1]);
    let (domain, values) = fcn_or_npe(b)?;
    for (index, elem) in domain.iter().enumerate() {
        if e.equals(elem)? {
            return match &values[index] {
                Value::Int(count) => Ok(Value::Bool(*count > 0)),
                _ => Err(eval_error(
                    ec::TLC_MODULE_ARGUMENT_ERROR,
                    &["second", "BagIn", "bag", &ppr(b)?],
                )),
            };
        }
    }
    Ok(Value::Bool(false))
}

pub fn copies_in(args: &[Value]) -> VResult<Value> {
    let (e, b) = (&args[0], &args[1]);
    let (domain, values) = fcn_or_npe(b)?;
    for (index, elem) in domain.iter().enumerate() {
        if e.equals(elem)? {
            return match &values[index] {
                Value::Int(count) => Ok(Value::Int(*count)),
                _ => Err(eval_error(
                    ec::TLC_MODULE_ARGUMENT_ERROR,
                    &["second", "CopiesIn", "bag", &ppr(b)?],
                )),
            };
        }
    }
    Ok(Value::Int(0))
}

pub fn bag_cup(args: &[Value]) -> VResult<Value> {
    let (b1, b2) = (&args[0], &args[1]);
    let parts1 = parts_of(b1)?;
    let parts2 = parts_of(b2)?;
    // `IsABag(fcn1)` chama `toFcnRcd()` no valor que pode ser `null`.
    if parts1.is_none() {
        npe("Cannot invoke \"tlc2.value.impl.Value.toFcnRcd()\" because \"b\" is null");
    }
    if !is_a_bag_parts(&parts1) {
        return Err(eval_error(
            ec::TLC_MODULE_ARGUMENT_ERROR,
            &["first", "(+)", "bag", &ppr(b1)?],
        ));
    }
    if parts2.is_none() {
        npe("Cannot invoke \"tlc2.value.impl.Value.toFcnRcd()\" because \"b\" is null");
    }
    if !is_a_bag_parts(&parts2) {
        return Err(eval_error(
            ec::TLC_MODULE_ARGUMENT_ERROR,
            &["second", "(+)", "bag", &ppr(b2)?],
        ));
    }
    let (domain1, values1) = parts1.expect("conferido");
    let (domain2, values2) = parts2.expect("conferido");
    let mut domain = domain1.clone();
    let mut values = values1.clone();
    for (i, elem2) in domain2.iter().enumerate() {
        let mut found = false;
        for (j, elem1) in domain1.iter().enumerate() {
            if elem2.equals(elem1)? {
                let v1 = cast_int(&values1[j]);
                let v2 = cast_int(&values2[i]);
                values[j] = Value::Int(v1.wrapping_add(v2));
                found = true;
                break;
            }
        }
        if !found {
            domain.push(elem2.clone());
            values.push(values2[i].clone());
        }
    }
    Ok(Value::fcn(domain, values, false))
}

pub fn bag_diff(args: &[Value]) -> VResult<Value> {
    let (b1, b2) = (&args[0], &args[1]);
    let fcn1 = b1.to_fcn_rcd()?;
    let fcn2 = b2.to_fcn_rcd()?;
    let Some(fcn1_value) = fcn1 else {
        return Err(eval_error(
            ec::TLC_MODULE_ARGUMENT_ERROR,
            &["first", "(-)", "bag", &ppr(b1)?],
        ));
    };
    let Some(fcn2_value) = fcn2 else {
        return Err(eval_error(
            ec::TLC_MODULE_ARGUMENT_ERROR,
            &["second", "(-)", "bag", &ppr(b2)?],
        ));
    };
    let (domain1, values1) = fcn_parts(&fcn1_value).expect("função");
    let (domain2, values2) = fcn_parts(&fcn2_value).expect("função");
    let mut domain = Vec::new();
    let mut values = Vec::new();
    for (i, elem1) in domain1.iter().enumerate() {
        let mut v1 = cast_int(&values1[i]);
        for (j, elem2) in domain2.iter().enumerate() {
            if elem1.equals(elem2)? {
                v1 = v1.wrapping_sub(cast_int(&values2[j]));
                break;
            }
        }
        if v1 > 0 {
            domain.push(elem1.clone());
            values.push(Value::Int(v1));
        }
    }
    let normalized = matches!(&fcn1_value, Value::Fcn(fcn) if fcn.is_normalized());
    Ok(Value::fcn(domain, values, normalized))
}

pub fn bag_union(args: &[Value]) -> VResult<Value> {
    let s = &args[0];
    let Some(Value::Set(set)) = s.to_set_enum()? else {
        return Err(eval_error(
            ec::TLC_MODULE_APPLYING_TO_WRONG_VALUE,
            &["BagUnion", "a finite enumerable set", &ppr(s)?],
        ));
    };
    // Um conjunto não normalizado de bags iguais (`BagUnion({b, b})`) vale `b`, e não `b (+) b`.
    set.normalize()?;
    let elems: Vec<Value> = (0..set.raw_len()).map(|index| set.raw_at(index)).collect();
    match elems.len() {
        0 => return Ok(Value::fcn(Vec::new(), Vec::new(), true)),
        1 => return Ok(elems[0].clone()),
        _ => {}
    }
    let Some((mut domain, mut values)) = parts_of(&elems[0])? else {
        return Err(eval_error(ec::TLC_MODULE_BAG_UNION1, &[&ppr(s)?]));
    };
    for elem in elems.iter().skip(1) {
        let Some((dom, vals)) = parts_of(elem)? else {
            return Err(eval_error(ec::TLC_MODULE_BAG_UNION1, &[&ppr(s)?]));
        };
        for (j, entry) in dom.iter().enumerate() {
            let mut found = false;
            for (k, existing) in domain.iter().enumerate() {
                if entry.equals(existing)? {
                    let v1 = cast_int(&values[k]);
                    let v2 = cast_int(&vals[j]);
                    values[k] = Value::Int(v1.wrapping_add(v2));
                    found = true;
                    break;
                }
            }
            if !found {
                domain.push(entry.clone());
                values.push(vals[j].clone());
            }
        }
    }
    Ok(Value::fcn(domain, values, false))
}

pub fn sq_subseteq(args: &[Value]) -> VResult<Value> {
    let (b1, b2) = (&args[0], &args[1]);
    let fcn1 = b1.to_fcn_rcd()?;
    let fcn2 = b2.to_fcn_rcd()?;
    let Some(fcn1_value) = fcn1 else {
        return Err(eval_error(
            ec::TLC_MODULE_APPLYING_TO_WRONG_VALUE,
            &["\\sqsubseteq", "a function with a finite domain", &ppr(b1)?],
        ));
    };
    let Some(fcn2_value) = fcn2 else {
        return Err(eval_error(
            ec::TLC_MODULE_APPLYING_TO_WRONG_VALUE,
            &["\\sqsubseteq", "a function with a finite domain", &ppr(b2)?],
        ));
    };
    let (domain1, values1) = fcn_parts(&fcn1_value).expect("função");
    let (domain2, values2) = fcn_parts(&fcn2_value).expect("função");
    for (i, elem1) in domain1.iter().enumerate() {
        let mut v1 = cast_int(&values1[i]);
        for (j, elem2) in domain2.iter().enumerate() {
            if elem1.equals(elem2)? {
                v1 = v1.wrapping_sub(cast_int(&values2[j]));
                break;
            }
        }
        if v1 > 0 {
            return Ok(Value::Bool(false));
        }
    }
    Ok(Value::Bool(true))
}

pub fn bag_of_all(args: &[Value]) -> VResult<Value> {
    let (f, b) = (&args[0], &args[1]);
    if !f.is_applicable() {
        return Err(eval_error(
            ec::TLC_MODULE_ARGUMENT_ERROR_AN,
            &["first", "BagOfAll", "operator", &ppr(f)?],
        ));
    }
    let Some((domain, values)) = parts_of(b)? else {
        return Err(eval_error(
            ec::TLC_MODULE_ARGUMENT_ERROR,
            &[
                "second",
                "BagOfAll",
                "function with a finite domain",
                &ppr(b)?,
            ],
        ));
    };
    let mut dom: Vec<Value> = Vec::new();
    let mut vals: Vec<Value> = Vec::new();
    for (i, elem) in domain.iter().enumerate() {
        let val = f.apply_args_with(std::slice::from_ref(elem), eval_control::CLEAR)?;
        let mut found = false;
        for (j, existing) in dom.iter().enumerate() {
            if val.equals(existing)? {
                let v1 = cast_int(&vals[j]);
                let v2 = cast_int(&values[i]);
                vals[j] = Value::Int(v1.wrapping_add(v2));
                found = true;
                break;
            }
        }
        if !found {
            dom.push(val);
            vals.push(values[i].clone());
        }
    }
    Ok(Value::fcn(dom, vals, false))
}

pub fn bag_to_set(args: &[Value]) -> VResult<Value> {
    let b = &args[0];
    match b.to_fcn_rcd()? {
        Some(fcn) => fcn.get_domain(),
        None => Err(eval_error(
            ec::TLC_MODULE_APPLYING_TO_WRONG_VALUE,
            &["BagToSet", "a function with a finite domain", &ppr(b)?],
        )),
    }
}

pub fn set_to_bag(args: &[Value]) -> VResult<Value> {
    let b = &args[0];
    let Some(Value::Set(set)) = b.to_set_enum()? else {
        return Err(eval_error(
            ec::TLC_MODULE_APPLYING_TO_WRONG_VALUE,
            &["BagToSet", "a function with a finite domain", &ppr(b)?],
        ));
    };
    // `SetToBag` com elementos repetidos faria `BagToSet` falhar.
    if !set.is_normalized() {
        set.normalize()?;
    }
    let domain: Vec<Value> = (0..set.raw_len()).map(|index| set.raw_at(index)).collect();
    let values = vec![Value::Int(1); domain.len()];
    Ok(Value::fcn(domain, values, set.is_normalized()))
}
