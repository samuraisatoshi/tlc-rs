//! A união de um conjunto de conjuntos, `UNION S`.
//!
//! Derivado de `tlc2/value/impl/UnionValue.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::sync::Arc;

use crate::enumerate::{Elements, ElementsSource};
use crate::error::{fail, VResult};
use crate::kind;
use crate::lazy::{expand, shown, LazyCache, LazySet};
use crate::set_enum::{check_room, SetEnum};
use crate::spin::lock;
use crate::value::{npe, Value};

/// O texto que o original imprime no lugar do enumerador nas mensagens de erro desta classe:
/// `this.toString()` dentro de `UnionValue.Enumerator` é o `toString` de `Object`, com o número
/// de identidade do objeto, que não se reproduz.
const ENUMERATOR_IDENTITY: &str = "tlc2.value.impl.UnionValue$Enumerator@";

/// `UnionValue`.
#[derive(Debug)]
pub struct SetUnion {
    pub set: Value,
    cache: LazyCache,
}

impl SetUnion {
    pub fn new(set: Value) -> SetUnion {
        SetUnion {
            set,
            cache: LazyCache::default(),
        }
    }

    pub fn unshared_copy(&self) -> SetUnion {
        SetUnion {
            set: self.set.unshared_copy(),
            cache: self.cache.unshared_copy(),
        }
    }
}

impl LazySet for SetUnion {
    fn cache(&self) -> &LazyCache {
        &self.cache
    }

    fn kind(&self) -> u8 {
        kind::UNIONVALUE
    }

    fn elements(&self, _me: &Value) -> VResult<Elements> {
        match self.cache.ready() {
            None => Ok(Elements::Lazy(Box::new(UnionElements::new(&self.set)?))),
            Some(set) => Ok(Value::Set(set)
                .elements()?
                .expect("um conjunto enumerado é enumerável")),
        }
    }

    fn member(&self, me: &Value, elem: &Value) -> VResult<bool> {
        if !self.set.is_enumerable() {
            return fail(format!(
                "Attempted to check if:\n {}\nis an element of the non-enumerable set:\n {}",
                shown(elem)?,
                shown(me)?
            ));
        }
        let mut elements = self.set.elements()?.expect("enumerável");
        while let Some(val) = elements.next_element()? {
            if val.member(elem)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn is_finite(&self, me: &Value) -> VResult<bool> {
        if !self.set.is_enumerable() {
            return fail(format!(
                "Attempted to check if the nonenumerable set:\n{}\nis a finite set.",
                shown(me)?
            ));
        }
        let mut elements = self.set.elements()?.expect("enumerável");
        while let Some(val) = elements.next_element()? {
            if !val.is_finite()? {
                return Ok(false);
            }
        }
        Ok(true)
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
        self.set.deep_normalize()?;
        match self.cache.mark_for_deep_normalize() {
            Some(set) => Value::Set(set).deep_normalize(),
            None => Ok(()),
        }
    }

    fn is_defined(&self) -> bool {
        self.set.is_defined()
    }

    fn print(&self, me: &Value, out: &mut String, offset: i32, swallow: bool) -> VResult<()> {
        if expand() {
            let set = self.to_set_enum(me)?;
            Value::Set(set).print(out, offset, swallow)
        } else {
            out.push_str("UNION(");
            self.set.print(out, offset, swallow)?;
            out.push(')');
            Ok(())
        }
    }

    fn except_message(&self, me: &Value, single: bool) -> VResult<String> {
        let shown = shown(me)?;
        Ok(if single {
            format!("Attempted to apply EXCEPT to the set:\n{shown}")
        } else {
            format!("Attempted to apply EXCEPT to the set:\n {shown}.")
        })
    }
}

/// `UnionValue.union(val)`: se `val` e cada elemento dele são conjuntos enumerados, a união já
/// calculada, na ordem em que os elementos estão guardados (sem normalizar) e sem repetições;
/// senão a união preguiçosa.
pub(super) fn union(val: Value) -> VResult<Value> {
    if let Value::Set(outer) = &val {
        let raw: Vec<Value> = (0..outer.raw_len()).map(|i| outer.raw_at(i)).collect();
        if raw.iter().all(|elem| matches!(elem, Value::Set(_))) {
            let result = Arc::new(SetEnum::new(Vec::new(), false));
            let result_value = Value::Set(Arc::clone(&result));
            for inner in &raw {
                let Value::Set(inner) = inner else {
                    unreachable!("conferido acima")
                };
                for j in 0..inner.raw_len() {
                    let elem = inner.raw_at(j);
                    if !result_value.member(&elem)? {
                        let len = result.raw_len();
                        check_room(len)?;
                        lock(&result.elems).push(elem);
                    }
                }
            }
            return Ok(result_value);
        }
    }
    Ok(Value::Union(Arc::new(SetUnion::new(val))))
}

/// `UnionValue.Enumerator`: os elementos de cada elemento do conjunto, um elemento depois do outro.
#[derive(Debug)]
struct UnionElements {
    outer: Elements,
    elem_set: Option<Value>,
    elem_set_enum: Option<Elements>,
}

impl UnionElements {
    fn new(set: &Value) -> VResult<UnionElements> {
        if !set.is_enumerable() {
            return fail(format!(
                "Attempted to enumerate the nonenumerable set:\n{}",
                crate::ppr(ENUMERATOR_IDENTITY)
            ));
        }
        let mut outer = set.elements()?.expect("enumerável");
        let elem_set = outer.next_element()?;
        let mut elem_set_enum = None;
        if let Some(elem) = &elem_set {
            if !elem.is_enumerable() {
                return fail(
                    "Attempted to enumerate UNION(s), but some element of s is nonenumerable.",
                );
            }
            elem_set_enum = elem.elements()?;
        }
        Ok(UnionElements {
            outer,
            elem_set,
            elem_set_enum,
        })
    }
}

impl ElementsSource for UnionElements {
    fn reset(&mut self) -> VResult<()> {
        self.outer.reset()?;
        self.elem_set = self.outer.next_element()?;
        // `((Enumerable) elemSet).elements()`: sem elemento é `NullPointerException`, e um elemento
        // que não é enumerável é `ClassCastException`
        let Some(elem) = &self.elem_set else { npe() };
        self.elem_set_enum = Some(match elem.elements()? {
            Some(elements) => elements,
            None => panic!("ClassCastException: o elemento não é enumerável"),
        });
        Ok(())
    }

    fn next_element(&mut self) -> VResult<Option<Value>> {
        if self.elem_set.is_none() {
            return Ok(None);
        }
        let current = self
            .elem_set_enum
            .as_mut()
            .expect("o elemento tem enumerador");
        if let Some(val) = current.next_element()? {
            return Ok(Some(val));
        }
        self.elem_set = self.outer.next_element()?;
        let Some(next) = &self.elem_set else {
            return Ok(None);
        };
        if !next.is_enumerable() {
            return fail(format!(
                "Attempted to enumerate the nonenumerable set:\n{}\nwhen enumerating:\n{}",
                shown(next)?,
                crate::ppr(ENUMERATOR_IDENTITY)
            ));
        }
        self.elem_set_enum = next.elements()?;
        self.next_element()
    }
}
