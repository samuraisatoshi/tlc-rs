use std::sync::Arc;

use crate::enumerate::lazy_variants;
use crate::error::VResult;
use crate::fcn_rcd::FcnRcd;
use crate::fingerprint::extend_string_value;
use crate::fp64::Fp64;
use crate::kind;
use crate::model::ModelValue;
use crate::perm::MVPerm;
use crate::set_enum::SetEnum;
use crate::value::Value;

const SMALL_CAP: usize = 16;
const STACK_CAP: usize = 64;

enum IndexOrder {
    Identity,
    Small([u8; SMALL_CAP]),
    Stack([u8; STACK_CAP]),
    Heap(Vec<usize>),
}

impl IndexOrder {
    #[inline]
    fn at(&self, pos: usize) -> usize {
        match self {
            IndexOrder::Identity => pos,
            IndexOrder::Small(buf) => usize::from(buf[pos]),
            IndexOrder::Stack(buf) => usize::from(buf[pos]),
            IndexOrder::Heap(vec) => vec[pos],
        }
    }
}

#[inline]
fn consecutive_mv_base(items: &[Value]) -> Option<usize> {
    let Value::Model(first) = items.first()? else {
        return None;
    };
    let base = usize::from(first.index);
    for (offset, item) in items.iter().enumerate().skip(1) {
        let Value::Model(mv) = item else {
            return None;
        };
        if usize::from(mv.index) != base + offset {
            return None;
        }
    }
    Some(base)
}

pub fn prepare_fast_symmetry(value: &Value) -> VResult<bool> {
    match value {
        Value::Bool(_) | Value::Int(_) | Value::Str(_) | Value::Model(_) | Value::Interval(_) => {
            Ok(true)
        }
        Value::Null | Value::Undef | Value::Ext(_) | lazy_variants!() => Ok(false),
        Value::Tuple(tuple) => {
            for elem in &tuple.elems {
                if !prepare_fast_symmetry(elem)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        Value::Record(record) => {
            let (_, values) = record.normalized_parts()?;
            for item in values {
                if !prepare_fast_symmetry(item)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        Value::Fcn(fcn) => {
            if !fcn.has_domain_list() || fcn.intv.is_some() {
                return Ok(false);
            }
            let (dom_opt, values) = fcn.normalized_parts()?;
            let Some(dom) = dom_opt else {
                return Ok(false);
            };
            for key in dom {
                if !prepare_fast_symmetry(key)? {
                    return Ok(false);
                }
            }
            for item in values {
                if !prepare_fast_symmetry(item)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        Value::Set(set) => {
            let elems = set.normalized_elems()?;
            for elem in elems {
                if !prepare_fast_symmetry(elem)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
    }
}

#[inline]
fn mapped_model(model: ModelValue, perm: Option<&MVPerm>) -> ModelValue {
    match perm {
        Some(p) => p.map_model(model),
        None => model,
    }
}

#[inline]
fn permute_if(value: &Value, perm: Option<&MVPerm>) -> VResult<Value> {
    match perm {
        Some(p) => value.permute(p),
        None => Ok(value.clone()),
    }
}

#[inline]
fn definitely_fixed(value: &Value, perm: &MVPerm) -> bool {
    match value {
        Value::Bool(_) | Value::Int(_) | Value::Str(_) | Value::Interval(_) => true,
        Value::Model(model) => perm.get(model).is_none(),
        _ => false,
    }
}

#[inline]
fn sort_model_slice<const CAP: usize>(items: &[Value], p: &MVPerm) -> Option<[u8; CAP]> {
    let len = items.len();
    let Value::Model(first_mv) = items[0] else {
        unreachable!()
    };
    let mut keys = [(p.map_model(first_mv), 0u8); CAP];
    let mut sorted_already = true;
    for (i, item) in items.iter().enumerate().skip(1) {
        let Value::Model(mv) = item else {
            unreachable!()
        };
        let mapped = p.map_model(*mv);
        if keys[i - 1].0.val.compare(mapped.val) > 0 {
            sorted_already = false;
        }
        keys[i] = (mapped, i as u8);
    }
    if sorted_already {
        return None;
    }
    for i in 1..len {
        let cur = keys[i];
        if keys[i - 1].0.val.compare(cur.0.val) <= 0 {
            continue;
        }
        let mut j = i;
        while j > 0 && cur.0.val.compare(keys[j - 1].0.val) < 0 {
            keys[j] = keys[j - 1];
            j -= 1;
        }
        keys[j] = cur;
    }
    let mut out = [0u8; CAP];
    for i in 0..len {
        out[i] = keys[i].1;
    }
    Some(out)
}

fn sort_slice_indices(items: &[Value], perm: Option<&MVPerm>) -> VResult<IndexOrder> {
    let Some(p) = perm else {
        return Ok(IndexOrder::Identity);
    };
    let len = items.len();
    if len <= 1 || items.iter().all(|v| definitely_fixed(v, p)) {
        return Ok(IndexOrder::Identity);
    }
    if len <= SMALL_CAP && items.iter().all(|v| matches!(v, Value::Model(_))) {
        return Ok(match sort_model_slice::<SMALL_CAP>(items, p) {
            Some(out) => IndexOrder::Small(out),
            None => IndexOrder::Identity,
        });
    }
    if len <= STACK_CAP && items.iter().all(|v| matches!(v, Value::Model(_))) {
        return Ok(match sort_model_slice::<STACK_CAP>(items, p) {
            Some(out) => IndexOrder::Stack(out),
            None => IndexOrder::Identity,
        });
    }
    if len <= STACK_CAP {
        let mut out = [0u8; STACK_CAP];
        for (i, slot) in out.iter_mut().take(len).enumerate() {
            *slot = i as u8;
        }
        let mut changed = false;
        for i in 1..len {
            let cur = out[i];
            if compare_under_perms(
                &items[usize::from(out[i - 1])],
                perm,
                &items[usize::from(cur)],
                perm,
            )? <= 0
            {
                continue;
            }
            changed = true;
            let (mut low, mut high) = (0usize, i - 1);
            while low < high {
                let mid = (low + high) >> 1;
                if compare_under_perms(
                    &items[usize::from(cur)],
                    perm,
                    &items[usize::from(out[mid])],
                    perm,
                )? < 0
                {
                    high = mid;
                } else {
                    low = mid + 1;
                }
            }
            out[low..=i].rotate_right(1);
            out[low] = cur;
        }
        if !changed {
            return Ok(IndexOrder::Identity);
        }
        return Ok(IndexOrder::Stack(out));
    }
    let mut out: Vec<usize> = (0..len).collect();
    for i in 1..len {
        let cur = out[i];
        if compare_under_perms(&items[out[i - 1]], perm, &items[cur], perm)? <= 0 {
            continue;
        }
        let (mut low, mut high) = (0usize, i - 1);
        while low < high {
            let mid = (low + high) >> 1;
            if compare_under_perms(&items[cur], perm, &items[out[mid]], perm)? < 0 {
                high = mid;
            } else {
                low = mid + 1;
            }
        }
        out[low..=i].rotate_right(1);
        out[low] = cur;
    }
    Ok(IndexOrder::Heap(out))
}

pub fn compare_under_perms(
    a: &Value,
    pa: Option<&MVPerm>,
    b: &Value,
    pb: Option<&MVPerm>,
) -> VResult<i32> {
    if pa.is_none() && pb.is_none() {
        return a.compare_to(b);
    }
    match (a, b) {
        (Value::Model(ma), Value::Model(mb)) => {
            Ok(mapped_model(*ma, pa).val.compare(mapped_model(*mb, pb).val))
        }
        (Value::Model(_), _) => Ok(-1),
        (Value::Interval(_), Value::Model(mb)) => {
            a.compare_to(&Value::Model(mapped_model(*mb, pb)))
        }
        (_, Value::Model(_)) => Ok(1),
        (Value::Bool(x), Value::Bool(y)) => Ok(i32::from(*x) - i32::from(*y)),
        (Value::Int(x), Value::Int(y)) => Ok(match x.cmp(y) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        }),
        (Value::Str(x), Value::Str(y)) => Ok(x.compare(*y)),
        (Value::Interval(_), Value::Interval(_)) => a.compare_to(b),
        (Value::Tuple(ta), Value::Tuple(tb)) => {
            if Arc::ptr_eq(ta, tb) && pa == pb {
                return Ok(0);
            }
            let diff = ta.elems.len() as i32 - tb.elems.len() as i32;
            if diff != 0 {
                return Ok(diff);
            }
            for (va, vb) in ta.elems.iter().zip(&tb.elems) {
                let cmp = compare_under_perms(va, pa, vb, pb)?;
                if cmp != 0 {
                    return Ok(cmp);
                }
            }
            Ok(0)
        }
        (Value::Record(ra), Value::Record(rb)) => {
            if Arc::ptr_eq(ra, rb) && pa == pb {
                return Ok(0);
            }
            let (na, va) = ra.normalized_parts()?;
            let (nb, vb) = rb.normalized_parts()?;
            let diff = na.len() as i32 - nb.len() as i32;
            if diff != 0 {
                return Ok(diff);
            }
            for ((&ka, &kb), (xa, xb)) in na.iter().zip(nb).zip(va.iter().zip(vb)) {
                let cmp = ka.compare(kb);
                if cmp != 0 {
                    return Ok(cmp);
                }
                let cmp = compare_under_perms(xa, pa, xb, pb)?;
                if cmp != 0 {
                    return Ok(cmp);
                }
            }
            Ok(0)
        }
        (Value::Fcn(fa), Value::Fcn(fb)) => compare_fcns_under_perms(fa, pa, fb, pb),
        (Value::Set(sa), Value::Set(sb)) => compare_sets_under_perms(sa, pa, sb, pb),
        _ => {
            let left = permute_if(a, pa)?;
            let right = permute_if(b, pb)?;
            left.compare_to(&right)
        }
    }
}

fn compare_fcns_under_perms(
    fa: &Arc<FcnRcd>,
    pa: Option<&MVPerm>,
    fb: &Arc<FcnRcd>,
    pb: Option<&MVPerm>,
) -> VResult<i32> {
    if Arc::ptr_eq(fa, fb) && pa == pb {
        return Ok(0);
    }
    let (da_opt, va) = fa.normalized_parts()?;
    let (db_opt, vb) = fb.normalized_parts()?;
    let diff = va.len() as i32 - vb.len() as i32;
    if diff != 0 {
        return Ok(diff);
    }
    let (Some(da), Some(db)) = (da_opt, db_opt) else {
        let left = permute_if(&Value::Fcn(Arc::clone(fa)), pa)?;
        let right = permute_if(&Value::Fcn(Arc::clone(fb)), pb)?;
        return left.compare_to(&right);
    };
    let len = va.len();
    if len == 0 {
        return Ok(0);
    }
    if let Some(base) = consecutive_mv_base(da) {
        let same_dom =
            std::ptr::eq(da.as_ptr(), db.as_ptr()) || consecutive_mv_base(db) == Some(base);
        if same_dom
            && pa.is_none_or(|p| p.stabilizes_range(base, len))
            && pb.is_none_or(|p| p.stabilizes_range(base, len))
        {
            for i in 0..len {
                let ia = pa.map_or(i, |p| p.inv_index(base + i) - base);
                let ib = pb.map_or(i, |p| p.inv_index(base + i) - base);
                let cmp = compare_under_perms(&va[ia], pa, &vb[ib], pb)?;
                if cmp != 0 {
                    return Ok(cmp);
                }
            }
            return Ok(0);
        }
    }
    let ord_a = sort_slice_indices(da, pa)?;
    let ord_b = sort_slice_indices(db, pb)?;
    for i in 0..va.len() {
        let ia = ord_a.at(i);
        let ib = ord_b.at(i);
        let cmp = compare_under_perms(&da[ia], pa, &db[ib], pb)?;
        if cmp != 0 {
            return Ok(cmp);
        }
        let cmp = compare_under_perms(&va[ia], pa, &vb[ib], pb)?;
        if cmp != 0 {
            return Ok(cmp);
        }
    }
    Ok(0)
}

fn compare_sets_under_perms(
    sa: &Arc<SetEnum>,
    pa: Option<&MVPerm>,
    sb: &Arc<SetEnum>,
    pb: Option<&MVPerm>,
) -> VResult<i32> {
    if Arc::ptr_eq(sa, sb) && pa == pb {
        return Ok(0);
    }
    let ea = sa.normalized_elems()?;
    let eb = sb.normalized_elems()?;
    let diff = ea.len() as i32 - eb.len() as i32;
    if diff != 0 {
        return Ok(diff);
    }
    if ea.is_empty() {
        return Ok(0);
    }
    let ord_a = sort_slice_indices(ea, pa)?;
    let ord_b = sort_slice_indices(eb, pb)?;
    for i in 0..ea.len() {
        let cmp = compare_under_perms(&ea[ord_a.at(i)], pa, &eb[ord_b.at(i)], pb)?;
        if cmp != 0 {
            return Ok(cmp);
        }
    }
    Ok(0)
}

pub fn fingerprint_under_perm(value: &Value, fp64: &Fp64, fp: u64, perm: &MVPerm) -> VResult<u64> {
    match value {
        Value::Bool(_) | Value::Int(_) | Value::Str(_) | Value::Interval(_) => {
            value.fingerprint(fp64, fp)
        }
        Value::Model(model) => {
            let mapped = perm.map_model(*model);
            Ok(fp64.extend_byte_int(fp, kind::MODELVALUE, mapped.val.get() as i32))
        }
        Value::Tuple(tuple) => {
            let mut fp = fp64.extend_byte_int(fp, kind::FCNRCDVALUE, tuple.elems.len() as i32);
            for (i, elem) in tuple.elems.iter().enumerate() {
                fp = fp64.extend_byte_int(fp, kind::INTVALUE, i as i32 + 1);
                fp = fingerprint_under_perm(elem, fp64, fp, perm)?;
            }
            Ok(fp)
        }
        Value::Record(record) => {
            let (names, values) = record.normalized_parts()?;
            let mut fp = fp64.extend_byte_int(fp, kind::FCNRCDVALUE, names.len() as i32);
            for (&name, item) in names.iter().zip(values) {
                fp = tla_intern::with_text(name, |text| extend_string_value(fp64, fp, text))
                    .unwrap_or_else(|| extend_string_value(fp64, fp, ""));
                fp = fingerprint_under_perm(item, fp64, fp, perm)?;
            }
            Ok(fp)
        }
        Value::Fcn(fcn) => {
            let (dom_opt, values) = fcn.normalized_parts()?;
            let Some(dom) = dom_opt else {
                return value.permute(perm)?.fingerprint(fp64, fp);
            };
            let len = values.len();
            if let Some(base) = consecutive_mv_base(dom) {
                if perm.stabilizes_range(base, len) {
                    let mut fp = fp64.extend_byte_int(fp, kind::FCNRCDVALUE, len as i32);
                    for (i, key) in dom.iter().enumerate() {
                        let idx = perm.inv_index(base + i) - base;
                        fp = key.fingerprint(fp64, fp)?;
                        fp = fingerprint_under_perm(&values[idx], fp64, fp, perm)?;
                    }
                    return Ok(fp);
                }
            }
            let ord = sort_slice_indices(dom, Some(perm))?;
            let mut fp = fp64.extend_byte_int(fp, kind::FCNRCDVALUE, values.len() as i32);
            for i in 0..values.len() {
                let idx = ord.at(i);
                fp = fingerprint_under_perm(&dom[idx], fp64, fp, perm)?;
                fp = fingerprint_under_perm(&values[idx], fp64, fp, perm)?;
            }
            Ok(fp)
        }
        Value::Set(set) => {
            let elems = set.normalized_elems()?;
            let ord = sort_slice_indices(elems, Some(perm))?;
            let mut fp = fp64.extend_byte_int(fp, kind::SETENUMVALUE, elems.len() as i32);
            for i in 0..elems.len() {
                fp = fingerprint_under_perm(&elems[ord.at(i)], fp64, fp, perm)?;
            }
            Ok(fp)
        }
        _ => value.permute(perm)?.fingerprint(fp64, fp),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> tla_intern::Exclusive {
        let gate = tla_intern::exclusive();
        tla_intern::reset();
        crate::model::init();
        gate
    }

    #[test]
    fn compare_and_fingerprint_under_perms_match_materialized_permute() {
        let _gate = fresh();
        let fp64 = Fp64::from_index(0).expect("fp64");
        let (s1, s2, s3) = (Value::model("s1"), Value::model("s2"), Value::model("s3"));
        crate::model::set_values();
        let (Value::Model(m1), Value::Model(m2), Value::Model(m3)) =
            (s1.clone(), s2.clone(), s3.clone())
        else {
            unreachable!()
        };
        let mut swap12 = MVPerm::new();
        swap12.put(&m1, &m2).unwrap();
        swap12.put(&m2, &m1).unwrap();
        assert!(swap12.is_bijection() && swap12.stabilizes_range(0, 3));
        let mut cyc = MVPerm::new();
        cyc.put(&m1, &m2).unwrap();
        cyc.put(&m2, &m3).unwrap();
        cyc.put(&m3, &m1).unwrap();
        assert!(cyc.is_bijection() && cyc.stabilizes_range(0, 3));
        let mut non_bij = MVPerm::new();
        non_bij.put(&m1, &m2).unwrap();
        assert!(!non_bij.is_bijection());
        let (k_src, k_bal) = (tla_intern::intern("src"), tla_intern::intern("bal"));
        let msg_a = Value::record(vec![k_src, k_bal], vec![s2.clone(), Value::Int(1)], false);
        let msg_b = Value::record(vec![k_src, k_bal], vec![s1.clone(), Value::Int(2)], false);
        let msgs = Value::set(vec![msg_a, msg_b], false);
        let node = Value::fcn(
            vec![s1, s2, s3],
            vec![Value::Int(10), Value::Int(20), Value::Int(30)],
            false,
        );
        let state = Value::tuple(vec![msgs, node]);
        assert!(prepare_fast_symmetry(&state).unwrap());
        for pa in [None, Some(&swap12), Some(&cyc)] {
            let mat_a = permute_if(&state, pa).unwrap();
            for pb in [None, Some(&swap12), Some(&cyc)] {
                let mat_b = permute_if(&state, pb).unwrap();
                assert_eq!(
                    compare_under_perms(&state, pa, &state, pb)
                        .unwrap()
                        .signum(),
                    mat_a.compare_to(&mat_b).unwrap().signum()
                );
            }
            if let Some(p) = pa {
                assert_eq!(
                    fingerprint_under_perm(&state, &fp64, fp64.new_fp(), p).unwrap(),
                    mat_a.fingerprint(&fp64, fp64.new_fp()).unwrap()
                );
            }
        }
    }
}
