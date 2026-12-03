//! O intervalo de inteiros `i..j`, um conjunto guardado só pelos extremos.
//!
//! Derivado de `tlc2/value/impl/IntervalValue.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::error::{fail, VResult};
use crate::value::Value;

/// `IntervalValue`: os inteiros de `low` a `high`; vazio se `high < low`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interval {
    pub low: i32,
    pub high: i32,
}

impl Interval {
    pub fn new(low: i32, high: i32) -> Interval {
        Interval { low, high }
    }

    /// `size()`: erro se o número de elementos não cabe em 32 bits.
    pub fn size(&self) -> VResult<i32> {
        if self.high < self.low {
            return Ok(0);
        }
        match self
            .high
            .checked_sub(self.low)
            .and_then(|d| d.checked_add(1))
        {
            Some(size) => Ok(size),
            None => fail(format!(
                "Size of interval value exceeds the maximum representable size (32bits): {}.",
                crate::ppr(&self.text())
            )),
        }
    }

    /// `toString()`: `i..j`, ou `{}` se vazio.
    pub fn text(&self) -> String {
        if self.low <= self.high {
            format!("{}..{}", self.low, self.high)
        } else {
            "{}".to_string()
        }
    }

    /// `asValues()`: os inteiros do intervalo, um valor cada.
    pub fn as_values(&self) -> VResult<Vec<Value>> {
        let size = self.size()?;
        Ok((0..size)
            .map(|i| Value::Int(self.low.wrapping_add(i)))
            .collect())
    }

    /// `elementAt(idx)`.
    pub fn element_at(&self, idx: i32) -> VResult<Value> {
        if 0 <= idx && idx < self.size()? {
            return Ok(Value::Int(self.low.wrapping_add(idx)));
        }
        fail(format!(
            "Attempted to retrieve out-of-bounds element from the interval value {}.",
            crate::ppr(&self.text())
        ))
    }
}
