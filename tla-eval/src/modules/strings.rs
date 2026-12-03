//! Os módulos `Strings` e `AnySet`: o conjunto `STRING` de todas as cadeias e o conjunto `ANY` que contém tudo.
//!
//! Derivado de `tlc2/module/Strings.java e AnySet.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::any::Any;

use tla_msg::ec;
use tla_value::error::VResult;
use tla_value::Value;

use super::support::{eval_error, ppr};
use crate::values::{UserObj, UserValue};

/// `Strings` como `UserObj`: o conjunto `STRING`.
#[derive(Debug)]
pub struct StringSet;

impl UserObj for StringSet {
    fn compare_to(&self, val: &Value) -> VResult<i32> {
        if UserValue::obj_of::<StringSet>(val).is_some() {
            return Ok(0);
        }
        if matches!(val, Value::Model(_)) {
            return Ok(1);
        }
        Err(eval_error(
            ec::TLC_MODULE_COMPARE_VALUE,
            &["STRING", &ppr(val)?],
        ))
    }

    fn member(&self, val: &Value) -> VResult<bool> {
        match val {
            Value::Str(_) => Ok(true),
            Value::Model(model) => model.model_value_member_of("STRING"),
            _ => Err(eval_error(
                ec::TLC_MODULE_CHECK_MEMBER_OF,
                &[&ppr(val)?, "STRING"],
            )),
        }
    }

    fn is_finite(&self) -> bool {
        false
    }

    fn print(&self, out: &mut String, _offset: i32, _swallow: bool) -> VResult<()> {
        out.push_str("STRING");
        Ok(())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub fn string(_args: &[Value]) -> VResult<Value> {
    Ok(super::string_set_value())
}

/// `AnySet` como `UserObj`: o conjunto `ANY`.
#[derive(Debug)]
pub struct AnySet;

impl UserObj for AnySet {
    fn compare_to(&self, val: &Value) -> VResult<i32> {
        Err(eval_error(
            ec::TLC_MODULE_COMPARE_VALUE,
            &["ANY", &ppr(val)?],
        ))
    }

    fn member(&self, _val: &Value) -> VResult<bool> {
        Ok(true)
    }

    fn is_finite(&self) -> bool {
        false
    }

    fn print(&self, out: &mut String, _offset: i32, _swallow: bool) -> VResult<()> {
        out.push_str("ANY");
        Ok(())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub fn any(_args: &[Value]) -> VResult<Value> {
    Ok(super::any_value())
}
