//! A união de dois conjuntos, `S \cup T`.
//!
//! Derivado de `tlc2/value/impl/SetCupValue.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::enumerate::{Elements, ElementsSource};
use crate::error::{catch_throwable, fail, rethrow, VResult};
use crate::kind;
use crate::lazy::{expand, shown, LazyCache, LazySet};
use crate::value::Value;

/// `SetCupValue`.
#[derive(Debug)]
pub struct SetCup {
    pub set1: Value,
    pub set2: Value,
    cache: LazyCache,
}

impl SetCup {
    pub fn new(set1: Value, set2: Value) -> SetCup {
        SetCup {
            set1,
            set2,
            cache: LazyCache::default(),
        }
    }

    pub fn unshared_copy(&self) -> SetCup {
        SetCup {
            set1: self.set1.unshared_copy(),
            set2: self.set2.unshared_copy(),
            cache: self.cache.unshared_copy(),
        }
    }
}

impl LazySet for SetCup {
    fn cache(&self) -> &LazyCache {
        &self.cache
    }

    fn kind(&self) -> u8 {
        kind::SETCUPVALUE
    }

    fn elements(&self, _me: &Value) -> VResult<Elements> {
        match self.cache.ready() {
            None => Ok(Elements::Lazy(Box::new(CupElements::new(
                &self.set1, &self.set2,
            )?))),
            Some(set) => Ok(Value::Set(set)
                .elements()?
                .expect("um conjunto enumerado é enumerável")),
        }
    }

    fn member(&self, _me: &Value, elem: &Value) -> VResult<bool> {
        Ok(self.set1.member(elem)? || self.set2.member(elem)?)
    }

    fn is_finite(&self, _me: &Value) -> VResult<bool> {
        Ok(self.set1.is_finite()? && self.set2.is_finite()?)
    }

    fn size(&self, me: &Value) -> VResult<i32> {
        Value::Set(self.convert_and_cache(me)?).size()
    }

    fn is_normalized(&self) -> bool {
        self.cache.ready().is_some_and(|set| set.is_normalized())
    }

    fn normalize(&self) -> VResult<()> {
        match self.cache.ready() {
            Some(set) => set.normalize(),
            None => Ok(()),
        }
    }

    fn deep_normalize(&self) -> VResult<()> {
        self.set1.deep_normalize()?;
        self.set2.deep_normalize()?;
        match self.cache.mark_for_deep_normalize() {
            Some(set) => Value::Set(set).deep_normalize(),
            None => Ok(()),
        }
    }

    fn is_defined(&self) -> bool {
        self.set1.is_defined() && self.set2.is_defined()
    }

    fn print(&self, me: &Value, out: &mut String, offset: i32, swallow: bool) -> VResult<()> {
        if expand() {
            let attempt = catch_throwable(|| {
                let set = self.to_set_enum(me)?;
                Value::Set(set).print(out, offset, swallow)
            });
            match attempt {
                Ok(()) => return Ok(()),
                Err(thrown) if !swallow => return rethrow(thrown),
                Err(_) => {}
            }
        }
        self.set1.print(out, offset, swallow)?;
        out.push_str(" \\cup ");
        self.set2.print(out, offset, swallow)
    }

    fn except_message(&self, me: &Value, _single: bool) -> VResult<String> {
        Ok(format!(
            "Attempted to apply EXCEPT to the set {}.",
            shown(me)?
        ))
    }
}

/// `SetCupValue.Enumerator`: os elementos do primeiro conjunto e depois os do segundo.
#[derive(Debug)]
struct CupElements {
    enum1: Elements,
    enum2: Elements,
}

impl CupElements {
    fn new(set1: &Value, set2: &Value) -> VResult<CupElements> {
        if set1.is_enumerable() && set2.is_enumerable() {
            let enum1 = set1.elements()?.expect("enumerável");
            let enum2 = set2.elements()?.expect("enumerável");
            return Ok(CupElements { enum1, enum2 });
        }
        fail(format!(
            "Attempted to enumerate S \\cup T when S:\n{}\nand T:\n{}\nare not both enumerable",
            shown(set1)?,
            shown(set2)?
        ))
    }
}

impl ElementsSource for CupElements {
    fn reset(&mut self) -> VResult<()> {
        self.enum1.reset()?;
        self.enum2.reset()
    }

    fn next_element(&mut self) -> VResult<Option<Value>> {
        match self.enum1.next_element()? {
            Some(elem) => Ok(Some(elem)),
            None => self.enum2.next_element(),
        }
    }
}
