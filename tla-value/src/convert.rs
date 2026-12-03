//! As conversões entre formas de valor que o TLC usa para comparar um valor com outro (`toSetEnum`, `toTuple`, `toRcd`, `toFcnRcd`): `None` quando o valor não tem essa forma.
//!
//! Derivado de `tlc2/value/impl/*Value.java (toSetEnum, toTuple, toRcd e toFcnRcd de cada tipo)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::sync::Arc;

use crate::enumerate::lazy_variants;
use crate::error::VResult;
use crate::fcn_rcd::FcnRcd;
use crate::interval::Interval;
use crate::spin::lock;
use crate::value::Value;

impl Value {
    /// `toSetEnum()`: o conjunto enumerado equivalente (intervalo vira conjunto normalizado).
    pub fn to_set_enum(&self) -> VResult<Option<Value>> {
        match self {
            Value::Set(_) => Ok(Some(self.clone())),
            Value::Interval(interval) => Ok(Some(Value::set(interval.as_values()?, true))),
            lazy_variants!() => {
                let lazy = self.lazy().expect("um conjunto preguiçoso");
                Ok(Some(Value::Set(lazy.to_set_enum(self)?)))
            }
            // `null` não é `instanceof Value`: quem pergunta trata como "não converte"
            Value::Bool(_)
            | Value::Int(_)
            | Value::Str(_)
            | Value::Model(_)
            | Value::Undef
            | Value::Tuple(_)
            | Value::Record(_)
            | Value::Fcn(_)
            | Value::Null => Ok(None),
            Value::Ext(ext) => ext.to_set_enum(self),
        }
    }

    /// `toTuple()`: uma cadeia é a tupla das suas letras (cada letra é uma cadeia nova, internada
    /// na ordem), um registro vazio é a tupla vazia, uma função de `1..n` é uma tupla.
    pub fn to_tuple(&self) -> VResult<Option<Value>> {
        match self {
            Value::Tuple(_) => Ok(Some(self.clone())),
            Value::Str(tok) => {
                let text = tla_intern::text_of(*tok)
                    .map(|t| t.to_string())
                    .unwrap_or_default();
                let units: Vec<u16> = text.encode_utf16().collect();
                let elems = units
                    .iter()
                    .map(|unit| Value::string(&String::from_utf16_lossy(&[*unit])))
                    .collect();
                Ok(Some(Value::tuple(elems)))
            }
            Value::Record(record) => Ok(if record.is_empty() {
                Some(Value::tuple(Vec::new()))
            } else {
                None
            }),
            Value::Fcn(fcn) => fcn_to_tuple(fcn),
            Value::Bool(_)
            | Value::Int(_)
            | Value::Model(_)
            | Value::Undef
            | Value::Set(_)
            | Value::Interval(_)
            | lazy_variants!()
            | Value::Null => Ok(None),
            Value::Ext(ext) => ext.to_tuple(self),
        }
    }

    /// `toRcd()`: uma tupla vazia é o registro vazio, uma função de domínio de cadeias é um
    /// registro.
    pub fn to_rcd(&self) -> VResult<Option<Value>> {
        match self {
            Value::Record(_) => Ok(Some(self.clone())),
            Value::Tuple(tuple) => Ok(if tuple.elems.is_empty() {
                Some(Value::record(Vec::new(), Vec::new(), true))
            } else {
                None
            }),
            Value::Fcn(fcn) => {
                if !fcn.has_domain_list() {
                    return Ok(None);
                }
                fcn.normalize()?;
                let mut names = Vec::with_capacity(fcn.domain_len());
                for i in 0..fcn.domain_len() {
                    match fcn.domain_at(i) {
                        Value::Str(tok) => names.push(tok),
                        _ => return Ok(None),
                    }
                }
                let values = lock(&fcn.values).clone();
                Ok(Some(Value::record(names, values, fcn.is_normalized())))
            }
            Value::Bool(_)
            | Value::Int(_)
            | Value::Str(_)
            | Value::Model(_)
            | Value::Undef
            | Value::Set(_)
            | Value::Interval(_)
            | lazy_variants!()
            | Value::Null => Ok(None),
            Value::Ext(ext) => ext.to_rcd(self),
        }
    }

    /// `toFcnRcd()`: uma tupla é a função de `1..n`, um registro é a função dos seus campos.
    pub fn to_fcn_rcd(&self) -> VResult<Option<Value>> {
        crate::source::guard(self, || self.to_fcn_rcd_unguarded())
    }

    /// `to_fcn_rcd` sem o embrulho da exceção (`source::guard`).
    fn to_fcn_rcd_unguarded(&self) -> VResult<Option<Value>> {
        match self {
            Value::Fcn(_) => Ok(Some(self.clone())),
            Value::Tuple(tuple) => {
                let intv = Interval::new(1, tuple.elems.len() as i32);
                Ok(Some(Value::Fcn(Arc::new(FcnRcd::from_interval(
                    intv,
                    tuple.elems.clone(),
                )))))
            }
            Value::Record(record) => {
                record.normalize()?;
                let domain = (0..record.len())
                    .map(|i| Value::Str(record.name_at(i)))
                    .collect();
                let values = lock(&record.values).clone();
                Ok(Some(Value::fcn(domain, values, record.is_normalized())))
            }
            Value::Bool(_)
            | Value::Int(_)
            | Value::Str(_)
            | Value::Model(_)
            | Value::Undef
            | Value::Set(_)
            | Value::Interval(_)
            | lazy_variants!()
            | Value::Null => Ok(None),
            Value::Ext(ext) => ext.to_fcn_rcd(self),
        }
    }
}

/// `FcnRcdValue.toTuple()`.
fn fcn_to_tuple(fcn: &FcnRcd) -> VResult<Option<Value>> {
    if let Some(intv) = fcn.intv {
        if intv.low != 1 {
            return Ok(None);
        }
        return Ok(Some(Value::tuple(lock(&fcn.values).clone())));
    }
    let len = fcn.raw_len();
    let mut elems: Vec<Option<Value>> = vec![None; len];
    for i in 0..len {
        let Value::Int(idx) = fcn.domain_at(i) else {
            return Ok(None);
        };
        if 0 < idx && (idx as usize) <= len {
            if elems[idx as usize - 1].is_some() {
                return Ok(None);
            }
            elems[idx as usize - 1] = Some(fcn.value_at(i));
        } else {
            return Ok(None);
        }
    }
    Ok(Some(Value::tuple(
        elems.into_iter().map(|e| e.expect("preenchido")).collect(),
    )))
}
