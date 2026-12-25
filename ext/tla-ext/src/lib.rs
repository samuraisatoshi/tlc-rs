use std::cmp::Ordering;
use std::str::FromStr;

use num_bigint::BigInt;
use num_rational::BigRational;
use tla_value::exact_num::{ExactError, ExactNumberPort, ExactRatio};

pub struct BigRationalAdapter;

impl BigRationalAdapter {
    fn parse(value: &ExactRatio) -> Result<BigRational, ExactError> {
        let num = BigInt::from_str(value.numerator())
            .map_err(|err| ExactError::InvalidInput(err.to_string()))?;
        let den = BigInt::from_str(value.denominator())
            .map_err(|err| ExactError::InvalidInput(err.to_string()))?;
        if den == BigInt::from(0) {
            return Err(ExactError::DivisionByZero);
        }
        Ok(BigRational::new(num, den))
    }

    fn format(value: BigRational) -> Result<ExactRatio, ExactError> {
        ExactRatio::new(value.numer().to_string(), value.denom().to_string())
    }
}

impl ExactNumberPort for BigRationalAdapter {
    fn normalize(&self, value: &ExactRatio) -> Result<ExactRatio, ExactError> {
        Self::format(Self::parse(value)?)
    }

    fn add(&self, left: &ExactRatio, right: &ExactRatio) -> Result<ExactRatio, ExactError> {
        Self::format(Self::parse(left)? + Self::parse(right)?)
    }

    fn sub(&self, left: &ExactRatio, right: &ExactRatio) -> Result<ExactRatio, ExactError> {
        Self::format(Self::parse(left)? - Self::parse(right)?)
    }

    fn mul(&self, left: &ExactRatio, right: &ExactRatio) -> Result<ExactRatio, ExactError> {
        Self::format(Self::parse(left)? * Self::parse(right)?)
    }

    fn div(&self, left: &ExactRatio, right: &ExactRatio) -> Result<ExactRatio, ExactError> {
        let r = Self::parse(right)?;
        if r == BigRational::from_integer(BigInt::from(0)) {
            return Err(ExactError::DivisionByZero);
        }
        Self::format(Self::parse(left)? / r)
    }

    fn cmp_exact(&self, left: &ExactRatio, right: &ExactRatio) -> Result<Ordering, ExactError> {
        Ok(Self::parse(left)?.cmp(&Self::parse(right)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_rational_adapter_preserves_exact_arithmetic() {
        let ops = BigRationalAdapter;
        let one_third = ExactRatio::from_i128(1, 3).unwrap();
        let one_sixth = ExactRatio::from_i128(1, 6).unwrap();
        let three = ExactRatio::from_i128(3, 1).unwrap();
        let one = ExactRatio::from_i128(1, 1).unwrap();
        let zero = ExactRatio::from_i128(0, 1).unwrap();

        let half = ops.add(&one_third, &one_sixth).unwrap();
        assert_eq!(half.numerator(), "1");
        assert_eq!(half.denominator(), "2");
        assert_eq!(ops.mul(&one_third, &three).unwrap(), one);
        assert_eq!(
            ops.cmp_exact(&one_sixth, &one_third).unwrap(),
            Ordering::Less
        );
        assert_eq!(ops.div(&one, &zero), Err(ExactError::DivisionByZero));

        let neg_both = ops
            .normalize(&ExactRatio::from_i128(-2, -4).unwrap())
            .unwrap();
        assert_eq!(neg_both.numerator(), "1");
        assert_eq!(neg_both.denominator(), "2");

        let neg_den = ops
            .normalize(&ExactRatio::from_i128(2, -4).unwrap())
            .unwrap();
        assert_eq!(neg_den.numerator(), "-1");
        assert_eq!(neg_den.denominator(), "2");
    }
}
