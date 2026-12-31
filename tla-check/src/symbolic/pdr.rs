use std::collections::BTreeMap;

use tla_sema::ontology_lean_ir::{LeanBinOp, LeanExpr, LeanType};

use crate::inductive::cti::ScalarVal;
use crate::inductive::prime_expr;
use crate::inductive::solver::{check_obligation, ObligationCert, ObligationOutcome};

use super::unroll::{const_map_to_scalars, eval_at_states, verify_concrete_trace};

const MAX_PDR_ROUNDS: usize = 12;
const MAX_LEARNED_CLAUSES: usize = 24;

#[derive(Debug, Clone)]
pub enum PdrOutcome {
    Proved {
        frame_depth: usize,
        learned: Vec<LeanExpr>,
        certs: Vec<ObligationCert>,
    },
    Refuted {
        trace: Vec<BTreeMap<String, ScalarVal>>,
    },
    Inconclusive(String),
}

pub fn run_ic3_pdr(
    inv_name: &str,
    init: &LeanExpr,
    next: &LeanExpr,
    inv: &LeanExpr,
    vars: &[String],
    consts: &BTreeMap<String, LeanExpr>,
) -> PdrOutcome {
    let init_label = format!("pdr_init:{inv_name}");
    match check_obligation(&init_label, &[init], inv, consts, true) {
        ObligationOutcome::Proved(_) => {}
        ObligationOutcome::Refuted(cti) => {
            let trace = vec![cti.pre_state];
            if verify_concrete_trace(init, next, inv, consts, &trace) {
                return PdrOutcome::Refuted { trace };
            }
            return PdrOutcome::Inconclusive("PDR initial CTI failed verification".to_string());
        }
        ObligationOutcome::Inconclusive(reason) => return PdrOutcome::Inconclusive(reason),
    }

    let cmap = const_map_to_scalars(consts);
    let mut learned: Vec<LeanExpr> = Vec::new();
    let candidates = generate_candidates(init, inv, vars, consts);
    let inv_prime = prime_expr(inv);

    for round in 0..MAX_PDR_ROUNDS {
        let mut frame = vec![inv.clone()];
        frame.extend(learned.iter().cloned());
        if let Some(certs) = verify_inductive_frame(inv_name, init, next, inv, &frame, consts) {
            return PdrOutcome::Proved {
                frame_depth: round + 1,
                learned,
                certs,
            };
        }

        let mut step_prems: Vec<&LeanExpr> = frame.iter().collect();
        step_prems.push(next);
        let step_label = format!("pdr_step:{inv_name}:r={round}");
        let bad_pre = match check_obligation(&step_label, &step_prems, &inv_prime, consts, true) {
            ObligationOutcome::Proved(_) => {
                if let Some(certs) =
                    verify_inductive_frame(inv_name, init, next, inv, &frame, consts)
                {
                    return PdrOutcome::Proved {
                        frame_depth: round + 1,
                        learned,
                        certs,
                    };
                }
                return PdrOutcome::Inconclusive(
                    "PDR step proved Inv' but full frame closure remained open".to_string(),
                );
            }
            ObligationOutcome::Refuted(cti) => cti.pre_state,
            ObligationOutcome::Inconclusive(reason) => return PdrOutcome::Inconclusive(reason),
        };

        if learned.len() >= MAX_LEARNED_CLAUSES {
            break;
        }
        let mut added = false;
        for cand in &candidates {
            if learned.contains(cand) {
                continue;
            }
            if eval_at_states(cand, &bad_pre, None, &cmap) != Some(ScalarVal::Bool(false)) {
                continue;
            }
            let init_ok = matches!(
                check_obligation("pdr_cand_init", &[init], cand, consts, false),
                ObligationOutcome::Proved(_)
            );
            if !init_ok {
                continue;
            }
            let cand_prime = prime_expr(cand);
            let mut c_prems: Vec<&LeanExpr> = frame.iter().collect();
            c_prems.push(cand);
            c_prems.push(next);
            let step_ok = matches!(
                check_obligation("pdr_cand_step", &c_prems, &cand_prime, consts, false),
                ObligationOutcome::Proved(_)
            );
            if step_ok {
                learned.push(cand.clone());
                added = true;
                break;
            }
        }
        if !added {
            return PdrOutcome::Inconclusive(format!(
                "IC3-PDR could not block CTI state after {round} round(s)"
            ));
        }
    }

    PdrOutcome::Inconclusive("IC3-PDR frame limit reached without inductive closure".to_string())
}

fn verify_inductive_frame(
    inv_name: &str,
    init: &LeanExpr,
    next: &LeanExpr,
    inv: &LeanExpr,
    frame: &[LeanExpr],
    consts: &BTreeMap<String, LeanExpr>,
) -> Option<Vec<ObligationCert>> {
    let f_expr = LeanExpr::and_all(frame.to_vec());
    let f_prime = prime_expr(&f_expr);
    let c_init = match check_obligation(
        &format!("pdr_close_init:{inv_name}"),
        &[init],
        &f_expr,
        consts,
        false,
    ) {
        ObligationOutcome::Proved(c) => c,
        _ => return None,
    };
    let mut step_prems: Vec<&LeanExpr> = frame.iter().collect();
    step_prems.push(next);
    let c_step = match check_obligation(
        &format!("pdr_close_step:{inv_name}"),
        &step_prems,
        &f_prime,
        consts,
        false,
    ) {
        ObligationOutcome::Proved(c) => c,
        _ => return None,
    };
    let c_inv = match check_obligation(
        &format!("pdr_close_inv:{inv_name}"),
        &[&f_expr],
        inv,
        consts,
        false,
    ) {
        ObligationOutcome::Proved(c) => c,
        _ => return None,
    };
    Some(vec![c_init, c_step, c_inv])
}

fn generate_candidates(
    init: &LeanExpr,
    inv: &LeanExpr,
    vars: &[String],
    consts: &BTreeMap<String, LeanExpr>,
) -> Vec<LeanExpr> {
    let mut out = Vec::new();
    let mut int_vars = Vec::new();
    let mut ints = vec![0i64];
    collect_int_lits(init, &mut ints);
    collect_int_lits(inv, &mut ints);
    for v in consts.values() {
        collect_int_lits(v, &mut ints);
    }
    ints.sort_unstable();
    ints.dedup();
    ints.truncate(6);

    for v in vars {
        if expr_uses_int_var(init, v) || expr_uses_int_var(inv, v) {
            int_vars.push(v.clone());
        }
    }
    let iv = |name: &str| LeanExpr::StateVar {
        name: name.to_string(),
        primed: false,
        ty: LeanType::Int,
    };
    for v in &int_vars {
        for &c in &ints {
            out.push(LeanExpr::Binary {
                op: LeanBinOp::Ge,
                lhs: Box::new(iv(v)),
                rhs: Box::new(LeanExpr::IntLit(c)),
            });
            out.push(LeanExpr::Binary {
                op: LeanBinOp::Le,
                lhs: Box::new(iv(v)),
                rhs: Box::new(LeanExpr::IntLit(c)),
            });
        }
    }
    for (i, a) in int_vars.iter().enumerate() {
        for b in int_vars.iter().skip(i + 1) {
            out.push(LeanExpr::Binary {
                op: LeanBinOp::Ge,
                lhs: Box::new(iv(a)),
                rhs: Box::new(iv(b)),
            });
            out.push(LeanExpr::Binary {
                op: LeanBinOp::Le,
                lhs: Box::new(iv(a)),
                rhs: Box::new(iv(b)),
            });
            out.push(LeanExpr::Binary {
                op: LeanBinOp::Eq,
                lhs: Box::new(iv(a)),
                rhs: Box::new(iv(b)),
            });
        }
    }
    out
}

fn collect_int_lits(expr: &LeanExpr, out: &mut Vec<i64>) {
    match expr {
        LeanExpr::IntLit(v) => out.push(*v),
        LeanExpr::Unary { arg, .. } => collect_int_lits(arg, out),
        LeanExpr::Binary { lhs, rhs, .. } => {
            collect_int_lits(lhs, out);
            collect_int_lits(rhs, out);
        }
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => {
            collect_int_lits(cond, out);
            collect_int_lits(then_expr, out);
            collect_int_lits(else_expr, out);
        }
        _ => {}
    }
}

fn expr_uses_int_var(expr: &LeanExpr, name: &str) -> bool {
    match expr {
        LeanExpr::StateVar {
            name: n,
            ty: LeanType::Int,
            ..
        } => n == name,
        LeanExpr::Unary { arg, .. } => expr_uses_int_var(arg, name),
        LeanExpr::Binary { lhs, rhs, .. } => {
            expr_uses_int_var(lhs, name) || expr_uses_int_var(rhs, name)
        }
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => {
            expr_uses_int_var(cond, name)
                || expr_uses_int_var(then_expr, name)
                || expr_uses_int_var(else_expr, name)
        }
        _ => false,
    }
}
