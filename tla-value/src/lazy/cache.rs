//! O conjunto enumerado que um conjunto preguiçoso guarda depois de convertido: ausente, marcado para normalizar fundo ou pronto.
//!
//! Derivado de `tlc2/value/impl/SetCupValue.java (cupSet, convertAndCache), SetEnumValue.java (DummyEnum)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::sync::Arc;

use crate::error::VResult;
use crate::set_enum::SetEnum;
use crate::spin::{lock, Spin};
use crate::value::Value;

#[derive(Debug, Clone, Default)]
enum Cached {
    /// `null`: ainda não foi convertido.
    #[default]
    Empty,
    /// `SetEnumValue.DummyEnum`: `deepNormalize()` passou antes da conversão; a próxima conversão
    /// normaliza fundo o resultado.
    Dummy,
    /// O conjunto enumerado convertido.
    Ready(Arc<SetEnum>),
}

/// O campo `cupSet` (e `capSet`, `realSet`, ...) dos conjuntos preguiçosos.
#[derive(Debug, Default)]
pub struct LazyCache(Spin<Cached>);

impl LazyCache {
    /// `x != null && x != DummyEnum`: o conjunto convertido, se há.
    pub fn ready(&self) -> Option<Arc<SetEnum>> {
        match &*lock(&self.0) {
            Cached::Ready(set) => Some(Arc::clone(set)),
            Cached::Empty | Cached::Dummy => None,
        }
    }

    /// `x == null || x == DummyEnum`.
    pub fn is_unconverted(&self) -> bool {
        self.ready().is_none()
    }

    /// O trecho de `deepNormalize()` que olha o campo: `null` vira `DummyEnum`; um conjunto
    /// convertido é devolvido para ser normalizado fundo; `DummyEnum` fica como está.
    pub fn mark_for_deep_normalize(&self) -> Option<Arc<SetEnum>> {
        let mut state = lock(&self.0);
        match &*state {
            Cached::Empty => {
                *state = Cached::Dummy;
                None
            }
            Cached::Dummy => None,
            Cached::Ready(set) => Some(Arc::clone(set)),
        }
    }

    /// `convertAndCache()`: converte uma vez e guarda; se o campo está em `DummyEnum`, o
    /// resultado ainda é normalizado fundo. Devolve o conjunto guardado.
    pub fn convert_and_cache(
        &self,
        convert: impl FnOnce() -> VResult<Arc<SetEnum>>,
    ) -> VResult<Arc<SetEnum>> {
        let state = lock(&self.0).clone();
        match state {
            Cached::Empty => {
                let set = convert()?;
                *lock(&self.0) = Cached::Ready(Arc::clone(&set));
                Ok(set)
            }
            Cached::Dummy => {
                let set = convert()?;
                Value::Set(Arc::clone(&set)).deep_normalize()?;
                let mut state = lock(&self.0);
                if matches!(&*state, Cached::Dummy) {
                    *state = Cached::Ready(Arc::clone(&set));
                }
                match &*state {
                    Cached::Ready(stored) => Ok(Arc::clone(stored)),
                    Cached::Empty | Cached::Dummy => unreachable!("o campo foi preenchido"),
                }
            }
            Cached::Ready(set) => Ok(set),
        }
    }
}
