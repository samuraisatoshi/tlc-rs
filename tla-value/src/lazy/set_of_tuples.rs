//! O produto cartesiano, `S \X T`.
//!
//! Derivado de `tlc2/value/impl/SetOfTuplesValue.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::enumerate::{Elements, ElementsSource};
use crate::error::{catch_throwable, fail, rethrow, VResult};
use crate::kind;
use crate::lazy::odometer::Odometer;
use crate::lazy::{expand, shown, LazyCache, LazySet, ENUM_BOUND};
use crate::value::Value;

/// `SetOfTuplesValue`.
#[derive(Debug)]
pub struct SetOfTuples {
    pub sets: Vec<Value>,
    cache: LazyCache,
}

impl SetOfTuples {
    pub fn new(sets: Vec<Value>) -> SetOfTuples {
        SetOfTuples {
            sets,
            cache: LazyCache::default(),
        }
    }

    pub fn unshared_copy(&self) -> SetOfTuples {
        SetOfTuples {
            sets: self.sets.iter().map(Value::unshared_copy).collect(),
            cache: self.cache.unshared_copy(),
        }
    }

    /// O produto dos tamanhos dos conjuntos, ou `None` se estoura um `int`.
    fn product(&self) -> VResult<Option<i64>> {
        let mut sz: i64 = 1;
        for set in &self.sets {
            sz *= i64::from(set.size()?);
            if sz < i64::from(i32::MIN) || sz > i64::from(i32::MAX) {
                return Ok(None);
            }
        }
        Ok(Some(sz))
    }
}

impl LazySet for SetOfTuples {
    fn cache(&self) -> &LazyCache {
        &self.cache
    }

    fn kind(&self) -> u8 {
        kind::SETOFTUPLESVALUE
    }

    fn elements(&self, _me: &Value) -> VResult<Elements> {
        match self.cache.ready() {
            None => Ok(Elements::Lazy(Box::new(TuplesElements::new(&self.sets)?))),
            Some(set) => Ok(Value::Set(set)
                .elements()?
                .expect("um conjunto enumerado é enumerável")),
        }
    }

    fn member(&self, me: &Value, elem: &Value) -> VResult<bool> {
        let Some(Value::Tuple(tuple)) = elem.to_tuple()? else {
            let Some(Value::Fcn(fcn)) = elem.to_fcn_rcd()? else {
                if let Value::Model(model) = elem {
                    return model.model_value_member(me);
                }
                return fail(format!(
                    "Attempted to check if non-tuple\n{}\nis in the set of tuples:\n{}",
                    shown(elem)?,
                    shown(me)?
                ));
            };
            if fcn.intv.is_some() {
                return Ok(false);
            }
            for i in 0..fcn.domain_len() {
                if !matches!(fcn.domain_at(i), Value::Int(_)) {
                    return fail(format!(
                        "Attempted to check if non-tuple\n{}\nis in the set of tuples:\n{}",
                        shown(elem)?,
                        shown(me)?
                    ));
                }
            }
            return Ok(false);
        };
        if tuple.elems.len() == self.sets.len() {
            for (set, elem) in self.sets.iter().zip(&tuple.elems) {
                if !set.member(elem)? {
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        Ok(false)
    }

    fn is_finite(&self, _me: &Value) -> VResult<bool> {
        for set in &self.sets {
            if !set.is_finite()? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn size(&self, me: &Value) -> VResult<i32> {
        match self.product()? {
            Some(sz) => Ok(sz as i32),
            None => fail(format!(
                "Overflow when computing the number of elements in {}",
                shown(me)?
            )),
        }
    }

    fn is_normalized(&self) -> bool {
        match self.cache.ready() {
            None => self.sets.iter().all(Value::is_normalized),
            Some(set) => set.is_normalized(),
        }
    }

    fn normalize(&self) -> VResult<()> {
        match self.cache.ready() {
            None => {
                for set in &self.sets {
                    set.normalize()?;
                }
                Ok(())
            }
            Some(set) => set.normalize(),
        }
    }

    fn deep_normalize(&self) -> VResult<()> {
        for set in &self.sets {
            set.deep_normalize()?;
        }
        match self.cache.mark_for_deep_normalize() {
            Some(set) => Value::Set(set).deep_normalize(),
            None => Ok(()),
        }
    }

    fn is_defined(&self) -> bool {
        let mut defined = true;
        for set in &self.sets {
            defined = defined && set.is_defined();
        }
        defined
    }

    fn enumerated_is_normalized(&self) -> bool {
        self.is_normalized()
    }

    fn equals(&self, me: &Value, other: &Value) -> VResult<bool> {
        if let Value::SetOfTuples(other_set) = other {
            let empty = me.is_empty()?;
            if empty {
                return other.is_empty();
            }
            if other.is_empty()? {
                return Ok(empty);
            }
            if self.sets.len() != other_set.sets.len() {
                return Ok(false);
            }
            for (set, other_set) in self.sets.iter().zip(&other_set.sets) {
                if !set.equals(other_set)? {
                    return Ok(false);
                }
            }
            return Ok(true);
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
            return Value::Set(set).print(out, offset, swallow);
        }
        if !self.sets.is_empty() {
            out.push('(');
            self.sets[0].print(out, offset, swallow)?;
        }
        for set in self.sets.iter().skip(1) {
            out.push_str(" \\X ");
            set.print(out, offset, swallow)?;
        }
        if !self.sets.is_empty() {
            out.push(')');
        }
        Ok(())
    }

    fn except_message(&self, me: &Value, _single: bool) -> VResult<String> {
        Ok(format!(
            "Attempted to apply EXCEPT construct to the set of tuples:\n{}",
            shown(me)?
        ))
    }
}

/// `SetOfTuplesValue.Enumerator`: as tuplas do produto dos conjuntos, com o último conjunto
/// variando mais depressa. Um produto de zero conjuntos não termina nunca.
#[derive(Debug)]
struct TuplesElements {
    odometer: Odometer,
}

impl TuplesElements {
    fn new(sets: &[Value]) -> VResult<TuplesElements> {
        let mut odometer = Odometer::new(sets.len());
        for (i, set) in sets.iter().enumerate() {
            if !set.is_enumerable() {
                return fail(format!(
                    "Attempted to enumerate a set of the form s1 \\X s2 ... \\X sn,\nbut can't enumerate s{}:\n{}",
                    i,
                    shown(set)?
                ));
            }
            let elements = set.elements()?.expect("enumerável");
            if !odometer.attach(i, elements)? {
                break;
            }
        }
        Ok(TuplesElements { odometer })
    }
}

impl ElementsSource for TuplesElements {
    fn reset(&mut self) -> VResult<()> {
        self.odometer.reset()
    }

    fn next_element(&mut self) -> VResult<Option<Value>> {
        if self.odometer.is_done() {
            return Ok(None);
        }
        let elems = self.odometer.advance()?;
        Ok(Some(Value::tuple(elems)))
    }
}
