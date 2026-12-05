//! O conjunto de funções, `[D -> R]`.
//!
//! Derivado de `tlc2/value/impl/SetOfFcnsValue.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::sync::Arc;

use crate::enumerate::{Elements, ElementsSource};
use crate::error::{catch_throwable, fail, rethrow, VResult};
use crate::fcn_rcd::FcnRcd;
use crate::kind;
use crate::lazy::odometer::Odometer;
use crate::lazy::{expand, shown, LazyCache, LazySet, ENUM_BOUND};
use crate::shared::SharedList;
use crate::value::Value;

/// `SetOfFcnsValue`.
#[derive(Debug)]
pub struct SetOfFcns {
    pub domain: Value,
    pub range: Value,
    cache: LazyCache,
}

impl SetOfFcns {
    pub fn new(domain: Value, range: Value) -> SetOfFcns {
        SetOfFcns {
            domain,
            range,
            cache: LazyCache::default(),
        }
    }

    pub fn unshared_copy(&self) -> SetOfFcns {
        SetOfFcns {
            domain: self.domain.unshared_copy(),
            range: self.range.unshared_copy(),
            cache: self.cache.unshared_copy(),
        }
    }

    /// O número de funções, ou `None` se estoura um `int`; o laço de `size()` e do `toString`.
    fn product(&self) -> VResult<Option<i64>> {
        let dsz = self.domain.size()?;
        let rsz = i64::from(self.range.size()?);
        let mut sz: i64 = 1;
        for _ in 0..dsz {
            sz *= rsz;
            if sz < i64::from(i32::MIN) || sz > i64::from(i32::MAX) {
                return Ok(None);
            }
        }
        Ok(Some(sz))
    }
}

impl LazySet for SetOfFcns {
    fn cache(&self) -> &LazyCache {
        &self.cache
    }

    fn kind(&self) -> u8 {
        kind::SETOFFCNSVALUE
    }

    fn elements(&self, _me: &Value) -> VResult<Elements> {
        match self.cache.ready() {
            None => Ok(Elements::Lazy(Box::new(FcnsElements::new(
                &self.domain,
                &self.range,
            )?))),
            Some(set) => Ok(Value::Set(set)
                .elements()?
                .expect("um conjunto enumerado é enumerável")),
        }
    }

    fn member(&self, me: &Value, elem: &Value) -> VResult<bool> {
        let Some(Value::Fcn(fcn)) = elem.to_fcn_rcd()? else {
            if let Value::Model(model) = elem {
                return model.model_value_member(me);
            }
            return fail(format!(
                "Attempted to check if \n{}\nwhich is not a TLC function value, is in the set of functions:\n{}",
                elem.text()?,
                shown(me)?
            ));
        };
        match fcn.intv {
            None => {
                fcn.normalize()?;
                let dom_matches = match &self.domain {
                    Value::Set(dom_set) => {
                        dom_set.normalize()?;
                        let dlen = fcn.domain_len();
                        if dom_set.raw_len() != dlen {
                            false
                        } else {
                            let mut all_eq = true;
                            for i in 0..dlen {
                                if !dom_set.with_elem(i, |a| {
                                    fcn.with_domain_unlocked(i, |b| a.equals(b))
                                })? {
                                    all_eq = false;
                                    break;
                                }
                            }
                            all_eq
                        }
                    }
                    Value::Interval(intv) => {
                        let dlen = fcn.domain_len();
                        if intv.size()? != dlen as i32 {
                            false
                        } else {
                            let mut all_eq = true;
                            for i in 0..dlen {
                                let target = Value::Int(intv.low.wrapping_add(i as i32));
                                if !fcn.with_domain_unlocked(i, |b| target.equals(b))? {
                                    all_eq = false;
                                    break;
                                }
                            }
                            all_eq
                        }
                    }
                    _ => {
                        let fdom = Value::set(fcn.domain_vec(), true);
                        self.domain.equals(&fdom)?
                    }
                };
                if dom_matches {
                    for i in 0..fcn.raw_len() {
                        if !fcn.with_value(i, |val| self.range.member(val))? {
                            return Ok(false);
                        }
                    }
                    return Ok(true);
                }
            }
            Some(intv) => {
                if Value::Interval(intv).equals(&self.domain)? {
                    for i in 0..fcn.raw_len() {
                        if !fcn.with_value(i, |val| self.range.member(val))? {
                            return Ok(false);
                        }
                    }
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    fn is_finite(&self, _me: &Value) -> VResult<bool> {
        Ok(self.domain.is_finite()? && self.range.is_finite()?)
    }

    fn size(&self, me: &Value) -> VResult<i32> {
        match self.product()? {
            Some(sz) => Ok(sz as i32),
            None => fail(format!(
                "Overflow when computing the number of elements in:\n{}",
                shown(me)?
            )),
        }
    }

    fn is_normalized(&self) -> bool {
        match self.cache.ready() {
            None => self.domain.is_normalized() && self.range.is_normalized(),
            Some(set) => set.is_normalized(),
        }
    }

    fn normalize(&self) -> VResult<()> {
        match self.cache.ready() {
            None => {
                self.domain.normalize()?;
                self.range.normalize()
            }
            Some(set) => set.normalize(),
        }
    }

    fn deep_normalize(&self) -> VResult<()> {
        self.domain.deep_normalize()?;
        self.range.deep_normalize()?;
        match self.cache.mark_for_deep_normalize() {
            Some(set) => Value::Set(set).deep_normalize(),
            None => Ok(()),
        }
    }

    fn is_defined(&self) -> bool {
        self.domain.is_defined() && self.range.is_defined()
    }

    fn enumerated_is_normalized(&self) -> bool {
        self.is_normalized()
    }

    fn equals(&self, me: &Value, other: &Value) -> VResult<bool> {
        if let Value::SetOfFcns(other) = other {
            return Ok(self.domain.equals(&other.domain)? && self.range.equals(&other.range)?);
        }
        Value::Set(self.convert_and_cache(me)?).equals(other)
    }

    fn print(&self, me: &Value, out: &mut String, offset: i32, swallow: bool) -> VResult<()> {
        let mut unlazy = expand();
        if unlazy {
            match catch_throwable(|| Ok(self.product()?.is_some_and(|sz| sz < ENUM_BOUND))) {
                Ok(small) => unlazy = small,
                Err(_) if swallow => unlazy = false,
                Err(thrown) => return rethrow(thrown),
            }
        }
        if unlazy {
            let set = self.to_set_enum(me)?;
            Value::Set(set).print(out, offset, swallow)
        } else {
            out.push('[');
            self.domain.print(out, offset, swallow)?;
            out.push_str(" -> ");
            self.range.print(out, offset, swallow)?;
            out.push(']');
            Ok(())
        }
    }

    fn except_message(&self, me: &Value, _single: bool) -> VResult<String> {
        Ok(format!(
            "Attempted to apply EXCEPT to the set of functions:\n{}",
            shown(me)?
        ))
    }
}

/// `SetOfFcnsValue.Enumerator`: as funções do domínio ordenado para os elementos do contradomínio,
/// com o contradomínio da última posição do domínio variando mais depressa.
#[derive(Debug)]
struct FcnsElements {
    dom: Arc<SharedList<Value>>,
    odometer: Odometer,
}

impl FcnsElements {
    fn new(domain: &Value, range: &Value) -> VResult<FcnsElements> {
        let Some(Value::Set(dom_set)) = domain.to_set_enum()? else {
            return fail(format!(
                "Attempted to enumerate a set of the form [D -> R],but the domain D:\n{}\ncannot be enumerated.",
                shown(domain)?
            ));
        };
        dom_set.normalize()?;
        let sz = dom_set.raw_len();
        if !range.is_enumerable() {
            return fail(format!(
                "Attempted to enumerate a set of the form [D -> R],but the range R:\n{}\ncannot be enumerated.",
                shown(range)?
            ));
        }
        let mut dom = Vec::with_capacity(sz);
        let mut odometer = Odometer::new(sz);
        for i in 0..sz {
            dom.push(dom_set.raw_at(i));
            let elements = range.elements()?.expect("enumerável");
            if !odometer.attach(i, elements)? {
                break;
            }
        }
        Ok(FcnsElements {
            dom: Arc::new(SharedList::sealed(dom)),
            odometer,
        })
    }
}

impl ElementsSource for FcnsElements {
    fn reset(&mut self) -> VResult<()> {
        self.odometer.reset()
    }

    fn next_element(&mut self) -> VResult<Option<Value>> {
        if self.odometer.is_done() {
            return Ok(None);
        }
        let values = if self.odometer.len() == 0 {
            self.odometer.set_done();
            Vec::new()
        } else {
            self.odometer.advance()?
        };
        let fcn = FcnRcd::with_shared_domain(Arc::clone(&self.dom), values, true);
        Ok(Some(Value::Fcn(Arc::new(fcn))))
    }
}
