//! A tupla `<<a, b, ...>>`, que o TLC também trata como função de `1..n`.
//!
//! Derivado de `tlc2/value/impl/TupleValue.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::value::Value;

/// `TupleValue`: os elementos.
#[derive(Debug)]
pub struct Tuple {
    pub elems: Vec<Value>,
}
