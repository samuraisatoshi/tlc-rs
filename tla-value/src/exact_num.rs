use std::sync::{Arc, OnceLock};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactError {
    DivisionByZero,
    Overflow(String),
    InvalidInput(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactRatio {
    numerator: String,
    denominator: String,
}

impl ExactRatio {
    pub fn new(
        numerator: impl Into<String>,
        denominator: impl Into<String>,
    ) -> Result<Self, ExactError> {
        let num = numerator.into();
        let den = denominator.into();
        if !is_valid_int_text(&num) || !is_valid_int_text(&den) {
            return Err(ExactError::InvalidInput(
                "invalid integer rational component".to_string(),
            ));
        }
        if is_zero_text(&den) {
            return Err(ExactError::DivisionByZero);
        }
        Ok(Self {
            numerator: num,
            denominator: den,
        })
    }

    pub fn from_i128(numerator: i128, denominator: i128) -> Result<Self, ExactError> {
        if denominator == 0 {
            return Err(ExactError::DivisionByZero);
        }
        Ok(Self {
            numerator: numerator.to_string(),
            denominator: denominator.to_string(),
        })
    }

    pub fn numerator(&self) -> &str {
        &self.numerator
    }

    pub fn denominator(&self) -> &str {
        &self.denominator
    }

    pub fn is_integer(&self) -> bool {
        self.denominator == "1"
    }

    pub fn is_negative(&self) -> bool {
        self.numerator.starts_with('-') && !is_zero_text(&self.numerator)
    }

    pub fn as_i32(&self) -> Option<i32> {
        self.is_integer()
            .then(|| self.numerator.parse::<i32>().ok())
            .flatten()
    }
}

pub trait ExactNumberPort: Send + Sync {
    fn normalize(&self, value: &ExactRatio) -> Result<ExactRatio, ExactError>;
    fn add(&self, left: &ExactRatio, right: &ExactRatio) -> Result<ExactRatio, ExactError>;
    fn sub(&self, left: &ExactRatio, right: &ExactRatio) -> Result<ExactRatio, ExactError>;
    fn mul(&self, left: &ExactRatio, right: &ExactRatio) -> Result<ExactRatio, ExactError>;
    fn div(&self, left: &ExactRatio, right: &ExactRatio) -> Result<ExactRatio, ExactError>;
    fn cmp_exact(
        &self,
        left: &ExactRatio,
        right: &ExactRatio,
    ) -> Result<std::cmp::Ordering, ExactError>;
    fn floor_div_mod(
        &self,
        left: &ExactRatio,
        right: &ExactRatio,
    ) -> Result<(ExactRatio, ExactRatio), ExactError>;
    fn backend_tag(&self) -> &'static str {
        "3b_core_i128"
    }
}

static INSTALLED_PORT: OnceLock<Arc<dyn ExactNumberPort>> = OnceLock::new();
static CORE_I128: crate::exact_i128::CoreI128Exact = crate::exact_i128::CoreI128Exact;

pub fn install_exact_port(port: Arc<dyn ExactNumberPort>) -> bool {
    INSTALLED_PORT.set(port).is_ok()
}

pub fn active_exact_port() -> &'static dyn ExactNumberPort {
    match INSTALLED_PORT.get() {
        Some(port) => port.as_ref(),
        None => &CORE_I128,
    }
}

pub fn active_exact_backend_tag() -> &'static str {
    active_exact_port().backend_tag()
}

fn is_valid_int_text(value: &str) -> bool {
    let digits = value
        .strip_prefix('+')
        .or_else(|| value.strip_prefix('-'))
        .unwrap_or(value);
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

fn is_zero_text(value: &str) -> bool {
    let digits = value
        .strip_prefix('+')
        .or_else(|| value.strip_prefix('-'))
        .unwrap_or(value);
    !digits.is_empty() && digits.bytes().all(|b| b == b'0')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_ratio_rejects_zero_denominator_and_invalid_components() {
        let invalid = Err(ExactError::InvalidInput(
            "invalid integer rational component".to_string(),
        ));
        assert_eq!(ExactRatio::from_i128(1, 0), Err(ExactError::DivisionByZero));
        assert_eq!(ExactRatio::new("1", "00"), Err(ExactError::DivisionByZero));
        assert_eq!(ExactRatio::new("1", "-0"), Err(ExactError::DivisionByZero));
        assert_eq!(ExactRatio::new("1", "+0"), Err(ExactError::DivisionByZero));
        assert_eq!(ExactRatio::new("", "2"), invalid);
        assert_eq!(ExactRatio::new("abc", "2"), invalid);
        assert_eq!(ExactRatio::new(" 1", "2"), invalid);
        assert_eq!(ExactRatio::new("1 ", "2"), invalid);
        assert_eq!(ExactRatio::new("1", " 0 "), invalid);
        assert_eq!(ExactRatio::new("+", "2"), invalid);
        assert_eq!(ExactRatio::new("-", "2"), invalid);
        assert_eq!(ExactRatio::new("1", "++2"), invalid);
        let pos = ExactRatio::new("+42", "7").unwrap();
        assert_eq!(pos.numerator(), "+42");
        assert_eq!(pos.denominator(), "7");
        assert!(!pos.is_integer());
        let neg = ExactRatio::new("-42", "1").unwrap();
        assert!(neg.is_integer());
        assert!(neg.is_negative());
        assert_eq!(neg.as_i32(), Some(-42));
    }

    #[test]
    fn value_size_stays_16_bytes() {
        assert_eq!(std::mem::size_of::<crate::Value>(), 16);
    }
}
