use std::cmp::Ordering;
use std::str::FromStr;

use num_bigint::BigInt;
use num_rational::BigRational;
use tla_check::witness_port::{Clause, Literal, SatVerdict, WitnessOraclePort};
use tla_value::exact_num::{ExactError, ExactNumberPort, ExactRatio};
use varisat::{ExtendFormula, Lit, Solver};

pub struct VarisatOracle;

impl WitnessOraclePort for VarisatOracle {
    fn solve(&self, clauses: &[Clause]) -> SatVerdict {
        let mut solver = Solver::new();
        for clause in clauses {
            let mut lits = Vec::with_capacity(clause.0.len());
            for lit in &clause.0 {
                let dimacs = match dimacs_of(*lit) {
                    Ok(value) => value,
                    Err(msg) => return SatVerdict::Unknown(msg),
                };
                lits.push(Lit::from_dimacs(dimacs));
            }
            solver.add_clause(&lits);
        }
        match solver.solve() {
            Ok(true) => {
                let model = solver
                    .model()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|lit| {
                        let dimacs = lit.to_dimacs();
                        if dimacs > 0 {
                            Literal::pos(dimacs as u32)
                        } else {
                            Literal::neg((-dimacs) as u32)
                        }
                    })
                    .collect();
                SatVerdict::Sat(model)
            }
            Ok(false) => SatVerdict::Unsat,
            Err(err) => SatVerdict::Unknown(err.to_string()),
        }
    }
}

fn dimacs_of(lit: Literal) -> Result<isize, String> {
    if lit.var == 0 {
        return Err("literal variable index must be >= 1".to_string());
    }
    let var = isize::try_from(lit.var)
        .map_err(|_| "literal variable index exceeds platform isize range".to_string())?;
    if lit.positive {
        Ok(var)
    } else {
        Ok(-var)
    }
}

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
    fn varisat_oracle_distinguishes_sat_and_unsat() {
        let oracle = VarisatOracle;
        let sat = oracle.solve(&[
            Clause(vec![Literal::pos(1), Literal::pos(2)]),
            Clause(vec![Literal::neg(1)]),
        ]);
        match sat {
            SatVerdict::Sat(model) => {
                assert!(model.contains(&Literal::neg(1)));
                assert!(model.contains(&Literal::pos(2)));
            }
            other => panic!("expected Sat, got {other:?}"),
        }
        let unsat = oracle.solve(&[Clause(vec![Literal::pos(1)]), Clause(vec![Literal::neg(1)])]);
        assert_eq!(unsat, SatVerdict::Unsat);
        let invalid = oracle.solve(&[Clause(vec![Literal::pos(0)])]);
        assert_eq!(
            invalid,
            SatVerdict::Unknown("literal variable index must be >= 1".to_string())
        );
    }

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
    }
}
