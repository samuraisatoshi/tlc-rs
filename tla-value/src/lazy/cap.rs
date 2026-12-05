//! A interseção de dois conjuntos, `S \cap T`.
//!
//! Derivado de `tlc2/value/impl/SetCapValue.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::enumerate::{Elements, ElementsSource};
use crate::error::{catch_throwable, fail, rethrow, VResult};
use crate::kind;
use crate::lazy::{expand, shown, LazyCache, LazySet};
use crate::value::Value;

/// `SetCapValue`.
#[derive(Debug)]
pub struct SetCap {
    pub set1: Value,
    pub set2: Value,
    cache: LazyCache,
}

impl SetCap {
    pub fn new(set1: Value, set2: Value) -> SetCap {
        SetCap {
            set1,
            set2,
            cache: LazyCache::default(),
        }
    }

    pub fn unshared_copy(&self) -> SetCap {
        SetCap {
            set1: self.set1.unshared_copy(),
            set2: self.set2.unshared_copy(),
            cache: self.cache.unshared_copy(),
        }
    }
}

impl LazySet for SetCap {
    fn cache(&self) -> &LazyCache {
        &self.cache
    }

    fn kind(&self) -> u8 {
        kind::SETCAPVALUE
    }

    fn elements(&self, _me: &Value) -> VResult<Elements> {
        match self.cache.ready() {
            None => Ok(Elements::Lazy(Box::new(CapElements::new(
                &self.set1, &self.set2,
            )?))),
            Some(set) => Ok(Value::Set(set)
                .elements()?
                .expect("um conjunto enumerado é enumerável")),
        }
    }

    fn member(&self, _me: &Value, elem: &Value) -> VResult<bool> {
        Ok(self.set1.member(elem)? && self.set2.member(elem)?)
    }

    fn is_finite(&self, me: &Value) -> VResult<bool> {
        if !self.set1.is_finite()? && !self.set2.is_finite()? {
            return fail(format!(
                "Attempted to check if the set {}is finite.",
                shown(me)?
            ));
        }
        Ok(true)
    }

    fn size(&self, me: &Value) -> VResult<i32> {
        Value::Set(self.convert_and_cache(me)?).size()
    }

    fn is_normalized(&self) -> bool {
        match self.cache.ready() {
            None => self.set1.is_normalized() && self.set2.is_normalized(),
            Some(set) => set.is_normalized(),
        }
    }

    fn normalize(&self) -> VResult<()> {
        match self.cache.ready() {
            None => {
                self.set1.normalize()?;
                self.set2.normalize()
            }
            Some(set) => set.normalize(),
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

    /// O conjunto convertido é normalizado se os dois conjuntos estão (a marca é lida depois de
    /// enumerar, e a enumeração normaliza os conjuntos enumerados).
    fn enumerated_is_normalized(&self) -> bool {
        self.is_normalized()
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
        out.push_str(" \\cap ");
        self.set2.print(out, offset, swallow)
    }

    fn except_message(&self, me: &Value, _single: bool) -> VResult<String> {
        Ok(format!(
            "Attempted to apply EXCEPT to the set {}.",
            shown(me)?
        ))
    }
}

/// `SetCapValue.Enumerator`: os elementos do conjunto enumerável (o primeiro, se os dois são) que
/// pertencem ao outro.
#[derive(Debug)]
struct CapElements {
    enum1: Elements,
    other: Value,
}

impl CapElements {
    fn new(set1: &Value, set2: &Value) -> VResult<CapElements> {
        if set1.is_enumerable() {
            return Ok(CapElements {
                enum1: set1.elements()?.expect("enumerável"),
                other: set2.clone(),
            });
        }
        if set2.is_enumerable() {
            return Ok(CapElements {
                enum1: set2.elements()?.expect("enumerável"),
                other: set1.clone(),
            });
        }
        fail(format!(
            "Attempted to enumerate S \\cap T when neither S:\n{}\nnor T:\n{}\nis enumerable",
            shown(set1)?,
            shown(set2)?
        ))
    }
}

impl ElementsSource for CapElements {
    fn reset(&mut self) -> VResult<()> {
        self.enum1.reset()
    }

    fn next_element(&mut self) -> VResult<Option<Value>> {
        let mut elem = self.enum1.next_element()?;
        while let Some(candidate) = elem {
            if self.other.member(&candidate)? {
                return Ok(Some(candidate));
            }
            elem = self.enum1.next_element()?;
        }
        Ok(None)
    }
}
