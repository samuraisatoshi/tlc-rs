//! O módulo `FiniteSets`: `IsFiniteSet` e `Cardinality`.
//!
//! Derivado de `tlc2/module/FiniteSets.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use tla_msg::ec;
use tla_value::error::VResult;
use tla_value::Value;

use super::support::{eval_error, ppr};

pub fn is_finite_set(args: &[Value]) -> VResult<Value> {
    Ok(Value::Bool(args[0].is_finite()?))
}

pub fn cardinality(args: &[Value]) -> VResult<Value> {
    let val = &args[0];
    if val.is_enumerable() {
        return Ok(Value::Int(val.size()?));
    }
    Err(eval_error(
        ec::TLC_MODULE_COMPUTING_CARDINALITY,
        &[&ppr(val)?],
    ))
}
