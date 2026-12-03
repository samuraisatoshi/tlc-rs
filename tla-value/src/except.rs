//! O caminho e o valor de um `EXCEPT` aplicado a um valor (`ValueExcept`).
//!
//! Derivado de `tlc2/value/impl/ValueExcept.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::sync::atomic::{AtomicUsize, Ordering};

use crate::value::Value;

/// Um `EXCEPT` em andamento: o caminho dos argumentos, o valor novo e a posição já percorrida.
/// A posição muda enquanto o valor desce pelo caminho (`ex.idx++` no original), e o mesmo objeto
/// é visto pelo chamador, então ela é um campo mutável. A posição é um contador atômico: um valor
/// que guarda um `EXCEPT` (`FcnLambdaValue.excepts`) atravessa threads.
#[derive(Debug)]
pub struct ValueExcept {
    pub path: Vec<Value>,
    pub value: Value,
    pub idx: AtomicUsize,
}

impl Clone for ValueExcept {
    /// `new ValueExcept(ex)`: a posição andada até aqui vai junto.
    fn clone(&self) -> ValueExcept {
        ValueExcept {
            path: self.path.clone(),
            value: self.value.clone(),
            idx: AtomicUsize::new(self.idx.load(Ordering::Relaxed)),
        }
    }
}

impl ValueExcept {
    /// `new ValueExcept(lhs, rhs)`.
    pub fn new(path: Vec<Value>, value: Value) -> ValueExcept {
        ValueExcept {
            path,
            value,
            idx: AtomicUsize::new(0),
        }
    }

    pub fn index(&self) -> usize {
        self.idx.load(Ordering::Relaxed)
    }

    /// `ex.idx < ex.path.length`: ainda há argumentos a percorrer.
    pub fn has_more(&self) -> bool {
        self.index() < self.path.len()
    }

    /// `ex.idx++`.
    pub fn advance(&self) {
        self.idx.store(self.index() + 1, Ordering::Relaxed);
    }

    /// `new ValueExcept(ex, idx)`: o mesmo caminho e valor, outra posição.
    pub fn with_index(&self, idx: usize) -> ValueExcept {
        ValueExcept {
            path: self.path.clone(),
            value: self.value.clone(),
            idx: AtomicUsize::new(idx),
        }
    }

    /// `isLast()`: a posição é a do último argumento do caminho.
    pub fn is_last(&self) -> bool {
        self.index() + 1 == self.path.len()
    }

    /// `ex.path[ex.idx]`.
    pub fn current(&self) -> &Value {
        &self.path[self.index()]
    }
}
