#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactError {
    DivisionByZero,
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
}

pub trait ExactNumberPort {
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
        let neg = ExactRatio::new("-42", "7").unwrap();
        assert_eq!(neg.numerator(), "-42");
        assert_eq!(neg.denominator(), "7");
    }
}
