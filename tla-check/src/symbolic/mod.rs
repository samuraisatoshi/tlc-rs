pub mod bmc_kind;
pub mod dbm;
pub mod pdr;
#[cfg(test)]
mod tests;
pub mod unroll;

use std::collections::BTreeMap;

use tla_sema::audit::ModelConfig;
use tla_sema::graph::Nid;
use tla_sema::ontology_extract::extract_spec_ontology;
use tla_sema::ontology_lean_ir::{LeanExpr, LeanFormulaStatus};
use tla_sema::sema::Sema;

use crate::inductive::cti::ScalarVal;
use crate::inductive::smt2;
use crate::inductive::solver::ObligationCert;

use self::bmc_kind::{run_bmc_and_kinduction, BmcKindOutcome};
use self::dbm::{try_verify_clock_zones, DbmOutcome};
use self::pdr::{run_ic3_pdr, PdrOutcome};

pub const DEFAULT_SYMBOLIC_DEPTH: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SymbolicConfig {
    pub max_depth: usize,
}

impl Default for SymbolicConfig {
    fn default() -> Self {
        Self {
            max_depth: DEFAULT_SYMBOLIC_DEPTH,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolicStatus {
    Proved,
    Refuted,
    Inconclusive,
    Refused,
}

impl SymbolicStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            SymbolicStatus::Proved => "SYMBOLIC_PROVED",
            SymbolicStatus::Refuted => "SYMBOLIC_REFUTED",
            SymbolicStatus::Inconclusive => "SYMBOLIC_INCONCLUSIVE",
            SymbolicStatus::Refused => "REFUSED",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolicMethod {
    ClockDbm,
    KInduction,
    Bmc,
    Ic3Pdr,
    None,
}

impl SymbolicMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            SymbolicMethod::ClockDbm => "clock_dbm",
            SymbolicMethod::KInduction => "k_induction",
            SymbolicMethod::Bmc => "bmc",
            SymbolicMethod::Ic3Pdr => "ic3_pdr",
            SymbolicMethod::None => "none",
        }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolicInvariantReport {
    pub invariant: String,
    pub status: SymbolicStatus,
    pub method: SymbolicMethod,
    pub depth: usize,
    pub reason: String,
    pub trace: Vec<BTreeMap<String, ScalarVal>>,
}

#[derive(Debug, Clone)]
pub struct SymbolicReport {
    pub status: SymbolicStatus,
    pub why: String,
    pub variables: Vec<String>,
    pub invariants: Vec<String>,
    pub results: Vec<SymbolicInvariantReport>,
    pub smt2: String,
}

pub fn check_symbolic(
    sema: &mut Sema,
    root: Nid,
    cfg: &ModelConfig,
    sym_cfg: SymbolicConfig,
) -> SymbolicReport {
    let graph = extract_spec_ontology(sema, root, Some(cfg));
    let module_name = if graph.module_name.is_empty() {
        "Spec".to_string()
    } else {
        graph.module_name.clone()
    };
    if graph.invariants.is_empty() {
        return SymbolicReport {
            status: SymbolicStatus::Refused,
            why: "--tlcrs-engine=symbolic requires at least one INVARIANT in the .cfg file."
                .to_string(),
            variables: graph.variables,
            invariants: Vec::new(),
            results: Vec::new(),
            smt2: String::new(),
        };
    }
    let Some(sem) = graph.lean_semantics else {
        return SymbolicReport {
            status: SymbolicStatus::Inconclusive,
            why: "No semantic model extracted for symbolic check.".to_string(),
            variables: graph.variables,
            invariants: graph.invariants,
            results: Vec::new(),
            smt2: String::new(),
        };
    };
    let (init_expr, next_expr) = match (&sem.init, &sem.next) {
        (Some(LeanFormulaStatus::Translated(i)), Some(LeanFormulaStatus::Translated(n))) => {
            (i.clone(), n.clone())
        }
        (Some(LeanFormulaStatus::Opaque(r)), _) => {
            return SymbolicReport {
                status: SymbolicStatus::Inconclusive,
                why: format!("Opaque Init formula: {r}"),
                variables: graph.variables,
                invariants: graph.invariants,
                results: Vec::new(),
                smt2: String::new(),
            };
        }
        (_, Some(LeanFormulaStatus::Opaque(r))) => {
            return SymbolicReport {
                status: SymbolicStatus::Inconclusive,
                why: format!("Opaque Next formula: {r}"),
                variables: graph.variables,
                invariants: graph.invariants,
                results: Vec::new(),
                smt2: String::new(),
            };
        }
        _ => {
            return SymbolicReport {
                status: SymbolicStatus::Refused,
                why: "--tlcrs-engine=symbolic requires both Init and Next (or SPECIFICATION)."
                    .to_string(),
                variables: graph.variables,
                invariants: graph.invariants,
                results: Vec::new(),
                smt2: String::new(),
            };
        }
    };
    let mut translated_invs = Vec::new();
    let mut opaque_invs = Vec::new();
    for inv_name in &graph.invariants {
        match sem.invariants.get(inv_name) {
            Some(LeanFormulaStatus::Translated(e)) => {
                translated_invs.push((inv_name.clone(), e.clone()));
            }
            Some(LeanFormulaStatus::Opaque(r)) => {
                opaque_invs.push((inv_name.clone(), r.clone()));
            }
            None => opaque_invs.push((inv_name.clone(), "unresolved invariant".to_string())),
        }
    }
    let smt2 = smt2::emit_smt2(&module_name, &sem, &translated_invs);
    let mut results = Vec::new();

    for (inv_name, inv_expr) in &translated_invs {
        results.push(check_single_invariant(
            inv_name,
            &init_expr,
            &next_expr,
            inv_expr,
            &graph.variables,
            &sem.const_values,
            sym_cfg.max_depth,
        ));
    }
    for (inv_name, reason) in opaque_invs {
        results.push(SymbolicInvariantReport {
            invariant: inv_name,
            status: SymbolicStatus::Inconclusive,
            method: SymbolicMethod::None,
            depth: 0,
            reason: format!("opaque invariant: {reason}"),
            trace: Vec::new(),
        });
    }

    let (status, why) = summarize_results(&results);
    SymbolicReport {
        status,
        why,
        variables: graph.variables,
        invariants: graph.invariants,
        results,
        smt2,
    }
}

fn record_certs(certs: Vec<ObligationCert>) {
    for cert in certs {
        if let ObligationCert::Sat(sat_cert) = cert {
            crate::engine::record_proof_cert(sat_cert);
        }
    }
}

fn check_single_invariant(
    inv_name: &str,
    init: &LeanExpr,
    next: &LeanExpr,
    inv: &LeanExpr,
    vars: &[String],
    consts: &BTreeMap<String, LeanExpr>,
    max_depth: usize,
) -> SymbolicInvariantReport {
    if let Some(dbm_out) = try_verify_clock_zones(init, next, inv, vars, consts) {
        return match dbm_out {
            DbmOutcome::Proved { zones } => SymbolicInvariantReport {
                invariant: inv_name.to_string(),
                status: SymbolicStatus::Proved,
                method: SymbolicMethod::ClockDbm,
                depth: zones,
                reason: format!("exact clock-zone DBM closed with {zones} zone(s)"),
                trace: Vec::new(),
            },
            DbmOutcome::Refuted { trace } => SymbolicInvariantReport {
                invariant: inv_name.to_string(),
                status: SymbolicStatus::Refuted,
                method: SymbolicMethod::ClockDbm,
                depth: trace.len().saturating_sub(1),
                reason: "clock-zone DBM found verified counterexample trace".to_string(),
                trace,
            },
        };
    }

    match run_bmc_and_kinduction(inv_name, init, next, inv, vars, consts, max_depth) {
        BmcKindOutcome::Proved { depth, certs } => {
            record_certs(certs);
            SymbolicInvariantReport {
                invariant: inv_name.to_string(),
                status: SymbolicStatus::Proved,
                method: SymbolicMethod::KInduction,
                depth,
                reason: format!("proved by {depth}-induction with verified certificates"),
                trace: Vec::new(),
            }
        }
        BmcKindOutcome::Refuted { depth, trace } => SymbolicInvariantReport {
            invariant: inv_name.to_string(),
            status: SymbolicStatus::Refuted,
            method: SymbolicMethod::Bmc,
            depth,
            reason: format!("verified BMC counterexample at depth {depth}"),
            trace,
        },
        BmcKindOutcome::Inconclusive {
            depth_reached,
            reason,
        } => {
            if let PdrOutcome::Proved {
                frame_depth,
                learned,
                certs,
            } = run_ic3_pdr(inv_name, init, next, inv, vars, consts)
            {
                record_certs(certs);
                return SymbolicInvariantReport {
                    invariant: inv_name.to_string(),
                    status: SymbolicStatus::Proved,
                    method: SymbolicMethod::Ic3Pdr,
                    depth: frame_depth,
                    reason: format!("proved by IC3-PDR with {} learned clause(s)", learned.len()),
                    trace: Vec::new(),
                };
            }
            SymbolicInvariantReport {
                invariant: inv_name.to_string(),
                status: SymbolicStatus::Inconclusive,
                method: SymbolicMethod::None,
                depth: depth_reached,
                reason,
                trace: Vec::new(),
            }
        }
    }
}

fn summarize_results(results: &[SymbolicInvariantReport]) -> (SymbolicStatus, String) {
    if results.is_empty() {
        return (
            SymbolicStatus::Inconclusive,
            "No symbolic obligations were generated.".to_string(),
        );
    }
    if let Some(bad) = results.iter().find(|r| r.status == SymbolicStatus::Refuted) {
        return (
            SymbolicStatus::Refuted,
            format!(
                "Invariant {} refuted via {} at depth {} ({}).",
                bad.invariant,
                bad.method.as_str(),
                bad.depth,
                bad.reason
            ),
        );
    }
    if let Some(inc) = results
        .iter()
        .find(|r| r.status == SymbolicStatus::Inconclusive)
    {
        return (
            SymbolicStatus::Inconclusive,
            format!("Invariant {} inconclusive ({}).", inc.invariant, inc.reason),
        );
    }
    (
        SymbolicStatus::Proved,
        format!(
            "All {} invariant(s) proved symbolically with verified certificates or closed DBM.",
            results.len()
        ),
    )
}
