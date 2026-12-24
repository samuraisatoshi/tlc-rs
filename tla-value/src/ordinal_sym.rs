use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::enumerate::lazy_variants;
use crate::error::{fail, VResult};
use crate::fcn_rcd::FcnRcd;
use crate::fp64::Fp64;
use crate::model::ModelValue;
use crate::record::Record;
use crate::value::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Domain {
    Ints(Vec<i32>),
    Models(Vec<ModelValue>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrdinalSymmetry {
    domain: Domain,
}

enum ActiveSet {
    Ints(BTreeSet<i32>),
    Models(BTreeSet<u16>),
}

enum Mapping {
    Ints(BTreeMap<i32, i32>),
    Models(BTreeMap<u16, ModelValue>),
}

impl OrdinalSymmetry {
    pub fn from_domain(domain: &Value) -> VResult<OrdinalSymmetry> {
        let Some(mut elems) = domain.elements()? else {
            return fail("OrdinalSymmetry domain must be a finite enumerable set.");
        };
        let mut ints = Vec::new();
        let mut models = Vec::new();
        while let Some(elem) = elems.next_element()? {
            match elem {
                Value::Int(n) => ints.push(n),
                Value::Model(m) => models.push(m),
                _ => {
                    return fail(
                        "OrdinalSymmetry domain must contain only integers or only model values.",
                    );
                }
            }
        }
        if !ints.is_empty() && !models.is_empty() {
            return fail("OrdinalSymmetry domain cannot mix integers and model values.");
        }
        if !ints.is_empty() {
            ints.sort_unstable();
            ints.dedup();
            return Ok(OrdinalSymmetry {
                domain: Domain::Ints(ints),
            });
        }
        if !models.is_empty() {
            models.sort_by_key(|m| m.index);
            models.dedup_by_key(|m| m.index);
            return Ok(OrdinalSymmetry {
                domain: Domain::Models(models),
            });
        }
        fail("OrdinalSymmetry domain must not be empty.")
    }

    pub fn is_trivial(&self) -> bool {
        match &self.domain {
            Domain::Ints(v) => v.len() <= 1,
            Domain::Models(v) => v.len() <= 1,
        }
    }

    pub fn canonicalize_slots(&self, slots: &[Option<Value>]) -> VResult<Vec<Value>> {
        let mut active = match &self.domain {
            Domain::Ints(_) => ActiveSet::Ints(BTreeSet::new()),
            Domain::Models(_) => ActiveSet::Models(BTreeSet::new()),
        };
        for slot in slots {
            let val = slot.as_ref().unwrap_or(&Value::Null);
            self.collect_value(val, &mut active)?;
        }
        let mapping = self.build_mapping(active);
        let mut out = Vec::with_capacity(slots.len());
        for slot in slots {
            let val = slot.as_ref().unwrap_or(&Value::Null);
            out.push(rewrite_value(val, &mapping)?);
        }
        Ok(out)
    }

    pub fn fingerprint_slots(&self, fp64: &Fp64, slots: &[Option<Value>]) -> VResult<u64> {
        let canon = self.canonicalize_slots(slots)?;
        let mut fp = fp64.new_fp();
        for value in &canon {
            fp = value.fingerprint(fp64, fp)?;
        }
        Ok(fp)
    }

    fn build_mapping(&self, active: ActiveSet) -> Mapping {
        match (&self.domain, active) {
            (Domain::Ints(dom), ActiveSet::Ints(seen)) => {
                let mut map = BTreeMap::new();
                for (src, &dst) in seen.into_iter().zip(dom.iter()) {
                    if src != dst {
                        map.insert(src, dst);
                    }
                }
                Mapping::Ints(map)
            }
            (Domain::Models(dom), ActiveSet::Models(seen)) => {
                let mut map = BTreeMap::new();
                for (src, &dst) in seen.into_iter().zip(dom.iter()) {
                    if src != dst.index {
                        map.insert(src, dst);
                    }
                }
                Mapping::Models(map)
            }
            _ => unreachable!("active set matches domain variant"),
        }
    }

    fn collect_value(&self, value: &Value, active: &mut ActiveSet) -> VResult<()> {
        crate::source::guard(value, || self.collect_unguarded(value, active))
    }

    fn collect_unguarded(&self, value: &Value, active: &mut ActiveSet) -> VResult<()> {
        match value {
            Value::Int(n) => {
                if let (Domain::Ints(dom), ActiveSet::Ints(seen)) = (&self.domain, active) {
                    if dom.binary_search(n).is_ok() {
                        seen.insert(*n);
                    }
                }
            }
            Value::Model(m) => {
                if let (Domain::Models(dom), ActiveSet::Models(seen)) = (&self.domain, active) {
                    if dom.binary_search_by_key(&m.index, |d| d.index).is_ok() {
                        seen.insert(m.index);
                    }
                }
            }
            Value::Set(set) => {
                if set.is_normalized() {
                    let elems = unsafe { set.elems.peek_unlocked() };
                    for elem in elems {
                        self.collect_value(elem, active)?;
                    }
                } else {
                    for i in 0..set.raw_len() {
                        self.collect_value(&set.raw_at(i), active)?;
                    }
                }
            }
            Value::Tuple(tuple) => {
                for elem in &tuple.elems {
                    self.collect_value(elem, active)?;
                }
            }
            Value::Record(record) => {
                let (_, vals) = record.normalized_parts()?;
                for elem in vals {
                    self.collect_value(elem, active)?;
                }
            }
            Value::Fcn(fcn) => {
                fcn.normalize()?;
                let (dom_opt, vals) = fcn.normalized_parts()?;
                if let Some(dom) = dom_opt {
                    for elem in dom {
                        self.collect_value(elem, active)?;
                    }
                }
                for elem in vals {
                    self.collect_value(elem, active)?;
                }
            }
            lazy_variants!() => {
                if let Some(lazy) = value.lazy() {
                    let set = Value::Set(lazy.convert_and_cache(value)?);
                    self.collect_value(&set, active)?;
                }
            }
            Value::Null
            | Value::Bool(_)
            | Value::Str(_)
            | Value::Interval(_)
            | Value::Undef
            | Value::Ext(_) => {}
        }
        Ok(())
    }
}

fn rewrite_slice(items: &[Value], mapping: &Mapping) -> VResult<Option<Vec<Value>>> {
    for (i, item) in items.iter().enumerate() {
        if let Some(first_new) = rewrite_opt(item, mapping)? {
            let mut out = Vec::with_capacity(items.len());
            out.extend_from_slice(&items[..i]);
            out.push(first_new);
            for rest in &items[i + 1..] {
                out.push(rewrite_opt(rest, mapping)?.unwrap_or_else(|| rest.clone()));
            }
            return Ok(Some(out));
        }
    }
    Ok(None)
}

fn rewrite_value(value: &Value, mapping: &Mapping) -> VResult<Value> {
    Ok(rewrite_opt(value, mapping)?.unwrap_or_else(|| value.clone()))
}

fn rewrite_opt(value: &Value, mapping: &Mapping) -> VResult<Option<Value>> {
    if match mapping {
        Mapping::Ints(m) => m.is_empty(),
        Mapping::Models(m) => m.is_empty(),
    } {
        return Ok(None);
    }
    crate::source::guard(value, || rewrite_unguarded(value, mapping))
}

fn rewrite_unguarded(value: &Value, mapping: &Mapping) -> VResult<Option<Value>> {
    match value {
        Value::Int(n) => {
            if let Mapping::Ints(m) = mapping {
                return Ok(m.get(n).copied().map(Value::Int));
            }
            Ok(None)
        }
        Value::Model(mv) => {
            if let Mapping::Models(m) = mapping {
                return Ok(m.get(&mv.index).copied().map(Value::Model));
            }
            Ok(None)
        }
        Value::Set(set) => {
            if set.is_normalized() {
                let elems = unsafe { set.elems.peek_unlocked() };
                return Ok(rewrite_slice(elems, mapping)?.map(|vals| Value::set(vals, false)));
            }
            let len = set.raw_len();
            for i in 0..len {
                let elem = set.raw_at(i);
                if let Some(first_new) = rewrite_opt(&elem, mapping)? {
                    let mut vals = Vec::with_capacity(len);
                    for prev in 0..i {
                        vals.push(set.raw_at(prev));
                    }
                    vals.push(first_new);
                    for rest_idx in (i + 1)..len {
                        let rest = set.raw_at(rest_idx);
                        vals.push(rewrite_opt(&rest, mapping)?.unwrap_or(rest));
                    }
                    return Ok(Some(Value::set(vals, false)));
                }
            }
            Ok(None)
        }
        Value::Tuple(tuple) => Ok(rewrite_slice(&tuple.elems, mapping)?.map(Value::tuple)),
        Value::Record(record) => {
            let (_, vals) = record.normalized_parts()?;
            Ok(rewrite_slice(vals, mapping)?.map(|new_vals| {
                Value::Record(Arc::new(Record::with_shared_names(
                    record.names_for_copy(),
                    new_vals,
                    true,
                )))
            }))
        }
        Value::Fcn(fcn) => {
            fcn.normalize()?;
            if !fcn.has_domain_list() {
                return Ok(None);
            }
            let (dom_opt, vals) = fcn.normalized_parts()?;
            let vals_changed = rewrite_slice(vals, mapping)?;
            match fcn.intv {
                None => {
                    let dom = dom_opt.expect("function without interval has domain");
                    let dom_changed = rewrite_slice(dom, mapping)?;
                    match (dom_changed, vals_changed) {
                        (Some(d), Some(v)) => Ok(Some(Value::fcn(d, v, false))),
                        (Some(d), None) => Ok(Some(Value::fcn(d, vals.to_vec(), false))),
                        (None, Some(v)) => Ok(Some(Value::Fcn(Arc::new(
                            FcnRcd::with_shared_domain(fcn.domain_for_copy(), v, true),
                        )))),
                        (None, None) => Ok(None),
                    }
                }
                Some(intv) => {
                    Ok(vals_changed.map(|v| Value::Fcn(Arc::new(FcnRcd::from_interval(intv, v)))))
                }
            }
        }
        lazy_variants!() => {
            if let Some(lazy) = value.lazy() {
                let set = Value::Set(lazy.convert_and_cache(value)?);
                let rewritten = rewrite_value(&set, mapping)?;
                return Ok((!rewritten.same_object(&set)).then_some(rewritten));
            }
            Ok(None)
        }
        Value::Null
        | Value::Bool(_)
        | Value::Str(_)
        | Value::Interval(_)
        | Value::Undef
        | Value::Ext(_) => Ok(None),
    }
}

#[cfg(test)]
#[path = "ordinal_sym_tests.rs"]
mod tests;
