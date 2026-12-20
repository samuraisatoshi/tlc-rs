use tla_layout::{enumerate, Domain, FiniteType, Kind};
use tla_value::Value;

use super::cmp_check::{fcn_normalized_kv, slice_samples, values_comparable};
use super::convert::{const_words, encode_opt};
use super::set_lit::is_set_value;
use super::value::Res;

pub(super) fn check_slice_self_comparable(items: &[Value]) -> Res<()> {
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

pub(super) fn check_encoded_subsets_comparable(ty: &FiniteType, value: &Value) -> Res<()> {
    match ty.kind() {
        Kind::Bool | Kind::Int { .. } => Ok(()),
        Kind::Subset { members, .. } => {
            let _ = const_words(members, value)?;
            Ok(())
        }
        Kind::Enum(u) => {
            for sample in slice_samples(u.elems()) {
                values_comparable(&sample, value)?;
            }
            Ok(())
        }
        Kind::Record(fields) => {
            if let Value::Record(rcd) = value {
                let (_, vals) = rcd.normalized_parts().map_err(|e| e.message.clone())?;
                for (field, val) in fields.iter().zip(vals) {
                    check_encoded_subsets_comparable(&field.ty, val)?;
                }
            }
            Ok(())
        }
        Kind::Tuple(elems) => {
            if let Value::Tuple(tup) = value {
                for (elem_ty, ev) in elems.iter().zip(tup.elems.iter()) {
                    check_encoded_subsets_comparable(elem_ty, ev)?;
                }
            }
            Ok(())
        }
        Kind::Seq { elem, .. } => {
            if let Value::Tuple(tup) = value {
                for ev in tup.elems.iter() {
                    check_encoded_subsets_comparable(elem, ev)?;
                }
            }
            Ok(())
        }
        Kind::Fcn { range, .. } => {
            if let Value::Fcn(fcn) = value {
                let (_, vals) = fcn_normalized_kv(fcn)?;
                for val in &vals {
                    check_encoded_subsets_comparable(range, val)?;
                }
            }
            Ok(())
        }
        Kind::Union(variants) => {
            for variant in variants {
                if encode_opt(variant, value)?.is_some() {
                    check_encoded_subsets_comparable(variant, value)?;
                    break;
                }
            }
            Ok(())
        }
    }
}

fn check_set_elem_comparable(set: &Value, elem: &Value) -> Res<()> {
    match set {
        Value::Set(se) => {
            let elems = se.normalized_elems().map_err(|e| e.message.clone())?;
            for sample in slice_samples(elems) {
                values_comparable(&sample, elem)?;
            }
            Ok(())
        }
        Value::Interval(iv) => {
            if iv.low <= iv.high {
                values_comparable(&Value::Int(iv.low), elem)?;
            }
            Ok(())
        }
        Value::Cup(c) => {
            check_set_elem_comparable(&c.set1, elem)?;
            check_set_elem_comparable(&c.set2, elem)
        }
        Value::Cap(c) => {
            check_set_elem_comparable(&c.set1, elem)?;
            check_set_elem_comparable(&c.set2, elem)
        }
        Value::Diff(d) => {
            check_set_elem_comparable(&d.set1, elem)?;
            check_set_elem_comparable(&d.set2, elem)
        }
        Value::Subset(sub) => {
            if is_set_value(elem) {
                if let Ok(xs) = enumerate(elem) {
                    for sample in slice_samples(&xs) {
                        check_set_elem_comparable(&sub.set, &sample)?;
                    }
                    return Ok(());
                }
            }
            values_comparable(&Value::set(Vec::new(), true), elem)
        }
        _ => {
            if let Ok(elems) = enumerate(set) {
                for sample in slice_samples(&elems) {
                    values_comparable(&sample, elem)?;
                }
            }
            Ok(())
        }
    }
}

pub(super) fn checked_set_member(set: &Value, elem: &Value) -> Res<bool> {
    check_set_elem_comparable(set, elem)?;
    set.member(elem).map_err(|e| e.message.clone())
}
