#![forbid(unsafe_code)]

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

    fn floor_div_mod(
        &self,
        left: &ExactRatio,
        right: &ExactRatio,
    ) -> Result<(ExactRatio, ExactRatio), ExactError> {
        let a = Self::parse(left)?;
        let b = Self::parse(right)?;
        let zero = BigRational::from_integer(BigInt::from(0));
        if b == zero {
            return Err(ExactError::DivisionByZero);
        }
        if !a.is_integer() || !b.is_integer() {
            return Err(ExactError::InvalidInput(
                "integer division requires integer operands".to_string(),
            ));
        }
        let q = (&a / &b).floor();
        let r = &a - &q * &b;
        Ok((Self::format(q)?, Self::format(r)?))
    }

    fn backend_tag(&self) -> &'static str {
        "3b_big_rational"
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

    #[test]
    fn big_rational_adapter_satisfies_field_axioms() {
        let ops = BigRationalAdapter;
        let zero = ExactRatio::from_i128(0, 1).unwrap();
        let one = ExactRatio::from_i128(1, 1).unwrap();
        let grid = [
            ExactRatio::from_i128(-5, 3).unwrap(),
            ExactRatio::from_i128(-1, 2).unwrap(),
            ExactRatio::from_i128(0, 7).unwrap(),
            ExactRatio::from_i128(1, 3).unwrap(),
            ExactRatio::from_i128(7, 4).unwrap(),
        ];
        for a in &grid {
            assert_eq!(ops.add(a, &zero).unwrap(), ops.normalize(a).unwrap());
            assert_eq!(ops.mul(a, &one).unwrap(), ops.normalize(a).unwrap());
            assert_eq!(ops.sub(a, a).unwrap(), zero);
            let neg_a = ops.sub(&zero, a).unwrap();
            assert_eq!(ops.add(a, &neg_a).unwrap(), zero);
            if ops.cmp_exact(a, &zero).unwrap() != Ordering::Equal {
                let inv_a = ops.div(&one, a).unwrap();
                assert_eq!(ops.mul(a, &inv_a).unwrap(), one);
                assert_eq!(
                    ops.div(a, &neg_a).unwrap(),
                    ExactRatio::from_i128(-1, 1).unwrap()
                );
            }
            for b in &grid {
                assert_eq!(ops.add(a, b).unwrap(), ops.add(b, a).unwrap());
                assert_eq!(ops.mul(a, b).unwrap(), ops.mul(b, a).unwrap());
                let ab = ops.cmp_exact(a, b).unwrap();
                let ba = ops.cmp_exact(b, a).unwrap();
                assert_eq!(ab, ba.reverse());
                for c in &grid {
                    let lhs_add = ops.add(&ops.add(a, b).unwrap(), c).unwrap();
                    let rhs_add = ops.add(a, &ops.add(b, c).unwrap()).unwrap();
                    assert_eq!(lhs_add, rhs_add);
                    let lhs_mul = ops.mul(&ops.mul(a, b).unwrap(), c).unwrap();
                    let rhs_mul = ops.mul(a, &ops.mul(b, c).unwrap()).unwrap();
                    assert_eq!(lhs_mul, rhs_mul);
                    let lhs_dist = ops.mul(a, &ops.add(b, c).unwrap()).unwrap();
                    let rhs_dist = ops
                        .add(&ops.mul(a, b).unwrap(), &ops.mul(a, c).unwrap())
                        .unwrap();
                    assert_eq!(lhs_dist, rhs_dist);
                    if ab == Ordering::Less && ops.cmp_exact(b, c).unwrap() == Ordering::Less {
                        assert_eq!(ops.cmp_exact(a, c).unwrap(), Ordering::Less);
                    }
                }
            }
        }
    }

    #[test]
    fn big_rational_adapter_handles_above_256_bit_integers_without_drift() {
        let ops = BigRationalAdapter;
        let big = format!("1{}", "0".repeat(80));
        let big_plus_one = format!("1{}1", "0".repeat(79));
        let r_big = ExactRatio::new(big.clone(), "1").unwrap();
        let r_next = ExactRatio::new(big_plus_one, "1").unwrap();
        let r_tiny = ExactRatio::new("1", big).unwrap();
        let diff = ops.sub(&r_next, &r_big).unwrap();
        assert_eq!(diff, ExactRatio::from_i128(1, 1).unwrap());
        let sum = ops.add(&r_big, &r_tiny).unwrap();
        let back = ops.sub(&sum, &r_big).unwrap();
        assert_eq!(back, r_tiny);
        let one = ops.mul(&r_big, &r_tiny).unwrap();
        assert_eq!(one, ExactRatio::from_i128(1, 1).unwrap());

        let plus_num = ops
            .normalize(&ExactRatio::new("+42", "007").unwrap())
            .unwrap();
        assert_eq!(plus_num, ExactRatio::from_i128(6, 1).unwrap());
        let neg_zero = ops.normalize(&ExactRatio::new("-0", "9").unwrap()).unwrap();
        assert_eq!(neg_zero, ExactRatio::from_i128(0, 1).unwrap());
        let neg_den = ops.normalize(&ExactRatio::new("1", "-2").unwrap()).unwrap();
        assert_eq!(neg_den.numerator(), "-1");
        assert_eq!(neg_den.denominator(), "2");
        let min_ratio = ExactRatio::from_i128(i128::MIN, 2).unwrap();
        let doubled = ops.add(&min_ratio, &min_ratio).unwrap();
        assert_eq!(doubled.numerator(), i128::MIN.to_string());
        assert_eq!(doubled.denominator(), "1");
    }

    fn xorshift64(state: &mut u64) -> u64 {
        let mut x = *state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *state = x;
        x
    }

    #[test]
    fn differential_core_i128_matches_big_rational_on_1000_ops() {
        let core = tla_value::exact_i128::CoreI128Exact;
        let big = BigRationalAdapter;
        let mut rng = 0xD1FF_E2A1_0B16_1280u64;
        for case_idx in 0..1_000usize {
            let n1 = (xorshift64(&mut rng) % 20_001) as i128 - 10_000;
            let d1 = 1 + (xorshift64(&mut rng) % 200) as i128;
            let s1 = if (xorshift64(&mut rng) & 1) == 0 {
                1
            } else {
                -1
            };
            let n2 = (xorshift64(&mut rng) % 20_001) as i128 - 10_000;
            let d2 = 1 + (xorshift64(&mut rng) % 200) as i128;
            let s2 = if (xorshift64(&mut rng) & 1) == 0 {
                1
            } else {
                -1
            };
            let a = ExactRatio::from_i128(n1, s1 * d1).unwrap();
            let b = ExactRatio::from_i128(n2, s2 * d2).unwrap();
            assert_eq!(
                core.normalize(&a),
                big.normalize(&a),
                "case {case_idx} normalize"
            );
            assert_eq!(core.add(&a, &b), big.add(&a, &b), "case {case_idx} add");
            assert_eq!(core.sub(&a, &b), big.sub(&a, &b), "case {case_idx} sub");
            assert_eq!(core.mul(&a, &b), big.mul(&a, &b), "case {case_idx} mul");
            assert_eq!(core.div(&a, &b), big.div(&a, &b), "case {case_idx} div");
            assert_eq!(
                core.cmp_exact(&a, &b),
                big.cmp_exact(&a, &b),
                "case {case_idx} cmp"
            );
            let ia = ExactRatio::from_i128(n1, 1).unwrap();
            let ib = ExactRatio::from_i128(n2, 1).unwrap();
            assert_eq!(
                core.floor_div_mod(&ia, &ib),
                big.floor_div_mod(&ia, &ib),
                "case {case_idx} floor_div_mod"
            );
        }
        let over = ExactRatio::new(format!("1{}", "0".repeat(45)), "1").unwrap();
        let one = ExactRatio::from_i128(1, 1).unwrap();
        assert!(matches!(
            core.add(&over, &one),
            Err(ExactError::Overflow(_))
        ));
        assert!(big.add(&over, &one).is_ok());
        let big_neg = ExactRatio::new(format!("-1{}", "0".repeat(45)), "1").unwrap();
        let big_three = ExactRatio::from_i128(3, 1).unwrap();
        let (q, r) = big.floor_div_mod(&big_neg, &big_three).unwrap();
        let recon = big.add(&big.mul(&q, &big_three).unwrap(), &r).unwrap();
        assert_eq!(recon, big_neg);
        assert_eq!(r, ExactRatio::from_i128(2, 1).unwrap());
    }
}
