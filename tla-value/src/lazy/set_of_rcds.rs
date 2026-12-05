//! O conjunto de registros, `[a : S, b : T]`.
//!
//! Derivado de `tlc2/value/impl/SetOfRcdsValue.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::sync::Arc;

use tla_intern::Tok;
use tla_msg::ec;

use crate::enumerate::{Elements, ElementsSource};
use crate::error::{catch_throwable, fail, fail_code, rethrow, VResult};
use crate::kind;
use crate::lazy::odometer::Odometer;
use crate::lazy::{expand, shown, LazyCache, LazySet, ENUM_BOUND};
use crate::record::Record;
use crate::shared::SharedList;
use crate::spin::{lock, Spin};
use crate::value::Value;

/// `SetOfRcdsValue`. Os nomes dos campos ficam em ordem e são compartilhados com cada registro
/// que a enumeração devolve, como no original.
#[derive(Debug)]
pub struct SetOfRcds {
    pub names: Arc<Spin<Vec<Tok>>>,
    pub values: Vec<Value>,
    cache: LazyCache,
}

fn name_text(name: Tok) -> String {
    tla_intern::text_of(name)
        .map(|text| text.to_string())
        .unwrap_or_default()
}

impl SetOfRcds {
    /// `new SetOfRcdsValue(names, values, isNorm)`: se não está normalizado, ordena os campos
    /// pelo número de internação dos nomes; erro se um nome repete.
    pub fn new(names: Vec<Tok>, values: Vec<Value>, is_norm: bool) -> VResult<SetOfRcds> {
        let mut set = SetOfRcds {
            names: Arc::new(Spin::new(names)),
            values,
            cache: LazyCache::default(),
        };
        if !is_norm {
            set.sort_by_names()?;
        }
        Ok(set)
    }

    pub fn unshared_copy(&self) -> SetOfRcds {
        SetOfRcds {
            names: Arc::new(Spin::new(lock(&self.names).clone())),
            values: self.values.iter().map(Value::unshared_copy).collect(),
            cache: self.cache.unshared_copy(),
        }
    }

    /// `sortByNames()`: a ordenação por inserção do original, no lugar.
    fn sort_by_names(&mut self) -> VResult<()> {
        let mut names = lock(&self.names);
        let len = names.len();
        for i in 1..len {
            let cmp = names[0].compare(names[i]);
            if cmp == 0 {
                return fail(format!(
                    "Field name {} occurs multiple times in set of records.",
                    name_text(names[0])
                ));
            } else if cmp > 0 {
                names.swap(0, i);
                self.values.swap(0, i);
            }
        }
        for i in 2..len {
            let mut j = i;
            let name = names[i];
            let value = self.values[i].clone();
            let mut cmp;
            loop {
                cmp = name.compare(names[j - 1]);
                if cmp >= 0 {
                    break;
                }
                names[j] = names[j - 1];
                self.values[j] = self.values[j - 1].clone();
                j -= 1;
            }
            if cmp == 0 {
                return fail(format!(
                    "Field name {} occurs multiple times in set of records.",
                    name_text(names[i])
                ));
            }
            names[j] = name;
            self.values[j] = value;
        }
        Ok(())
    }

    /// O produto dos tamanhos dos campos, ou `None` se estoura um `int`.
    fn product(&self) -> VResult<Option<i64>> {
        let mut sz: i64 = 1;
        for value in &self.values {
            sz *= i64::from(value.size()?);
            if sz < i64::from(i32::MIN) || sz > i64::from(i32::MAX) {
                return Ok(None);
            }
        }
        Ok(Some(sz))
    }
}

impl LazySet for SetOfRcds {
    fn cache(&self) -> &LazyCache {
        &self.cache
    }

    fn kind(&self) -> u8 {
        kind::SETOFRCDSVALUE
    }

    fn elements(&self, _me: &Value) -> VResult<Elements> {
        match self.cache.ready() {
            None => Ok(Elements::Lazy(Box::new(RcdsElements::new(
                &self.names,
                &self.values,
            )?))),
            Some(set) => Ok(Value::Set(set)
                .elements()?
                .expect("um conjunto enumerado é enumerável")),
        }
    }

    fn member(&self, me: &Value, elem: &Value) -> VResult<bool> {
        let Some(Value::Record(rcd)) = elem.to_rcd()? else {
            if let Value::Model(model) = elem {
                return model.model_value_member(me);
            }
            return fail(format!(
                "Attempted to check if non-record\n{}\nis in the set of records:\n{}",
                elem.text()?,
                shown(me)?
            ));
        };
        rcd.normalize()?;
        // O registro da enumeração compartilha este mesmo vetor de nomes: os nomes se copiam antes,
        // para não pedir a mesma trava duas vezes.
        let names = lock(&self.names).clone();
        if names.len() != rcd.len() {
            return Ok(false);
        }
        for (i, name) in names.iter().enumerate() {
            if *name != rcd.name_at(i) || !self.values[i].member(&rcd.value_at(i))? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn is_finite(&self, _me: &Value) -> VResult<bool> {
        for value in &self.values {
            if !value.is_finite()? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn size(&self, me: &Value) -> VResult<i32> {
        match self.product()? {
            Some(sz) => Ok(sz as i32),
            None => fail_code(
                ec::TLC_MODULE_OVERFLOW,
                format!("the number of elements in:\n{}", shown(me)?),
            ),
        }
    }

    fn is_normalized(&self) -> bool {
        match self.cache.ready() {
            None => self.values.iter().all(Value::is_normalized),
            Some(set) => set.is_normalized(),
        }
    }

    fn normalize(&self) -> VResult<()> {
        match self.cache.ready() {
            None => {
                for value in &self.values {
                    value.normalize()?;
                }
                Ok(())
            }
            Some(set) => set.normalize(),
        }
    }

    fn deep_normalize(&self) -> VResult<()> {
        for value in &self.values {
            value.deep_normalize()?;
        }
        match self.cache.mark_for_deep_normalize() {
            Some(set) => Value::Set(set).deep_normalize(),
            None => Ok(()),
        }
    }

    fn is_defined(&self) -> bool {
        let mut defined = true;
        for value in &self.values {
            defined = defined && value.is_defined();
        }
        defined
    }

    fn enumerated_is_normalized(&self) -> bool {
        self.is_normalized()
    }

    fn equals(&self, me: &Value, other: &Value) -> VResult<bool> {
        if let Value::SetOfRcds(other_set) = other {
            let empty = me.is_empty()?;
            if empty {
                return other.is_empty();
            }
            if other.is_empty()? {
                return Ok(empty);
            }
            // os dois vetores de nomes podem ser o mesmo objeto (o conjunto comparado consigo
            // mesmo): os nomes se copiam antes, para não pedir a mesma trava duas vezes
            let names = lock(&self.names).clone();
            let other_names = match Arc::as_ptr(&self.names) == Arc::as_ptr(&other_set.names) {
                true => names.clone(),
                false => lock(&other_set.names).clone(),
            };
            if names.len() != other_names.len() {
                return Ok(false);
            }
            for i in 0..names.len() {
                if names[i] != other_names[i] || !self.values[i].equals(&other_set.values[i])? {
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
        out.push('[');
        let names = lock(&self.names).clone();
        if !names.is_empty() {
            out.push_str(&format!("{}: ", name_text(names[0])));
            self.values[0].print(out, offset, swallow)?;
        }
        for (name, value) in names.iter().zip(&self.values).skip(1) {
            out.push_str(", ");
            out.push_str(&format!("{}: ", name_text(*name)));
            value.print(out, offset, swallow)?;
        }
        out.push(']');
        Ok(())
    }

    fn except_message(&self, me: &Value, _single: bool) -> VResult<String> {
        Ok(format!(
            "Attempted to apply EXCEPT to the set of records:\n{}",
            shown(me)?
        ))
    }
}

/// `SetOfRcdsValue.Enumerator`: os registros do produto dos conjuntos dos campos, com o último
/// campo variando mais depressa. Um conjunto de registros sem campos não termina nunca.
#[derive(Debug)]
struct RcdsElements {
    names: Arc<SharedList<Tok>>,
    odometer: Odometer,
}

impl RcdsElements {
    fn new(names: &Arc<Spin<Vec<Tok>>>, values: &[Value]) -> VResult<RcdsElements> {
        let mut odometer = Odometer::new(values.len());
        for (i, value) in values.iter().enumerate() {
            if !value.is_enumerable() {
                return fail(format!(
                    "Attempted to enumerate a set of the form [l1 : v1, ..., ln : vn],\nbut can't enumerate the value of the `{}' field:\n{}",
                    name_text(lock(names)[i]),
                    shown(value)?
                ));
            }
            let elements = value.elements()?.expect("enumerável");
            if !odometer.attach(i, elements)? {
                break;
            }
        }
        Ok(RcdsElements {
            names: Arc::new(SharedList::sealed(lock(names).clone())),
            odometer,
        })
    }
}

impl ElementsSource for RcdsElements {
    fn reset(&mut self) -> VResult<()> {
        self.odometer.reset()
    }

    fn next_element(&mut self) -> VResult<Option<Value>> {
        if self.odometer.is_done() {
            return Ok(None);
        }
        let values = self.odometer.advance()?;
        let record = Record::with_shared_names(Arc::clone(&self.names), values, true);
        Ok(Some(Value::Record(Arc::new(record))))
    }
}
