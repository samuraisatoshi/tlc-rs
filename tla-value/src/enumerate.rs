//! A enumeração dos elementos de um conjunto (`Enumerable.elements()` e `ValueEnumeration`): conjuntos enumerados, intervalos e os conjuntos preguiçosos.
//!
//! Derivado de `tlc2/value/impl/SetEnumValue.java, IntervalValue.java (Enumerator) e Enumerable.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::sync::Arc;

use crate::error::VResult;
use crate::set_enum::{check_room_in, SetEnum};
use crate::value::Value;

/// Um enumerador de um conjunto preguiçoso (cada classe do original tem o seu).
pub trait ElementsSource: std::fmt::Debug {
    /// `reset()`.
    fn reset(&mut self) -> VResult<()>;
    /// `nextElement()`: `None` no fim.
    fn next_element(&mut self) -> VResult<Option<Value>>;
}

/// `ValueEnumeration`: devolve os elementos de um conjunto, um a um, até acabar.
#[derive(Debug)]
pub enum Elements {
    Set { set: Arc<SetEnum>, index: usize },
    Interval { low: i32, next: i32, high: i32 },
    Lazy(Box<dyn ElementsSource>),
}

/// O padrão de um valor que é um conjunto preguiçoso de `tlc2.value.impl`.
macro_rules! lazy_variants {
    () => {
        $crate::value::Value::Cup(_)
            | $crate::value::Value::Cap(_)
            | $crate::value::Value::Diff(_)
            | $crate::value::Value::Union(_)
            | $crate::value::Value::Subset(_)
            | $crate::value::Value::SetOfFcns(_)
            | $crate::value::Value::SetOfRcds(_)
            | $crate::value::Value::SetOfTuples(_)
    };
}
pub(crate) use lazy_variants;

impl Value {
    /// `v instanceof Enumerable`.
    pub fn is_enumerable(&self) -> bool {
        match self {
            Value::Set(_) | Value::Interval(_) | lazy_variants!() => true,
            Value::Ext(ext) => ext.is_enumerable(),
            Value::Bool(_)
            | Value::Int(_)
            | Value::Str(_)
            | Value::Model(_)
            | Value::Undef
            | Value::Tuple(_)
            | Value::Record(_)
            | Value::Fcn(_)
            | Value::Null => false,
        }
    }

    /// `elements()` de um conjunto enumerado (que normaliza antes), de um intervalo ou de um
    /// conjunto preguiçoso; `None` se o valor não é enumerável (no original, o
    /// `ClassCastException` do `(Enumerable)`).
    pub fn elements(&self) -> VResult<Option<Elements>> {
        crate::source::guard(self, || self.elements_unguarded())
    }

    /// `elements` sem o embrulho da exceção (`source::guard`).
    fn elements_unguarded(&self) -> VResult<Option<Elements>> {
        match self {
            Value::Set(set) => {
                set.normalize()?;
                Ok(Some(Elements::Set {
                    set: Arc::clone(set),
                    index: 0,
                }))
            }
            Value::Interval(interval) => Ok(Some(Elements::Interval {
                low: interval.low,
                next: interval.low,
                high: interval.high,
            })),
            lazy_variants!() => {
                let lazy = self.lazy().expect("um conjunto preguiçoso");
                Ok(Some(lazy.elements(self)?))
            }
            Value::Ext(ext) => ext.elements(self),
            Value::Bool(_)
            | Value::Int(_)
            | Value::Str(_)
            | Value::Model(_)
            | Value::Undef
            | Value::Tuple(_)
            | Value::Record(_)
            | Value::Fcn(_) => Ok(None),
            Value::Null => crate::value::npe(),
        }
    }

    /// `elements(Ordering)`: com `NORMALIZED`, o que não é um conjunto enumerado nem um conjunto
    /// de partes vira conjunto enumerado, normaliza e então enumera; com `UNDEFINED`, é `elements()`.
    /// `None` se o valor não é enumerável.
    pub fn elements_ordered(&self, normalized: bool) -> VResult<Option<Elements>> {
        if matches!(self, Value::Subset(_)) {
            // `SubsetValue` sobrescreve: a sua enumeração já sai normalizada, qualquer que seja a ordem pedida
            return self.elements();
        }
        match self {
            Value::Set(_) | Value::Interval(_) | lazy_variants!() if normalized => {
                // `EnumerableValue.elements(NORMALIZED)`: o conjunto enumerado, normalizado
                let enumerated = self
                    .to_set_enum()?
                    .expect("um conjunto enumerável vira conjunto enumerado");
                enumerated.normalize()?;
                enumerated.elements()
            }
            _ => self.elements(),
        }
    }
}

impl Elements {
    /// `reset()`.
    pub fn reset(&mut self) -> VResult<()> {
        match self {
            Elements::Set { index, .. } => *index = 0,
            Elements::Interval { low, next, .. } => *next = *low,
            Elements::Lazy(source) => return source.reset(),
        }
        Ok(())
    }

    /// `nextElement()`: `None` no fim. Um elemento nulo (um conjunto de `null`, que um `EXCEPT` de
    /// tupla fora do domínio pode deixar) acaba a enumeração, porque no original o `null` é o
    /// sinal de fim.
    pub fn next_element(&mut self) -> VResult<Option<Value>> {
        match self {
            Elements::Set { set, index } => {
                if *index < set.raw_len() {
                    let element = set.raw_at(*index);
                    *index += 1;
                    Ok(Some(element).filter(|value| !matches!(value, Value::Null)))
                } else {
                    Ok(None)
                }
            }
            Elements::Interval { next, high, .. } => {
                if *next <= *high {
                    let element = Value::Int(*next);
                    *next = next.wrapping_add(1);
                    Ok(Some(element))
                } else {
                    Ok(None)
                }
            }
            Elements::Lazy(source) => source.next_element(),
        }
    }

    /// `all()`: os elementos que restam, no vetor que o original usa (que tem o limite de
    /// elementos de um conjunto).
    pub fn collect_all(&mut self, capacity: usize) -> VResult<Vec<Value>> {
        let mut values = Vec::new();
        while let Some(element) = self.next_element()? {
            check_room_in(values.len(), capacity)?;
            values.push(element);
        }
        Ok(values)
    }
}
