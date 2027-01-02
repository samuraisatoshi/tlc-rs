pub mod bool_cnf;
pub mod cert_render;
pub mod cti;
pub mod gap;
mod gap_bfs;
pub mod lia_cert;
mod lin_form;
pub mod smt2;
pub mod solver;
#[cfg(test)]
mod tests;

use tla_sema::audit::ModelConfig;
use tla_sema::graph::Nid;
use tla_sema::ontology_extract::extract_spec_ontology;
use tla_sema::ontology_lean_ir::{LeanExpr, LeanFormulaStatus};
use tla_sema::sema::Sema;

use self::cti::CtiWitness;
use self::solver::{check_obligation, ObligationCert, ObligationOutcome};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InductiveStatus {
    Proved,
    Refuted,
    Inconclusive,
    Refused,
}

impl InductiveStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            InductiveStatus::Proved => "INDUCTIVE_PROVED",
            InductiveStatus::Refuted => "INDUCTIVE_REFUTED",
            InductiveStatus::Inconclusive => "INDUCTIVE_INCONCLUSIVE",
            InductiveStatus::Refused => "REFUSED",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObligationKind {
    Init,
    Step,
}

impl ObligationKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ObligationKind::Init => "init",
            ObligationKind::Step => "step",
        }
    }
}

#[derive(Debug, Clone)]
pub struct InductiveObligationReport {
    pub kind: ObligationKind,
    pub invariant: String,
    pub status: InductiveStatus,
    pub reason: String,
    pub cert: Option<ObligationCert>,
    pub cti: Option<CtiWitness>,
}

#[derive(Debug, Clone)]
pub struct InductiveReport {
    pub status: InductiveStatus,
    pub why: String,
    pub variables: Vec<String>,
    pub constants: Vec<String>,
    pub invariants: Vec<String>,
    pub obligations: Vec<InductiveObligationReport>,
    pub smt2: String,
}

impl InductiveReport {
    pub fn proved_count(&self) -> usize {
        self.obligations
            .iter()
            .filter(|o| o.status == InductiveStatus::Proved)
            .count()
    }

    pub fn refuted_count(&self) -> usize {
        self.obligations
            .iter()
            .filter(|o| o.status == InductiveStatus::Refuted)
            .count()
    }

    pub fn inconclusive_count(&self) -> usize {
        self.obligations
            .iter()
            .filter(|o| o.status == InductiveStatus::Inconclusive)
            .count()
    }
}

pub fn prime_expr(expr: &LeanExpr) -> LeanExpr {
    match expr {
        LeanExpr::StateVar { name, ty, .. } => LeanExpr::StateVar {
            name: name.clone(),
            primed: true,
            ty: *ty,
        },
        LeanExpr::Unary { op, arg } => LeanExpr::Unary {
            op: *op,
            arg: Box::new(prime_expr(arg)),
        },
        LeanExpr::Binary { op, lhs, rhs } => LeanExpr::Binary {
            op: *op,
            lhs: Box::new(prime_expr(lhs)),
            rhs: Box::new(prime_expr(rhs)),
        },
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => LeanExpr::Ite {
            cond: Box::new(prime_expr(cond)),
            then_expr: Box::new(prime_expr(then_expr)),
            else_expr: Box::new(prime_expr(else_expr)),
        },
        LeanExpr::Quant {
            kind,
            var,
            ty,
            domain,
            body,
        } => LeanExpr::Quant {
            kind: *kind,
            var: var.clone(),
            ty: *ty,
            domain: domain.as_ref().map(|d| Box::new(prime_expr(d))),
            body: Box::new(prime_expr(body)),
        },
        _ => expr.clone(),
    }
}

pub fn check_inductive(sema: &mut Sema, root_mod: Nid, config: &ModelConfig) -> InductiveReport {
    let module_name = sema.module(root_mod).name.to_string();
    let graph = extract_spec_ontology(sema, root_mod, Some(config));
    if config.invariants.is_empty() {
        return InductiveReport {
            status: InductiveStatus::Refused,
            why: "--tlcrs-inductive requires at least one INVARIANT in the .cfg file.".to_string(),
            variables: graph.variables,
            constants: graph.constants,
            invariants: Vec::new(),
            obligations: Vec::new(),
            smt2: String::new(),
        };
    }
    let Some(sem) = graph.lean_semantics else {
        return InductiveReport {
            status: InductiveStatus::Inconclusive,
            why: "No semantic model extracted for inductive check.".to_string(),
            variables: graph.variables,
            constants: graph.constants,
            invariants: graph.invariants,
            obligations: Vec::new(),
            smt2: String::new(),
        };
    };
    if sem.init.is_none() || sem.next.is_none() {
        return InductiveReport {
            status: InductiveStatus::Refused,
            why: "--tlcrs-inductive requires both Init and Next (or SPECIFICATION).".to_string(),
            variables: graph.variables,
            constants: graph.constants,
            invariants: graph.invariants,
            obligations: Vec::new(),
            smt2: String::new(),
        };
    }
    let mut assumes = Vec::new();
    let mut all_assumes_ok = true;
    for a in &sem.assumes {
        match a {
            LeanFormulaStatus::Translated(e) => assumes.push(e),
            LeanFormulaStatus::Opaque(_) => all_assumes_ok = false,
        }
    }
    let mut translated_invs = Vec::new();
    let mut opaque_invs = Vec::new();
    for inv_name in &graph.invariants {
        match sem.invariants.get(inv_name) {
            Some(LeanFormulaStatus::Translated(expr)) => {
                translated_invs.push((inv_name.clone(), expr.clone()));
            }
            Some(LeanFormulaStatus::Opaque(reason)) => {
                opaque_invs.push((inv_name.clone(), reason.clone()));
            }
            None => opaque_invs.push((inv_name.clone(), "unresolved invariant".to_string())),
        }
    }
    let all_invs_ok = opaque_invs.is_empty();
    let smt2 = smt2::emit_smt2(&module_name, &sem, &translated_invs);
    let allow_refute = all_assumes_ok && all_invs_ok;
    let mut obligations = Vec::new();

    for (inv_name, inv_expr) in &translated_invs {
        match &sem.init {
            Some(LeanFormulaStatus::Translated(init_expr)) => {
                let mut prems = assumes.clone();
                prems.push(init_expr);
                let label = format!("init:{inv_name}");
                let outcome =
                    check_obligation(&label, &prems, inv_expr, &sem.const_values, allow_refute);
                obligations.push(into_report(ObligationKind::Init, inv_name, outcome));
            }
            Some(LeanFormulaStatus::Opaque(reason)) => {
                obligations.push(opaque_report(ObligationKind::Init, inv_name, reason));
            }
            None => {}
        }
        match &sem.next {
            Some(LeanFormulaStatus::Translated(next_expr)) => {
                let mut prems = assumes.clone();
                for (_, inv_p) in &translated_invs {
                    prems.push(inv_p);
                }
                prems.push(next_expr);
                let primed = prime_expr(inv_expr);
                let label = format!("step:{inv_name}");
                let outcome =
                    check_obligation(&label, &prems, &primed, &sem.const_values, allow_refute);
                obligations.push(into_report(ObligationKind::Step, inv_name, outcome));
            }
            Some(LeanFormulaStatus::Opaque(reason)) => {
                obligations.push(opaque_report(ObligationKind::Step, inv_name, reason));
            }
            None => {}
        }
    }
    for (inv_name, reason) in opaque_invs {
        obligations.push(opaque_report(ObligationKind::Init, &inv_name, &reason));
        obligations.push(opaque_report(ObligationKind::Step, &inv_name, &reason));
    }

    let (status, why) = summarize_status(&obligations);
    InductiveReport {
        status,
        why,
        variables: graph.variables,
        constants: graph.constants,
        invariants: graph.invariants,
        obligations,
        smt2,
    }
}

fn into_report(
    kind: ObligationKind,
    inv: &str,
    outcome: ObligationOutcome,
) -> InductiveObligationReport {
    match outcome {
        ObligationOutcome::Proved(cert) => InductiveObligationReport {
            kind,
            invariant: inv.to_string(),
            status: InductiveStatus::Proved,
            reason: "verified certificate".to_string(),
            cert: Some(cert),
            cti: None,
        },
        ObligationOutcome::Refuted(wit) => InductiveObligationReport {
            kind,
            invariant: inv.to_string(),
            status: InductiveStatus::Refuted,
            reason: format!("CTI: {}", wit.summary_line()),
            cert: None,
            cti: Some(wit),
        },
        ObligationOutcome::Inconclusive(reason) => InductiveObligationReport {
            kind,
            invariant: inv.to_string(),
            status: InductiveStatus::Inconclusive,
            reason,
            cert: None,
            cti: None,
        },
    }
}

fn opaque_report(kind: ObligationKind, inv: &str, reason: &str) -> InductiveObligationReport {
    InductiveObligationReport {
        kind,
        invariant: inv.to_string(),
        status: InductiveStatus::Inconclusive,
        reason: format!("opaque formula: {reason}"),
        cert: None,
        cti: None,
    }
}

fn summarize_status(obligations: &[InductiveObligationReport]) -> (InductiveStatus, String) {
    if obligations.is_empty() {
        return (
            InductiveStatus::Inconclusive,
            "No inductive obligations were generated.".to_string(),
        );
    }
    if let Some(bad) = obligations
        .iter()
        .find(|o| o.status == InductiveStatus::Refuted)
    {
        return (
            InductiveStatus::Refuted,
            format!(
                "Obligation {}:{} refuted with verified CTI ({}).",
                bad.kind.as_str(),
                bad.invariant,
                bad.reason
            ),
        );
    }
    if let Some(inc) = obligations
        .iter()
        .find(|o| o.status == InductiveStatus::Inconclusive)
    {
        return (
            InductiveStatus::Inconclusive,
            format!(
                "Obligation {}:{} inconclusive ({}).",
                inc.kind.as_str(),
                inc.invariant,
                inc.reason
            ),
        );
    }
    (
        InductiveStatus::Proved,
        format!(
            "All {} inductive obligations proved with verified certificates.",
            obligations.len()
        ),
    )
}
