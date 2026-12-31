use std::collections::BTreeMap;

use tla_sema::ontology_lean_ir::LeanExpr;

use crate::inductive::cti::ScalarVal;
use crate::inductive::solver::{check_obligation, ObligationCert, ObligationOutcome};

use super::unroll::{
    extract_trace_from_cti, rename_at_step, unroll_init_and_steps, verify_concrete_trace,
};

#[derive(Debug, Clone)]
pub enum BmcKindOutcome {
    Proved {
        depth: usize,
        certs: Vec<ObligationCert>,
    },
    Refuted {
        depth: usize,
        trace: Vec<BTreeMap<String, ScalarVal>>,
    },
    Inconclusive {
        depth_reached: usize,
        reason: String,
    },
}

pub fn run_bmc_and_kinduction(
    inv_name: &str,
    init: &LeanExpr,
    next: &LeanExpr,
    inv: &LeanExpr,
    vars: &[String],
    consts: &BTreeMap<String, LeanExpr>,
    max_depth: usize,
) -> BmcKindOutcome {
    let mut base_certs = Vec::new();
    for k in 0..=max_depth {
        let base_prems = unroll_init_and_steps(init, next, k);
        let prem_refs: Vec<&LeanExpr> = base_prems.iter().collect();
        let concl = rename_at_step(inv, k);
        let label = format!("bmc_base:{inv_name}:k={k}");
        match check_obligation(&label, &prem_refs, &concl, consts, true) {
            ObligationOutcome::Proved(cert) => {
                base_certs.push(cert);
            }
            ObligationOutcome::Refuted(cti) => {
                if let Some(trace) = extract_trace_from_cti(&cti, vars, k) {
                    if verify_concrete_trace(init, next, inv, consts, &trace) {
                        return BmcKindOutcome::Refuted { depth: k, trace };
                    }
                }
                return BmcKindOutcome::Inconclusive {
                    depth_reached: k,
                    reason: format!("BMC refutation at depth {k} could not be concretely verified"),
                };
            }
            ObligationOutcome::Inconclusive(reason) => {
                return BmcKindOutcome::Inconclusive {
                    depth_reached: k,
                    reason,
                };
            }
        }

        if k >= 1 {
            let mut step_prems = Vec::with_capacity(2 * k);
            for step in 0..k {
                step_prems.push(rename_at_step(inv, step));
                step_prems.push(rename_at_step(next, step));
            }
            let step_refs: Vec<&LeanExpr> = step_prems.iter().collect();
            let step_label = format!("kind_step:{inv_name}:k={k}");
            if let ObligationOutcome::Proved(step_cert) =
                check_obligation(&step_label, &step_refs, &concl, consts, false)
            {
                base_certs.push(step_cert);
                return BmcKindOutcome::Proved {
                    depth: k,
                    certs: base_certs,
                };
            }
        }
    }

    BmcKindOutcome::Inconclusive {
        depth_reached: max_depth,
        reason: format!("BMC and k-induction reached depth {max_depth} without proof or trace"),
    }
}
