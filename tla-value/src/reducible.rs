//! Os conjuntos que se reduzem na hora, sem ficar preguiçosos: união, interseção e diferença de um conjunto enumerado ou de um intervalo com outro conjunto (`Reducible`).
//!
//! Derivado de `tlc2/value/impl/SetEnumValue.java e IntervalValue.java (diff, cap e cup)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::error::VResult;
use crate::set_enum::check_room;
use crate::value::{npe, Value};

impl Value {
    /// `v instanceof Reducible`: conjunto enumerado ou intervalo.
    pub fn is_reducible(&self) -> bool {
        matches!(self, Value::Set(_) | Value::Interval(_))
    }

    /// Percorre os elementos na ordem em que o `Reducible` os guarda, sem normalizar e sem alocar
    /// um vetor intermediário.
    fn for_each_reducible(&self, mut visit: impl FnMut(Value) -> VResult<()>) -> VResult<()> {
        match self {
            Value::Set(set) => {
                let len = set.raw_len();
                for i in 0..len {
                    visit(set.raw_at(i))?;
                }
                Ok(())
            }
            Value::Interval(interval) => {
                for i in i64::from(interval.low)..=i64::from(interval.high) {
                    visit(Value::Int(i as i32))?;
                }
                Ok(())
            }
            _ => unreachable!("conferido por is_reducible"),
        }
    }

    /// `Reducible.diff(val)`: os elementos que não estão em `val`.
    pub fn reducible_diff(&self, val: &Value) -> VResult<Value> {
        crate::source::guard(self, || self.reducible_diff_unguarded(val))
    }

    /// `reducible_diff` sem o embrulho da exceção (`source::guard`).
    fn reducible_diff_unguarded(&self, val: &Value) -> VResult<Value> {
        self.filter_into_set(val, false)
    }

    /// `Reducible.cap(val)`: os elementos que estão em `val`.
    pub fn reducible_cap(&self, val: &Value) -> VResult<Value> {
        crate::source::guard(self, || self.reducible_cap_unguarded(val))
    }

    /// `reducible_cap` sem o embrulho da exceção (`source::guard`).
    fn reducible_cap_unguarded(&self, val: &Value) -> VResult<Value> {
        self.filter_into_set(val, true)
    }

    /// O corpo comum de `diff` e `cap`: o conjunto enumerado dos elementos cuja pertinência em
    /// `val` é `keep_members`. Um intervalo dá um conjunto normalizado; um conjunto enumerado
    /// herda a marca que tem depois do laço.
    fn filter_into_set(&self, val: &Value, keep_members: bool) -> VResult<Value> {
        let mut kept = Vec::new();
        self.for_each_reducible(|elem| {
            if val.member(&elem)? == keep_members {
                check_room(kept.len())?;
                kept.push(elem);
            }
            Ok(())
        })?;
        let normalized = match self {
            Value::Interval(_) => true,
            _ => self.is_normalized(),
        };
        Ok(Value::set(kept, normalized))
    }

    /// `Reducible.cup(set)`: se `set` também se reduz, o conjunto enumerado com os elementos de
    /// `self` e os de `set` que ainda não estão; senão a união preguiçosa.
    pub fn reducible_cup(&self, set: &Value) -> VResult<Value> {
        crate::source::guard(self, || self.reducible_cup_unguarded(set))
    }

    /// `reducible_cup` sem o embrulho da exceção (`source::guard`).
    fn reducible_cup_unguarded(&self, set: &Value) -> VResult<Value> {
        let empty = match self {
            Value::Set(own) => own.raw_len() == 0,
            Value::Interval(interval) => interval.size()? == 0,
            _ => unreachable!("conferido por is_reducible"),
        };
        if empty {
            return Ok(set.clone());
        }
        if set.is_reducible() {
            let mut cup_elems = Vec::new();
            self.for_each_reducible(|elem| {
                check_room(cup_elems.len())?;
                cup_elems.push(elem);
                Ok(())
            })?;
            let mut elements = set.elements()?.unwrap_or_else(|| npe());
            while let Some(elem) = elements.next_element()? {
                if !self.member(&elem)? {
                    check_room(cup_elems.len())?;
                    cup_elems.push(elem);
                }
            }
            return Ok(Value::set(cup_elems, false));
        }
        Ok(Value::cup(self.clone(), set.clone()))
    }
}
