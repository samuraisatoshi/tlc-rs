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

impl Value {
    /// `permute(perm)`: o próprio valor se nada muda de lugar (o mesmo objeto), senão um valor
    /// novo.
    pub fn permute(&self, perm: &MVPerm) -> VResult<Value> {
        crate::source::guard(self, || self.permute_unguarded(perm))
    }

    /// `permute` sem o embrulho da exceção (`source::guard`).
    fn permute_unguarded(&self, perm: &MVPerm) -> VResult<Value> {
        match self {
            Value::Null => npe(),
            Value::Bool(_) | Value::Int(_) | Value::Str(_) | Value::Interval(_) => Ok(self.clone()),
            Value::Model(model) => Ok(match perm.get(model) {
                Some(target) => Value::Model(target),
                None => self.clone(),
            }),
            Value::Undef => fail(format!(
                "TLC has found a state in which the value of a variable contains {}",
                self.ppr()?
            )),
            Value::Set(set) => {
                let len = set.raw_len();
                let mut vals = Vec::with_capacity(len);
                let mut changed = false;
                for i in 0..len {
                    let elem = set.raw_at(i);
                    let permuted = elem.permute(perm)?;
                    changed = changed || !permuted.same_object(&elem);
                    vals.push(permuted);
                }
                Ok(if changed {
                    Value::set(vals, false)
                } else {
                    self.clone()
                })
            }
            Value::Tuple(tuple) => {
                let mut vals = Vec::with_capacity(tuple.elems.len());
                let mut changed = false;
                for elem in &tuple.elems {
                    let permuted = elem.permute(perm)?;
                    changed = changed || !permuted.same_object(elem);
                    vals.push(permuted);
                }
                Ok(if changed {
                    Value::tuple(vals)
                } else {
                    self.clone()
                })
            }
            Value::Record(record) => {
                record.normalize()?;
                let len = record.len();
                let mut vals = Vec::with_capacity(len);
                let mut changed = false;
                for i in 0..len {
                    let value = record.value_at(i);
                    let permuted = value.permute(perm)?;
                    changed = changed || !permuted.same_object(&value);
                    vals.push(permuted);
                }
                Ok(if changed {
                    Value::Record(Arc::new(Record::with_shared_names(
                        record.share_names(),
                        vals,
                        true,
                    )))
                } else {
                    self.clone()
                })
            }
            Value::Fcn(fcn) => {
                fcn.normalize()?;
                // `this.domain.length`: um domínio em intervalo guarda `domain` nulo (o original
                // lança `NullPointerException` ao permutar uma função assim).
                if !fcn.has_domain_list() {
                    panic!("NullPointerException: Cannot read the array length because \"this.domain\" is null");
                }
                let flen = fcn.raw_len();
                let mut vals = Vec::with_capacity(flen);
                let mut vchanged = false;
                for i in 0..flen {
                    let value = fcn.value_at(i);
                    let permuted = value.permute(perm)?;
                    vchanged = vchanged || !permuted.same_object(&value);
                    vals.push(permuted);
                }
                match fcn.intv {
                    None => {
                        let mut dom = Vec::with_capacity(flen);
                        let mut dchanged = false;
                        for i in 0..flen {
                            let key = fcn.domain_at(i);
                            let permuted = key.permute(perm)?;
                            dchanged = dchanged || !permuted.same_object(&key);
                            dom.push(permuted);
                        }
                        if dchanged {
                            Ok(Value::fcn(dom, vals, false))
                        } else if vchanged {
                            let domain = fcn.share_domain();
                            Ok(Value::Fcn(Arc::new(FcnRcd::with_shared_domain(
                                domain, vals, true,
                            ))))
                        } else {
                            Ok(self.clone())
                        }
                    }
                    Some(intv) => {
                        if vchanged {
                            Ok(Value::Fcn(Arc::new(FcnRcd::from_interval(intv, vals))))
                        } else {
                            Ok(self.clone())
                        }
                    }
                }
            }
            lazy_variants!() => {
                let lazy = self.lazy().expect("um conjunto preguiçoso");
                Value::Set(lazy.convert_and_cache(self)?).permute(perm)
            }
            Value::Ext(ext) => ext.permute(self, perm),
        }
    }
}
