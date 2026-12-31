use std::collections::BTreeMap;

use tla_sema::ontology_lean_ir::{LeanBinOp, LeanExpr, LeanType, LeanUnOp};

use crate::cdcl_oracle::CdclOracle;
use crate::proof_cert::SatProofCert;
use crate::witness_port::{CertifiedSatVerdict, Clause, Literal, WitnessOraclePort};

use super::cti::{verify_cti, CtiWitness, ScalarVal};

pub enum BoolCheckResult {
    Proved(SatProofCert),
    Refuted(CtiWitness),
    Inconclusive,
}

pub fn is_pure_bool(expr: &LeanExpr) -> bool {
    match expr {
        LeanExpr::BoolLit(_) => true,
        LeanExpr::StateVar { ty, .. } | LeanExpr::ConstRef { ty, .. } => *ty == LeanType::Bool,
        LeanExpr::Unary {
            op: LeanUnOp::Not,
            arg,
        } => is_pure_bool(arg),
        LeanExpr::Binary { op, lhs, rhs } => {
            matches!(
                op,
                LeanBinOp::And
                    | LeanBinOp::Or
                    | LeanBinOp::Implies
                    | LeanBinOp::Iff
                    | LeanBinOp::Eq
                    | LeanBinOp::Ne
            ) && is_pure_bool(lhs)
                && is_pure_bool(rhs)
        }
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => is_pure_bool(cond) && is_pure_bool(then_expr) && is_pure_bool(else_expr),
        _ => false,
    }
}

struct Tseitin {
    next_var: u32,
    term_vars: BTreeMap<String, u32>,
    clauses: Vec<Clause>,
    true_var: Option<u32>,
}

impl Tseitin {
    fn new() -> Self {
        Self {
            next_var: 1,
            term_vars: BTreeMap::new(),
            clauses: Vec::new(),
            true_var: None,
        }
    }

    fn fresh(&mut self) -> u32 {
        let v = self.next_var;
        self.next_var += 1;
        v
    }

    fn const_true(&mut self) -> u32 {
        if let Some(v) = self.true_var {
            return v;
        }
        let v = self.fresh();
        self.clauses.push(Clause(vec![Literal::pos(v)]));
        self.true_var = Some(v);
        v
    }

    fn term_var(&mut self, key: String) -> u32 {
        if let Some(&v) = self.term_vars.get(&key) {
            return v;
        }
        let v = self.fresh();
        self.term_vars.insert(key, v);
        v
    }

    fn encode(&mut self, expr: &LeanExpr) -> Option<u32> {
        match expr {
            LeanExpr::BoolLit(true) => Some(self.const_true()),
            LeanExpr::BoolLit(false) => {
                let t = self.const_true();
                let f = self.fresh();
                self.clauses
                    .push(Clause(vec![Literal::neg(f), Literal::neg(t)]));
                self.clauses
                    .push(Clause(vec![Literal::pos(f), Literal::pos(t)]));
                Some(f)
            }
            LeanExpr::StateVar { name, primed, .. } => {
                let key = if *primed {
                    format!("{name}'")
                } else {
                    name.clone()
                };
                Some(self.term_var(key))
            }
            LeanExpr::ConstRef { name, .. } => Some(self.term_var(format!("const:{name}"))),
            LeanExpr::Unary {
                op: LeanUnOp::Not,
                arg,
            } => {
                let a = self.encode(arg)?;
                let g = self.fresh();
                self.clauses
                    .push(Clause(vec![Literal::neg(g), Literal::neg(a)]));
                self.clauses
                    .push(Clause(vec![Literal::pos(g), Literal::pos(a)]));
                Some(g)
            }
            LeanExpr::Binary { op, lhs, rhs } => {
                let a = self.encode(lhs)?;
                let b = self.encode(rhs)?;
                let g = self.fresh();
                match op {
                    LeanBinOp::And => {
                        self.clauses
                            .push(Clause(vec![Literal::neg(g), Literal::pos(a)]));
                        self.clauses
                            .push(Clause(vec![Literal::neg(g), Literal::pos(b)]));
                        self.clauses.push(Clause(vec![
                            Literal::pos(g),
                            Literal::neg(a),
                            Literal::neg(b),
                        ]));
                    }
                    LeanBinOp::Or => {
                        self.clauses
                            .push(Clause(vec![Literal::pos(g), Literal::neg(a)]));
                        self.clauses
                            .push(Clause(vec![Literal::pos(g), Literal::neg(b)]));
                        self.clauses.push(Clause(vec![
                            Literal::neg(g),
                            Literal::pos(a),
                            Literal::pos(b),
                        ]));
                    }
                    LeanBinOp::Implies => {
                        self.clauses
                            .push(Clause(vec![Literal::pos(g), Literal::pos(a)]));
                        self.clauses
                            .push(Clause(vec![Literal::pos(g), Literal::neg(b)]));
                        self.clauses.push(Clause(vec![
                            Literal::neg(g),
                            Literal::neg(a),
                            Literal::pos(b),
                        ]));
                    }
                    LeanBinOp::Iff | LeanBinOp::Eq => {
                        self.clauses.push(Clause(vec![
                            Literal::neg(g),
                            Literal::neg(a),
                            Literal::pos(b),
                        ]));
                        self.clauses.push(Clause(vec![
                            Literal::neg(g),
                            Literal::pos(a),
                            Literal::neg(b),
                        ]));
                        self.clauses.push(Clause(vec![
                            Literal::pos(g),
                            Literal::pos(a),
                            Literal::pos(b),
                        ]));
                        self.clauses.push(Clause(vec![
                            Literal::pos(g),
                            Literal::neg(a),
                            Literal::neg(b),
                        ]));
                    }
                    LeanBinOp::Ne => {
                        self.clauses.push(Clause(vec![
                            Literal::neg(g),
                            Literal::pos(a),
                            Literal::pos(b),
                        ]));
                        self.clauses.push(Clause(vec![
                            Literal::neg(g),
                            Literal::neg(a),
                            Literal::neg(b),
                        ]));
                        self.clauses.push(Clause(vec![
                            Literal::pos(g),
                            Literal::neg(a),
                            Literal::pos(b),
                        ]));
                        self.clauses.push(Clause(vec![
                            Literal::pos(g),
                            Literal::pos(a),
                            Literal::neg(b),
                        ]));
                    }
                    _ => return None,
                }
                Some(g)
            }
            LeanExpr::Ite {
                cond,
                then_expr,
                else_expr,
            } => {
                let c = self.encode(cond)?;
                let t = self.encode(then_expr)?;
                let e = self.encode(else_expr)?;
                let g = self.fresh();
                self.clauses.push(Clause(vec![
                    Literal::neg(g),
                    Literal::neg(c),
                    Literal::pos(t),
                ]));
                self.clauses.push(Clause(vec![
                    Literal::neg(g),
                    Literal::pos(c),
                    Literal::pos(e),
                ]));
                self.clauses.push(Clause(vec![
                    Literal::pos(g),
                    Literal::neg(c),
                    Literal::neg(t),
                ]));
                self.clauses.push(Clause(vec![
                    Literal::pos(g),
                    Literal::pos(c),
                    Literal::neg(e),
                ]));
                Some(g)
            }
            _ => None,
        }
    }
}

pub fn check_pure_bool(
    label: &str,
    premises: &[&LeanExpr],
    conclusion: &LeanExpr,
    allow_refute: bool,
) -> BoolCheckResult {
    if !is_pure_bool(conclusion) || !premises.iter().all(|p| is_pure_bool(p)) {
        return BoolCheckResult::Inconclusive;
    }
    let mut enc = Tseitin::new();
    for premise in premises {
        let Some(v) = enc.encode(premise) else {
            return BoolCheckResult::Inconclusive;
        };
        enc.clauses.push(Clause(vec![Literal::pos(v)]));
    }
    let Some(c_var) = enc.encode(conclusion) else {
        return BoolCheckResult::Inconclusive;
    };
    enc.clauses.push(Clause(vec![Literal::neg(c_var)]));
    match CdclOracle.solve_certified(&enc.clauses) {
        CertifiedSatVerdict::Unsat(mut cert) => {
            cert.label = label.to_string();
            BoolCheckResult::Proved(cert)
        }
        CertifiedSatVerdict::Sat(model) => {
            if !allow_refute {
                return BoolCheckResult::Inconclusive;
            }
            let mut wit = CtiWitness::default();
            for (term, &var) in &enc.term_vars {
                let val = model
                    .binary_search_by_key(&var, |l| l.var)
                    .ok()
                    .map(|idx| model[idx].positive)
                    .unwrap_or(false);
                wit.set_term(term, ScalarVal::Bool(val));
            }
            if verify_cti(premises, conclusion, &wit) {
                BoolCheckResult::Refuted(wit)
            } else {
                BoolCheckResult::Inconclusive
            }
        }
        CertifiedSatVerdict::Unknown(_) => BoolCheckResult::Inconclusive,
    }
}
