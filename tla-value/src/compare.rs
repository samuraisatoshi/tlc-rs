//! A ordem (`compareTo`) e a igualdade (`equals`) entre valores, com os erros que o TLC dá ao comparar tipos que não se comparam.
//!
//! Derivado de `tlc2/value/impl/*Value.java (compareTo e equals de cada tipo)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::sync::Arc;

use crate::enumerate::lazy_variants;
use crate::error::{fail, VResult};
use crate::model::ModelValue;
use crate::value::Value;

impl Value {
    /// `compareTo(obj)`: negativo, zero ou positivo; erro se os tipos não se comparam. Um valor
    /// de modelo é maior que qualquer outro valor que não seja de modelo, e o inverso vale para
    /// as comparações a partir do valor de modelo.
    pub fn compare_to(&self, other: &Value) -> VResult<i32> {
        crate::source::guard(self, || self.compare_to_unguarded(other))
    }

    /// `compare_to` sem o embrulho da exceção (`source::guard`).
    fn compare_to_unguarded(&self, other: &Value) -> VResult<i32> {
        match self {
            Value::Null => crate::value::npe(),
            Value::Bool(x) => match other {
                Value::Bool(y) => Ok(i32::from(*x) - i32::from(*y)),
                Value::Model(_) => Ok(1),
                _ => fail(format!(
                    "Attempted to compare boolean {} with non-boolean:\n{}",
                    self.ppr()?,
                    other.ppr()?
                )),
            },
            Value::Int(x) => match other {
                Value::Int(y) => Ok(match x.cmp(y) {
                    std::cmp::Ordering::Less => -1,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                }),
                Value::Model(_) => Ok(1),
                _ => fail(format!(
                    "Attempted to compare integer {} with non-integer:\n{}",
                    self.ppr()?,
                    other.ppr()?
                )),
            },
            Value::Str(x) => match other {
                Value::Str(y) => Ok(x.compare(*y)),
                Value::Model(_) => Ok(1),
                _ => fail(format!(
                    "Attempted to compare string {} with non-string:\n{}",
                    self.ppr()?,
                    other.ppr()?
                )),
            },
            Value::Model(x) => Ok(match other {
                Value::Model(y) => x.val.compare(y.val),
                _ => -1,
            }),
            Value::Undef => Ok(if matches!(other, Value::Undef) { 0 } else { 1 }),
            Value::Set(set) => {
                let Some(other_set) = other.to_set_enum()? else {
                    if matches!(other, Value::Model(_)) {
                        return Ok(1);
                    }
                    return fail(format!(
                        "Attempted to compare the set {} with the value:\n{}",
                        self.ppr()?,
                        other.ppr()?
                    ));
                };
                let Value::Set(other_set) = other_set else {
                    unreachable!("toSetEnum devolve um conjunto")
                };
                set.normalize()?;
                other_set.normalize()?;
                let size = set.raw_len();
                let cmp = size as i32 - other_set.raw_len() as i32;
                if cmp != 0 {
                    return Ok(cmp);
                }
                for i in 0..size {
                    let cmp = set.raw_at(i).compare_to(&other_set.raw_at(i))?;
                    if cmp != 0 {
                        return Ok(cmp);
                    }
                }
                Ok(0)
            }
            Value::Interval(interval) => {
                if let Value::Interval(other_interval) = other {
                    let cmp = interval.size()? - other_interval.size()?;
                    if cmp != 0 {
                        return Ok(cmp);
                    }
                    if interval.size()? == 0 {
                        return Ok(0);
                    }
                    return Ok(match interval.low.cmp(&other_interval.low) {
                        std::cmp::Ordering::Less => -1,
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 1,
                    });
                }
                let as_set = self.to_set_enum()?.expect("um intervalo vira conjunto");
                as_set.compare_to(other)
            }
            Value::Tuple(tuple) => {
                let Some(Value::Tuple(other_tuple)) = other.to_tuple()? else {
                    let as_fcn = self.to_fcn_rcd()?.expect("uma tupla vira função");
                    return as_fcn.compare_to(other);
                };
                let len = tuple.elems.len();
                let mut cmp = len as i32 - other_tuple.elems.len() as i32;
                if cmp == 0 {
                    for i in 0..len {
                        cmp = tuple.elems[i].compare_to(&other_tuple.elems[i])?;
                        if cmp != 0 {
                            break;
                        }
                    }
                }
                Ok(cmp)
            }
            Value::Record(record) => {
                let Some(Value::Record(other_record)) = other.to_rcd()? else {
                    if matches!(other, Value::Model(_)) {
                        return Ok(1);
                    }
                    return fail(format!(
                        "Attempted to compare record:\n{}\nwith non-record\n{}",
                        self.ppr()?,
                        other.ppr()?
                    ));
                };
                record.normalize()?;
                other_record.normalize()?;
                let len = record.len();
                let mut cmp = len as i32 - other_record.len() as i32;
                if cmp == 0 {
                    for i in 0..len {
                        cmp = record.name_at(i).compare(other_record.name_at(i));
                        if cmp != 0 {
                            break;
                        }
                        cmp = record.value_at(i).compare_to(&other_record.value_at(i))?;
                        if cmp != 0 {
                            break;
                        }
                    }
                }
                Ok(cmp)
            }
            Value::Fcn(_) => self.compare_fcn(other),
            lazy_variants!() => self
                .lazy()
                .expect("um conjunto preguiçoso")
                .compare_to(self, other),
            Value::Ext(ext) => ext.compare_to(self, other),
        }
    }

    /// `equals(obj)`: igualdade estrutural; erro se os tipos não se comparam.
    pub fn equals(&self, other: &Value) -> VResult<bool> {
        crate::source::guard(self, || self.equals_unguarded(other))
    }

    /// `equals` sem o embrulho da exceção (`source::guard`).
    fn equals_unguarded(&self, other: &Value) -> VResult<bool> {
        match self {
            Value::Null => crate::value::npe(),
            Value::Bool(x) => match other {
                Value::Bool(y) => Ok(x == y),
                Value::Model(model) => model_equals(model, self, other),
                _ => fail(format!(
                    "Attempted to compare equality of boolean {} with non-boolean:\n{}",
                    self.ppr()?,
                    other.ppr()?
                )),
            },
            Value::Int(x) => match other {
                Value::Int(y) => Ok(x == y),
                Value::Model(model) => model_equals(model, self, other),
                _ => fail(format!(
                    "Attempted to check equality of integer {} with non-integer:\n{}",
                    self.ppr()?,
                    other.ppr()?
                )),
            },
            Value::Str(x) => match other {
                Value::Str(y) => Ok(x == y),
                Value::Model(model) => model_equals(model, self, other),
                _ => fail(format!(
                    "Attempted to check equality of string {} with non-string:\n{}",
                    self.ppr()?,
                    other.ppr()?
                )),
            },
            Value::Model(model) => model_equals_model(model, self, other),
            Value::Undef => Ok(matches!(other, Value::Undef)),
            Value::Set(set) => {
                let Some(other_set) = other.to_set_enum()? else {
                    if let Value::Model(model) = other {
                        return model_equals(model, self, other);
                    }
                    return fail(format!(
                        "Attempted to check equality of the set {} with the value:\n{}",
                        self.ppr()?,
                        other.ppr()?
                    ));
                };
                let Value::Set(other_set) = other_set else {
                    unreachable!("toSetEnum devolve um conjunto")
                };
                set.normalize()?;
                other_set.normalize()?;
                let size = set.raw_len();
                if size != other_set.raw_len() {
                    return Ok(false);
                }
                for i in 0..size {
                    if !set.raw_at(i).equals(&other_set.raw_at(i))? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Value::Interval(interval) => {
                if let Value::Interval(other_interval) = other {
                    if interval.size()? == 0 {
                        return Ok(other_interval.size()? == 0);
                    }
                    return Ok(
                        interval.low == other_interval.low && interval.high == other_interval.high
                    );
                }
                let as_set = self.to_set_enum()?.expect("um intervalo vira conjunto");
                as_set.equals(other)
            }
            Value::Tuple(tuple) => {
                let Some(Value::Tuple(other_tuple)) = other.to_tuple()? else {
                    let as_fcn = self.to_fcn_rcd()?.expect("uma tupla vira função");
                    return as_fcn.equals(other);
                };
                let len = tuple.elems.len();
                if len != other_tuple.elems.len() {
                    return Ok(false);
                }
                for i in 0..len {
                    if !tuple.elems[i].equals(&other_tuple.elems[i])? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Value::Record(record) => {
                let Some(Value::Record(other_record)) = other.to_rcd()? else {
                    if let Value::Model(model) = other {
                        return model_equals(model, self, other);
                    }
                    return fail(format!(
                        "Attempted to check equality of record:\n{}\nwith non-record\n{}",
                        self.ppr()?,
                        other.ppr()?
                    ));
                };
                record.normalize()?;
                other_record.normalize()?;
                let len = record.len();
                if len != other_record.len() {
                    return Ok(false);
                }
                for i in 0..len {
                    if record.name_at(i) != other_record.name_at(i)
                        || !record.value_at(i).equals(&other_record.value_at(i))?
                    {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Value::Fcn(_) => self.equals_fcn(other),
            lazy_variants!() => self
                .lazy()
                .expect("um conjunto preguiçoso")
                .equals(self, other),
            Value::Ext(ext) => ext.equals(self, other),
        }
    }
}

/// `((ModelValue) obj).modelValueEquals(this)`: `this` é o valor que não é de modelo.
fn model_equals(model: &Arc<ModelValue>, this: &Value, _other: &Value) -> VResult<bool> {
    model.model_value_equals(this)
}

/// `ModelValue.equals(obj)`: igualdade de valores de modelo, com as regras dos tipados.
fn model_equals_model(model: &Arc<ModelValue>, this: &Value, other: &Value) -> VResult<bool> {
    if model.ty == '\0' {
        return Ok(matches!(other, Value::Model(o) if model.val == o.val));
    }
    if let Value::Model(other_model) = other {
        if other_model.ty == model.ty || other_model.ty == '\0' {
            return Ok(other_model.val == model.val);
        }
        return fail(format!(
            "Attempted to check equality of the differently-typed model values {} and {}",
            this.ppr()?,
            other.ppr()?
        ));
    }
    fail(format!(
        "Attempted to check equality of typed model value {} and non-model value\n{}",
        this.ppr()?,
        other.ppr()?
    ))
}
