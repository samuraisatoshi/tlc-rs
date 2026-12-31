#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Literal {
    pub var: u32,
    pub positive: bool,
}

impl Literal {
    pub fn pos(var: u32) -> Self {
        Self {
            var,
            positive: true,
        }
    }

    pub fn neg(var: u32) -> Self {
        Self {
            var,
            positive: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clause(pub Vec<Literal>);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SatVerdict {
    Sat(Vec<Literal>),
    Unsat,
    Unknown(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CertifiedSatVerdict {
    Sat(Vec<Literal>),
    Unsat(crate::proof_cert::SatProofCert),
    Unknown(String),
}

pub trait WitnessOraclePort {
    fn solve(&self, clauses: &[Clause]) -> SatVerdict;

    fn solve_certified(&self, clauses: &[Clause]) -> CertifiedSatVerdict {
        match self.solve(clauses) {
            SatVerdict::Sat(model) => CertifiedSatVerdict::Sat(model),
            SatVerdict::Unsat => {
                CertifiedSatVerdict::Unknown("oracle does not emit proof certificates".to_string())
            }
            SatVerdict::Unknown(msg) => CertifiedSatVerdict::Unknown(msg),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_constructors_set_polarity() {
        let p = Literal::pos(3);
        let n = Literal::neg(3);
        assert_eq!(p.var, 3);
        assert!(p.positive);
        assert_eq!(n.var, 3);
        assert!(!n.positive);
    }
}
