//! O valor permutado por uma permutação de valores de modelo (`permute(perm)` de cada tipo de valor), que a simetria usa para escolher o representante de um estado.
//!
//! Derivado de `tlc2/value/impl/*Value.java (permute)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::sync::Arc;

use crate::enumerate::lazy_variants;
use crate::error::{fail, VResult};
use crate::fcn_rcd::FcnRcd;
use crate::perm::MVPerm;
use crate::record::Record;
use crate::value::{npe, Value};

#[inline]
fn permute_slice(items: &[Value], perm: &MVPerm) -> VResult<Option<Vec<Value>>> {
    for (i, elem) in items.iter().enumerate() {
        if let Some(first_new) = elem.permute_opt(perm)? {
            let mut vals = Vec::with_capacity(items.len());
            vals.extend_from_slice(&items[..i]);
            vals.push(first_new);
            for rest in &items[i + 1..] {
                match rest.permute_opt(perm)? {
                    Some(v) => vals.push(v),
                    None => vals.push(rest.clone()),
                }
            }
            return Ok(Some(vals));
        }
    }
    Ok(None)
}

impl Value {
    /// `permute(perm)`: o próprio valor se nada muda de lugar (o mesmo objeto), senão um valor
    /// novo.
    pub fn permute(&self, perm: &MVPerm) -> VResult<Value> {
        Ok(self.permute_opt(perm)?.unwrap_or_else(|| self.clone()))
    }

    pub fn permute_opt(&self, perm: &MVPerm) -> VResult<Option<Value>> {
        crate::source::guard(self, || self.permute_opt_unguarded(perm))
    }

    fn permute_opt_unguarded(&self, perm: &MVPerm) -> VResult<Option<Value>> {
        match self {
            Value::Null => npe(),
            Value::Bool(_) | Value::Int(_) | Value::Str(_) | Value::Interval(_) => Ok(None),
            Value::Model(model) => Ok(perm.get(model).map(Value::Model)),
            Value::Undef => fail(format!(
                "TLC has found a state in which the value of a variable contains {}",
                self.ppr()?
            )),
            Value::Set(set) => {
                if set.is_normalized() {
                    let elems = unsafe { set.elems.peek_unlocked() };
                    return Ok(permute_slice(elems, perm)?.map(|vals| Value::set(vals, false)));
                }
                let len = set.raw_len();
                for i in 0..len {
                    let elem = set.raw_at(i);
                    if let Some(first_new) = elem.permute_opt(perm)? {
                        let mut vals = Vec::with_capacity(len);
                        for prev in 0..i {
                            vals.push(set.raw_at(prev));
                        }
                        vals.push(first_new);
                        for rest_idx in (i + 1)..len {
                            let rest = set.raw_at(rest_idx);
                            match rest.permute_opt(perm)? {
                                Some(v) => vals.push(v),
                                None => vals.push(rest),
                            }
                        }
                        return Ok(Some(Value::set(vals, false)));
                    }
                }
                Ok(None)
            }
            Value::Tuple(tuple) => Ok(permute_slice(&tuple.elems, perm)?.map(Value::tuple)),
            Value::Record(record) => {
                let (_, values) = record.normalized_parts()?;
                Ok(permute_slice(values, perm)?.map(|vals| {
                    Value::Record(Arc::new(Record::with_shared_names(
                        record.names_for_copy(),
                        vals,
                        true,
                    )))
                }))
            }
            Value::Fcn(fcn) => {
                fcn.normalize()?;
                // `this.domain.length`: um domínio em intervalo guarda `domain` nulo (o original
                // lança `NullPointerException` ao permutar uma função assim).
                if !fcn.has_domain_list() {
                    panic!("NullPointerException: Cannot read the array length because \"this.domain\" is null");
                }
                let (dom_opt_slice, val_slice) = fcn.normalized_parts()?;
                let vals_changed = permute_slice(val_slice, perm)?;
                match fcn.intv {
                    None => {
                        let dom_slice = dom_opt_slice.expect("função sem intervalo tem domínio");
                        let dom_changed = permute_slice(dom_slice, perm)?;
                        match (dom_changed, vals_changed) {
                            (Some(dom), Some(vals)) => Ok(Some(Value::fcn(dom, vals, false))),
                            (Some(dom), None) => {
                                Ok(Some(Value::fcn(dom, val_slice.to_vec(), false)))
                            }
                            (None, Some(vals)) => Ok(Some(Value::Fcn(Arc::new(
                                FcnRcd::with_shared_domain(fcn.domain_for_copy(), vals, true),
                            )))),
                            (None, None) => Ok(None),
                        }
                    }
                    Some(intv) => Ok(vals_changed
                        .map(|vals| Value::Fcn(Arc::new(FcnRcd::from_interval(intv, vals))))),
                }
            }
            lazy_variants!() => {
                let lazy = self.lazy().expect("um conjunto preguiçoso");
                let res = Value::Set(lazy.convert_and_cache(self)?).permute(perm)?;
                Ok((!res.same_object(self)).then_some(res))
            }
            Value::Ext(ext) => {
                let res = ext.permute(self, perm)?;
                Ok((!res.same_object(self)).then_some(res))
            }
        }
    }
}
