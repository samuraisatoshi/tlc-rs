use std::cmp::Ordering;

use crate::exact_num::{ExactError, ExactNumberPort, ExactRatio};

const OVERFLOW_MSG: &str =
    "exact i128 overflow; arbitrary-precision BigRational adapter is not installed";

pub struct CoreI128Exact;

#[derive(Clone, Copy)]
struct Rat128 {
    neg: bool,
    num: u128,
    den: u128,
}

impl Rat128 {
    fn from_ratio(value: &ExactRatio) -> Result<Self, ExactError> {
        let (n_neg, num) = parse_signed_u128(value.numerator())?;
        let (d_neg, den) = parse_signed_u128(value.denominator())?;
        if den == 0 {
            return Err(ExactError::DivisionByZero);
        }
        Ok(Self::reduce(n_neg != d_neg, num, den))
    }

    fn reduce(neg: bool, num: u128, den: u128) -> Self {
        if num == 0 {
            return Self {
                neg: false,
                num: 0,
                den: 1,
            };
        }
        let g = gcd_u128(num, den);
        Self {
            neg,
            num: num / g,
            den: den / g,
        }
    }

    fn to_ratio(self) -> Result<ExactRatio, ExactError> {
        let num = format_signed_i128(self.neg, self.num)?;
        let den = format_signed_i128(false, self.den)?;
        ExactRatio::new(num, den)
    }

    fn negate(self) -> Self {
        if self.num == 0 {
            self
        } else {
            Self {
                neg: !self.neg,
                num: self.num,
                den: self.den,
            }
        }
    }

    fn add(self, other: Self) -> Result<Self, ExactError> {
        let g = gcd_u128(self.den, other.den);
        let d_left = self.den / g;
        let d_right = other.den / g;
        let lhs = self.num.checked_mul(d_right).ok_or_else(overflow_err)?;
        let rhs = other.num.checked_mul(d_left).ok_or_else(overflow_err)?;
        let den = d_left.checked_mul(other.den).ok_or_else(overflow_err)?;
        let (neg, num) = if self.neg == other.neg {
            let sum = lhs.checked_add(rhs).ok_or_else(overflow_err)?;
            (self.neg, sum)
        } else if lhs >= rhs {
            (self.neg, lhs - rhs)
        } else {
            (other.neg, rhs - lhs)
        };
        Ok(Self::reduce(neg, num, den))
    }

    fn mul(self, other: Self) -> Result<Self, ExactError> {
        if self.num == 0 || other.num == 0 {
            return Ok(Self {
                neg: false,
                num: 0,
                den: 1,
            });
        }
        let g1 = gcd_u128(self.num, other.den);
        let g2 = gcd_u128(other.num, self.den);
        let num = (self.num / g1)
            .checked_mul(other.num / g2)
            .ok_or_else(overflow_err)?;
        let den = (self.den / g2)
            .checked_mul(other.den / g1)
            .ok_or_else(overflow_err)?;
        Ok(Self::reduce(self.neg != other.neg, num, den))
    }

    fn cmp_exact(self, other: Self) -> Ordering {
        if self.num == 0 && other.num == 0 {
            return Ordering::Equal;
        }
        if self.neg != other.neg {
            return if self.neg {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        let lhs = mul_u128_wide(self.num, other.den);
        let rhs = mul_u128_wide(other.num, self.den);
        let mag = lhs.cmp(&rhs);
        if self.neg {
            mag.reverse()
        } else {
            mag
        }
    }
}

impl ExactNumberPort for CoreI128Exact {
    fn normalize(&self, value: &ExactRatio) -> Result<ExactRatio, ExactError> {
        Rat128::from_ratio(value)?.to_ratio()
    }

    fn add(&self, left: &ExactRatio, right: &ExactRatio) -> Result<ExactRatio, ExactError> {
        Rat128::from_ratio(left)?
            .add(Rat128::from_ratio(right)?)?
            .to_ratio()
    }

    fn sub(&self, left: &ExactRatio, right: &ExactRatio) -> Result<ExactRatio, ExactError> {
        Rat128::from_ratio(left)?
            .add(Rat128::from_ratio(right)?.negate())?
            .to_ratio()
    }

    fn mul(&self, left: &ExactRatio, right: &ExactRatio) -> Result<ExactRatio, ExactError> {
        Rat128::from_ratio(left)?
            .mul(Rat128::from_ratio(right)?)?
            .to_ratio()
    }

    fn div(&self, left: &ExactRatio, right: &ExactRatio) -> Result<ExactRatio, ExactError> {
        let r = Rat128::from_ratio(right)?;
        if r.num == 0 {
            return Err(ExactError::DivisionByZero);
        }
        let inv = Rat128 {
            neg: r.neg,
            num: r.den,
            den: r.num,
        };
        Rat128::from_ratio(left)?.mul(inv)?.to_ratio()
    }

    fn cmp_exact(&self, left: &ExactRatio, right: &ExactRatio) -> Result<Ordering, ExactError> {
        Ok(Rat128::from_ratio(left)?.cmp_exact(Rat128::from_ratio(right)?))
    }

    fn floor_div_mod(
        &self,
        left: &ExactRatio,
        right: &ExactRatio,
    ) -> Result<(ExactRatio, ExactRatio), ExactError> {
        let a = Rat128::from_ratio(left)?;
        let b = Rat128::from_ratio(right)?;
        if b.num == 0 {
            return Err(ExactError::DivisionByZero);
        }
        if a.den != 1 || b.den != 1 {
            return Err(ExactError::InvalidInput(
                "integer division requires integer operands".to_string(),
            ));
        }
        let mut q_mag = a.num / b.num;
        let mut r_mag = a.num % b.num;
        let q_neg = a.neg != b.neg && q_mag != 0;
        let r_neg;
        if r_mag != 0 && a.neg != b.neg {
            q_mag = q_mag.checked_add(1).ok_or_else(overflow_err)?;
            r_mag = b.num - r_mag;
            r_neg = b.neg;
            let final_q_neg = q_mag != 0;
            return Ok((
                Rat128::reduce(final_q_neg, q_mag, 1).to_ratio()?,
                Rat128::reduce(r_neg, r_mag, 1).to_ratio()?,
            ));
        }
        r_neg = a.neg && r_mag != 0;
        Ok((
            Rat128::reduce(q_neg, q_mag, 1).to_ratio()?,
            Rat128::reduce(r_neg, r_mag, 1).to_ratio()?,
        ))
    }
}

fn overflow_err() -> ExactError {
    ExactError::Overflow(OVERFLOW_MSG.to_string())
}

fn parse_signed_u128(text: &str) -> Result<(bool, u128), ExactError> {
    let (neg, digits) = if let Some(rest) = text.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = text.strip_prefix('+') {
        (false, rest)
    } else {
        (false, text)
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ExactError::InvalidInput(
            "invalid integer rational component".to_string(),
        ));
    }
    let val = digits.parse::<u128>().map_err(|_| overflow_err())?;
    let max_pos = i128::MAX as u128;
    let max_neg = max_pos + 1;
    if (!neg && val > max_pos) || (neg && val > max_neg) {
        return Err(overflow_err());
    }
    Ok((val != 0 && neg, val))
}

fn format_signed_i128(neg: bool, mag: u128) -> Result<String, ExactError> {
    if mag == 0 {
        return Ok("0".to_string());
    }
    let max_pos = i128::MAX as u128;
    let max_neg = max_pos + 1;
    if !neg && mag > max_pos {
        return Err(overflow_err());
    }
    if neg && mag > max_neg {
        return Err(overflow_err());
    }
    if neg {
        Ok(format!("-{mag}"))
    } else {
        Ok(mag.to_string())
    }
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn mul_u128_wide(a: u128, b: u128) -> (u128, u128) {
    let mask = (1u128 << 64) - 1;
    let a_lo = a & mask;
    let a_hi = a >> 64;
    let b_lo = b & mask;
    let b_hi = b >> 64;

    let p0 = a_lo * b_lo;
    let p1 = a_lo * b_hi;
    let p2 = a_hi * b_lo;
    let p3 = a_hi * b_hi;

    let mid = (p0 >> 64) + (p1 & mask) + (p2 & mask);
    let lo = (p0 & mask) | ((mid & mask) << 64);
    let hi = p3 + (p1 >> 64) + (p2 >> 64) + (mid >> 64);
    (hi, lo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_i128_handles_gcd_i128_min_and_overflow_fail_closed() {
        let ops = CoreI128Exact;
        let min_r = ExactRatio::from_i128(i128::MIN, 1).unwrap();
        let neg_one = ExactRatio::from_i128(-1, 1).unwrap();
        assert!(matches!(
            ops.mul(&min_r, &neg_one),
            Err(ExactError::Overflow(_))
        ));
        let max_r = ExactRatio::from_i128(i128::MAX, 1).unwrap();
        let one = ExactRatio::from_i128(1, 1).unwrap();
        assert!(matches!(
            ops.add(&max_r, &one),
            Err(ExactError::Overflow(_))
        ));
        let a = ExactRatio::from_i128(i128::MAX, i128::MAX - 1).unwrap();
        let b = ExactRatio::from_i128(i128::MAX - 1, i128::MAX - 2).unwrap();
        assert_eq!(ops.cmp_exact(&a, &b).unwrap(), Ordering::Less);
        assert_eq!(
            ops.normalize(&ExactRatio::from_i128(-6, -9).unwrap())
                .unwrap(),
            ExactRatio::from_i128(2, 3).unwrap()
        );
        let (q, r) = ops
            .floor_div_mod(
                &ExactRatio::from_i128(-7, 1).unwrap(),
                &ExactRatio::from_i128(3, 1).unwrap(),
            )
            .unwrap();
        assert_eq!(q, ExactRatio::from_i128(-3, 1).unwrap());
        assert_eq!(r, ExactRatio::from_i128(2, 1).unwrap());
        let (q2, r2) = ops
            .floor_div_mod(
                &ExactRatio::from_i128(7, 1).unwrap(),
                &ExactRatio::from_i128(-3, 1).unwrap(),
            )
            .unwrap();
        assert_eq!(q2, ExactRatio::from_i128(-3, 1).unwrap());
        assert_eq!(r2, ExactRatio::from_i128(-2, 1).unwrap());
        assert!(matches!(
            ops.floor_div_mod(&min_r, &neg_one),
            Err(ExactError::Overflow(_))
        ));
        assert_eq!(
            ops.floor_div_mod(&one, &ExactRatio::from_i128(0, 1).unwrap()),
            Err(ExactError::DivisionByZero)
        );
    }
}
