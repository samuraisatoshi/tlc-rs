use tla_layout::{enumerate, Domain, FiniteType, Kind};
use tla_value::Value;

use super::convert::{const_words, domain_matches};
use super::set_lit::is_set_value;
use super::value::{Place, Res, Sv};

pub(super) fn contains_subset(ty: &FiniteType) -> bool {
    match ty.kind() {
        Kind::Subset { .. } => true,
        Kind::Record(fields) => fields.iter().any(|field| contains_subset(&field.ty)),
        Kind::Tuple(elems) => elems.iter().any(contains_subset),
        Kind::Fcn { range, .. } => contains_subset(range),
        Kind::Seq { elem, .. } => contains_subset(elem),
        Kind::Union(variants) => variants.iter().any(contains_subset),
        Kind::Bool | Kind::Int { .. } | Kind::Enum(_) => false,
    }
}

fn value_kind_tag(value: &Value) -> u8 {
    match value {
        Value::Bool(_) => 0,
        Value::Int(_) => 1,
        Value::Str(_) => 2,
        Value::Model(m) if m.ty == 0 => 3,
        Value::Model(_) => 4,
        Value::Record(_) => 5,
        Value::Tuple(_) => 6,
        Value::Fcn(_) => 7,
        _ => 8,
    }
}

fn slice_samples(items: &[Value]) -> Vec<Value> {
    let mut seen = [false; 9];
    let mut out = Vec::new();
    for elem in items {
        let tag = value_kind_tag(elem) as usize;
        if matches!(elem, Value::Model(m) if m.ty != 0)
            || matches!(elem, Value::Record(_) | Value::Tuple(_) | Value::Fcn(_))
            || tag == 8
        {
            out.push(elem.clone());
        } else if !seen[tag] {
            seen[tag] = true;
            out.push(elem.clone());
        }
    }
    out
}

fn first_sample(ty: &FiniteType) -> Res<Value> {
    let samples = type_samples(ty)?;
    samples
        .into_iter()
        .next()
        .ok_or_else(|| "cannot sample empty type".to_string())
}

pub(super) fn type_samples(ty: &FiniteType) -> Res<Vec<Value>> {
    match ty.kind() {
        Kind::Bool => Ok(vec![Value::Bool(false)]),
        Kind::Int { low, .. } => Ok(vec![Value::Int(*low)]),
        Kind::Enum(u) => {
            let out = slice_samples(u.elems());
            if out.is_empty() {
                Err("empty enumeration type".to_string())
            } else {
                Ok(out)
            }
        }
        Kind::Subset { members, .. } => {
            if members.is_empty() {
                Ok(vec![Value::set(Vec::new(), true)])
            } else {
                Ok(vec![Value::set(vec![members[0].clone()], true)])
            }
        }
        Kind::Seq { elem, cap } => {
            if *cap == 0 {
                Ok(vec![Value::tuple(Vec::new())])
            } else {
                Ok(vec![Value::tuple(vec![first_sample(elem)?])])
            }
        }
        Kind::Record(fields) => {
            let mut names = Vec::with_capacity(fields.len());
            let mut values = Vec::with_capacity(fields.len());
            for field in fields {
                names.push(field.name);
                values.push(first_sample(&field.ty)?);
            }
            Ok(vec![Value::record(names, values, true)])
        }
        Kind::Tuple(elems) => {
            let mut values = Vec::with_capacity(elems.len());
            for elem in elems {
                values.push(first_sample(elem)?);
            }
            Ok(vec![Value::tuple(values)])
        }
        Kind::Fcn { domain, range } => {
            let val = first_sample(range)?;
            let values = vec![val; domain.len()];
            let fcn = match domain {
                Domain::Keys(u) => {
                    tla_value::fcn_rcd::FcnRcd::from_domain(u.elems().to_vec(), values, true)
                }
                Domain::Interval { low, high } => tla_value::fcn_rcd::FcnRcd::from_interval(
                    tla_value::interval::Interval::new(*low, *high),
                    values,
                ),
            };
            Ok(vec![Value::Fcn(std::sync::Arc::new(fcn))])
        }
        Kind::Union(variants) => {
            let mut out = Vec::new();
            for variant in variants {
                out.extend(type_samples(variant)?);
            }
            Ok(out)
        }
    }
}

pub(super) fn domain_key_samples(domain: &Domain) -> Vec<Value> {
    match domain {
        Domain::Keys(u) => slice_samples(u.elems()),
        Domain::Interval { low, high } if low <= high => vec![Value::Int(*low)],
        Domain::Interval { .. } => Vec::new(),
    }
}

fn domain_key_at(domain: &Domain, idx: usize) -> Value {
    match domain {
        Domain::Keys(u) => u.elems()[idx].clone(),
        Domain::Interval { low, .. } => Value::Int(low + idx as i32),
    }
}

fn domains_equal(a: &Domain, b: &Domain) -> Res<bool> {
    if a.len() != b.len() {
        return Ok(false);
    }
    let b_keys: Vec<Value> = (0..b.len()).map(|i| domain_key_at(b, i)).collect();
    for i in 0..a.len() {
        let ka = domain_key_at(a, i);
        let mut found = false;
        for kb in &b_keys {
            values_comparable(&ka, kb)?;
            if ka.equals(kb).map_err(|e| e.message.clone())? {
                found = true;
            }
        }
        if !found {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(super) fn values_comparable(a: &Value, b: &Value) -> Res<()> {
    match (a, b) {
        (Value::Tuple(ta), Value::Tuple(tb)) => {
            if ta.elems.len() == tb.elems.len() {
                for (ea, eb) in ta.elems.iter().zip(tb.elems.iter()) {
                    values_comparable(ea, eb)?;
                }
            }
            Ok(())
        }
        (Value::Record(ra), Value::Record(rb)) => {
            let (na, va) = ra.normalized_parts().map_err(|e| e.message.clone())?;
            let (nb, vb) = rb.normalized_parts().map_err(|e| e.message.clone())?;
            if na == nb {
                for (ea, eb) in va.iter().zip(vb.iter()) {
                    values_comparable(ea, eb)?;
                }
            }
            Ok(())
        }
        (Value::Fcn(fa), Value::Fcn(fb)) => {
            let da = fa.domain_vec();
            let db = fb.domain_vec();
            for ka in &da {
                for kb in &db {
                    values_comparable(ka, kb)?;
                }
            }
            if da.len() == db.len() {
                let mut matched = true;
                for ka in &da {
                    if fb
                        .select_domain(ka)
                        .map_err(|e| e.message.clone())?
                        .is_none()
                    {
                        matched = false;
                        break;
                    }
                }
                if matched {
                    for ka in &da {
                        let va = fa.select_domain(ka).map_err(|e| e.message.clone())?;
                        let vb = fb.select_domain(ka).map_err(|e| e.message.clone())?;
                        if let (Some(ea), Some(eb)) = (va, vb) {
                            values_comparable(&ea, &eb)?;
                        }
                    }
                }
            }
            Ok(())
        }
        (x, y) if is_set_value(x) && is_set_value(y) => {
            let xa = enumerate(x).map_err(|e| e.to_string())?;
            let yb = enumerate(y).map_err(|e| e.to_string())?;
            for ea in &slice_samples(&xa) {
                for eb in &slice_samples(&yb) {
                    values_comparable(ea, eb)?;
                }
            }
            Ok(())
        }
        _ => {
            let _ = a.equals(b).map_err(|e| e.message.clone())?;
            let _ = b.equals(a).map_err(|e| e.message.clone())?;
            let _ = a.compare_to(b).map_err(|e| e.message.clone())?;
            let _ = b.compare_to(a).map_err(|e| e.message.clone())?;
            Ok(())
        }
    }
}

pub(super) fn const_comparable(ty: &FiniteType, value: &Value) -> Res<()> {
    if matches!(value, Value::Model(m) if m.ty == 0) {
        return Ok(());
    }
    match ty.kind() {
        Kind::Subset { members, .. } => {
            let _ = const_words(members, value)?;
            let elems = enumerate(value).map_err(|e| e.to_string())?;
            for ms in &slice_samples(members) {
                for ev in &slice_samples(&elems) {
                    values_comparable(ms, ev)?;
                }
            }
            Ok(())
        }
        Kind::Bool | Kind::Int { .. } | Kind::Enum(_) => {
            for sample in type_samples(ty)? {
                values_comparable(&sample, value)?;
            }
            Ok(())
        }
        Kind::Record(fields) => match value {
            Value::Record(rcd) => {
                let (names, vals) = rcd.normalized_parts().map_err(|e| e.message.clone())?;
                if names.len() != fields.len()
                    || !fields.iter().zip(names).all(|(f, n)| f.name == *n)
                {
                    return Ok(());
                }
                for (field, val) in fields.iter().zip(vals) {
                    const_comparable(&field.ty, val)?;
                }
                Ok(())
            }
            _ => Err("incomparable or cross-form record constant".to_string()),
        },
        Kind::Tuple(elems) => match value {
            Value::Tuple(tup) => {
                if tup.elems.len() != elems.len() {
                    return Ok(());
                }
                for (elem_ty, elem_val) in elems.iter().zip(tup.elems.iter()) {
                    const_comparable(elem_ty, elem_val)?;
                }
                Ok(())
            }
            _ => Err("incomparable or cross-form tuple constant".to_string()),
        },
        Kind::Fcn { domain, range } => match value {
            Value::Fcn(fcn) => {
                let dom_vec = fcn.domain_vec();
                for sample_key in domain_key_samples(domain) {
                    for key in &dom_vec {
                        values_comparable(&sample_key, key)?;
                    }
                }
                let dom_val = Value::set(dom_vec, false);
                if !domain_matches(domain, &dom_val) {
                    return Ok(());
                }
                for i in 0..domain.len() {
                    let key = domain_key_at(domain, i);
                    if let Some(entry) = fcn.select_domain(&key).map_err(|e| e.message.clone())? {
                        const_comparable(range, &entry)?;
                    }
                }
                Ok(())
            }
            _ => Err("incomparable or cross-form function constant".to_string()),
        },
        Kind::Seq { elem, .. } => match value {
            Value::Tuple(tup) => {
                for ev in tup.elems.iter() {
                    const_comparable(elem, ev)?;
                }
                Ok(())
            }
            _ => Err("incomparable or cross-form sequence constant".to_string()),
        },
        Kind::Union(variants) => {
            for variant in variants {
                const_comparable(variant, value)?;
            }
            Ok(())
        }
    }
}

pub(super) fn types_comparable(a: &FiniteType, b: &FiniteType) -> Res<()> {
    if let Kind::Union(variants) = a.kind() {
        for variant in variants {
            types_comparable(variant, b)?;
        }
        return Ok(());
    }
    if let Kind::Union(variants) = b.kind() {
        for variant in variants {
            types_comparable(a, variant)?;
        }
        return Ok(());
    }
    match (a.kind(), b.kind()) {
        (Kind::Bool, Kind::Bool) | (Kind::Int { .. }, Kind::Int { .. }) => Ok(()),
        (Kind::Subset { members: ma, .. }, Kind::Subset { members: mb, .. }) => {
            for va in &slice_samples(ma) {
                for vb in &slice_samples(mb) {
                    values_comparable(va, vb)?;
                }
            }
            Ok(())
        }
        (Kind::Seq { elem: ea, .. }, Kind::Seq { elem: eb, .. }) => types_comparable(ea, eb),
        (Kind::Tuple(ea), Kind::Tuple(eb)) => {
            if ea.len() == eb.len() {
                for (xa, xb) in ea.iter().zip(eb.iter()) {
                    types_comparable(xa, xb)?;
                }
            }
            Ok(())
        }
        (Kind::Seq { elem, .. }, Kind::Tuple(tup)) | (Kind::Tuple(tup), Kind::Seq { elem, .. }) => {
            for item in tup {
                types_comparable(elem, item)?;
            }
            Ok(())
        }
        (Kind::Record(fa), Kind::Record(fb)) => {
            if fa.len() == fb.len() && fa.iter().zip(fb.iter()).all(|(x, y)| x.name == y.name) {
                for (x, y) in fa.iter().zip(fb.iter()) {
                    types_comparable(&x.ty, &y.ty)?;
                }
            }
            Ok(())
        }
        (
            Kind::Fcn {
                domain: da,
                range: ra,
            },
            Kind::Fcn {
                domain: db,
                range: rb,
            },
        ) => {
            for ka in domain_key_samples(da) {
                for kb in domain_key_samples(db) {
                    values_comparable(&ka, &kb)?;
                }
            }
            if domains_equal(da, db)? {
                types_comparable(ra, rb)?;
            }
            Ok(())
        }
        (Kind::Enum(u), _) => {
            for sample in slice_samples(u.elems()) {
                const_comparable(b, &sample)?;
            }
            Ok(())
        }
        (_, Kind::Enum(u)) => {
            for sample in slice_samples(u.elems()) {
                const_comparable(a, &sample)?;
            }
            Ok(())
        }
        _ => {
            for va in type_samples(a)? {
                const_comparable(b, &va)?;
            }
            for vb in type_samples(b)? {
                const_comparable(a, &vb)?;
            }
            Ok(())
        }
    }
}

pub(super) fn sv_comparable(a: &Sv, b: &Sv) -> Res<()> {
    match (a, b) {
        (Sv::Const(va), Sv::Const(vb)) => values_comparable(va, vb),
        (Sv::Const(v), Sv::Reg(_, ty))
        | (Sv::Const(v), Sv::Place(Place { ty, .. }))
        | (Sv::Reg(_, ty), Sv::Const(v))
        | (Sv::Place(Place { ty, .. }), Sv::Const(v)) => const_comparable(ty, v),
        (Sv::Reg(_, ta), Sv::Reg(_, tb))
        | (Sv::Reg(_, ta), Sv::Place(Place { ty: tb, .. }))
        | (Sv::Place(Place { ty: ta, .. }), Sv::Reg(_, tb))
        | (Sv::Place(Place { ty: ta, .. }), Sv::Place(Place { ty: tb, .. })) => {
            types_comparable(ta, tb)
        }
    }
}

pub(super) fn check_elems_comparable(elems: &[Sv]) -> Res<()> {
    for i in 0..elems.len() {
        for j in (i + 1)..elems.len() {
            sv_comparable(&elems[i], &elems[j])?;
        }
    }
    Ok(())
}

fn check_slice_self_comparable(items: &[Value]) -> Res<()> {
    let samples = slice_samples(items);
    for i in 0..samples.len() {
        for j in (i + 1)..samples.len() {
            values_comparable(&samples[i], &samples[j])?;
        }
    }
    Ok(())
}

pub(super) fn validate_type_self_comparable(ty: &FiniteType) -> Res<()> {
    match ty.kind() {
        Kind::Bool | Kind::Int { .. } => Ok(()),
        Kind::Enum(u) => check_slice_self_comparable(u.elems()),
        Kind::Subset { elem, members } => {
            validate_type_self_comparable(elem)?;
            check_slice_self_comparable(members)
        }
        Kind::Record(fields) => {
            for field in fields {
                validate_type_self_comparable(&field.ty)?;
            }
            Ok(())
        }
        Kind::Tuple(elems) => {
            for elem in elems {
                validate_type_self_comparable(elem)?;
            }
            Ok(())
        }
        Kind::Seq { elem, .. } => validate_type_self_comparable(elem),
        Kind::Fcn { domain, range } => {
            if let Domain::Keys(u) = domain {
                check_slice_self_comparable(u.elems())?;
            }
            validate_type_self_comparable(range)
        }
        Kind::Union(variants) => {
            for variant in variants {
                validate_type_self_comparable(variant)?;
            }
            Ok(())
        }
    }
}
