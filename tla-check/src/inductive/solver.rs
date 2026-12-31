use std::collections::BTreeMap;

use tla_sema::ontology_lean_ir::{LeanBinOp, LeanExpr, LeanType, LeanUnOp};

use crate::proof_cert::SatProofCert;

use super::bool_cnf::{check_pure_bool, BoolCheckResult};
use super::cti::{synthesize_cti, CtiWitness};
use super::lia_cert::{prove_branch_unsat, verify_lia_cert, IndLit, LiaBranchCert};
use super::lin_form::{
    collect_terms, form_le_zero, has_unsupported_node, inline_consts, term_key, to_linear,
};

const MAX_BRANCHES: usize = 128;
const MAX_DEPTH: usize = 40;

#[derive(Debug, Clone)]
pub enum ObligationCert {
    Sat(SatProofCert),
    Lia(Vec<LiaBranchCert>),
}

#[derive(Debug, Clone)]
pub enum ObligationOutcome {
    Proved(ObligationCert),
    Refuted(CtiWitness),
    Inconclusive(String),
}

pub fn check_obligation(
    label: &str,
    premises: &[&LeanExpr],
    conclusion: &LeanExpr,
    const_values: &BTreeMap<String, LeanExpr>,
    allow_refute: bool,
) -> ObligationOutcome {
    let inlined_premises: Vec<LeanExpr> = premises
        .iter()
        .map(|p| inline_consts(p, const_values))
        .collect();
    let inlined_concl = inline_consts(conclusion, const_values);
    let prem_refs: Vec<&LeanExpr> = inlined_premises.iter().collect();

    if has_unsupported_node(&inlined_concl) || prem_refs.iter().any(|p| has_unsupported_node(p)) {
        return ObligationOutcome::Inconclusive(
            "obligation contains quantifiers, div/mod, or non-linear arithmetic".to_string(),
        );
    }

    match check_pure_bool(label, &prem_refs, &inlined_concl, allow_refute) {
        BoolCheckResult::Proved(cert) => {
            return ObligationOutcome::Proved(ObligationCert::Sat(cert))
        }
        BoolCheckResult::Refuted(wit) => return ObligationOutcome::Refuted(wit),
        BoolCheckResult::Inconclusive => {}
    }

    let mut all_terms = BTreeMap::new();
    for p in &prem_refs {
        collect_terms(p, &mut all_terms);
    }
    collect_terms(&inlined_concl, &mut all_terms);

    let mut branches = vec![Vec::<IndLit>::new()];
    for p in &prem_refs {
        if !expand_expr(p, true, 0, &mut branches) {
            return ObligationOutcome::Inconclusive(
                "DNF expansion exceeded bounds or encountered unsupported atom".to_string(),
            );
        }
    }
    if !expand_expr(&inlined_concl, false, 0, &mut branches) {
        return ObligationOutcome::Inconclusive(
            "DNF expansion exceeded bounds or encountered unsupported atom".to_string(),
        );
    }

    let mut certs = Vec::with_capacity(branches.len());
    for branch in &branches {
        if let Some(cert) = prove_branch_unsat(branch) {
            if verify_lia_cert(branch, &cert).is_err() {
                return ObligationOutcome::Inconclusive(
                    "generated LIA proof certificate failed verification".to_string(),
                );
            }
            certs.push(cert);
        } else {
            if allow_refute {
                if let Some(wit) = synthesize_cti(branch, &prem_refs, &inlined_concl, &all_terms) {
                    return ObligationOutcome::Refuted(wit);
                }
            }
            return ObligationOutcome::Inconclusive(
                "at least one DNF branch remained open without a verified CTI".to_string(),
            );
        }
    }
    ObligationOutcome::Proved(ObligationCert::Lia(certs))
}

fn expand_expr(expr: &LeanExpr, pos: bool, depth: usize, branches: &mut Vec<Vec<IndLit>>) -> bool {
    if depth > MAX_DEPTH || branches.is_empty() || branches.len() > MAX_BRANCHES {
        return false;
    }
    match expr {
        LeanExpr::BoolLit(b) => {
            if !(if pos { *b } else { !*b }) {
                for br in branches.iter_mut() {
                    br.push(IndLit::False);
                }
            }
            true
        }
        LeanExpr::StateVar {
            ty: LeanType::Bool, ..
        }
        | LeanExpr::ConstRef {
            ty: LeanType::Bool, ..
        } => {
            let Some((key, _)) = term_key(expr) else {
                return false;
            };
            for br in branches.iter_mut() {
                br.push(IndLit::BoolIs(key.clone(), pos));
            }
            true
        }
        LeanExpr::Unary {
            op: LeanUnOp::Not,
            arg,
        } => expand_expr(arg, !pos, depth + 1, branches),
        LeanExpr::Binary {
            op: LeanBinOp::And,
            lhs,
            rhs,
        } => {
            if pos {
                expand_expr(lhs, true, depth + 1, branches)
                    && expand_expr(rhs, true, depth + 1, branches)
            } else {
                split_or(lhs, false, rhs, false, depth + 1, branches)
            }
        }
        LeanExpr::Binary {
            op: LeanBinOp::Or,
            lhs,
            rhs,
        } => {
            if pos {
                split_or(lhs, true, rhs, true, depth + 1, branches)
            } else {
                expand_expr(lhs, false, depth + 1, branches)
                    && expand_expr(rhs, false, depth + 1, branches)
            }
        }
        LeanExpr::Binary {
            op: LeanBinOp::Implies,
            lhs,
            rhs,
        } => {
            if pos {
                split_or(lhs, false, rhs, true, depth + 1, branches)
            } else {
                expand_expr(lhs, true, depth + 1, branches)
                    && expand_expr(rhs, false, depth + 1, branches)
            }
        }
        LeanExpr::Binary {
            op: LeanBinOp::Iff,
            lhs,
            rhs,
        } => expand_iff(lhs, rhs, pos, depth + 1, branches),
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => {
            let mut left = branches.clone();
            let mut right = branches.clone();
            if !expand_expr(cond, true, depth + 1, &mut left)
                || !expand_expr(then_expr, pos, depth + 1, &mut left)
                || !expand_expr(cond, false, depth + 1, &mut right)
                || !expand_expr(else_expr, pos, depth + 1, &mut right)
            {
                return false;
            }
            merge_branches(left, right, branches)
        }
        LeanExpr::Binary { op, lhs, rhs } => expand_atom(*op, lhs, rhs, pos, depth + 1, branches),
        _ => false,
    }
}

fn merge_branches(
    mut left: Vec<Vec<IndLit>>,
    right: Vec<Vec<IndLit>>,
    out: &mut Vec<Vec<IndLit>>,
) -> bool {
    if left.len() + right.len() > MAX_BRANCHES {
        return false;
    }
    left.extend(right);
    *out = left;
    true
}

fn expand_iff(
    lhs: &LeanExpr,
    rhs: &LeanExpr,
    pos: bool,
    depth: usize,
    branches: &mut Vec<Vec<IndLit>>,
) -> bool {
    let mut a = branches.clone();
    let mut b = branches.clone();
    if !expand_expr(lhs, true, depth, &mut a)
        || !expand_expr(rhs, pos, depth, &mut a)
        || !expand_expr(lhs, false, depth, &mut b)
        || !expand_expr(rhs, !pos, depth, &mut b)
    {
        return false;
    }
    merge_branches(a, b, branches)
}

fn split_or(
    lhs: &LeanExpr,
    lpos: bool,
    rhs: &LeanExpr,
    rpos: bool,
    depth: usize,
    branches: &mut Vec<Vec<IndLit>>,
) -> bool {
    let mut a = branches.clone();
    let mut b = branches.clone();
    if !expand_expr(lhs, lpos, depth, &mut a) || !expand_expr(rhs, rpos, depth, &mut b) {
        return false;
    }
    merge_branches(a, b, branches)
}

fn expand_atom(
    op: LeanBinOp,
    lhs: &LeanExpr,
    rhs: &LeanExpr,
    pos: bool,
    depth: usize,
    branches: &mut Vec<Vec<IndLit>>,
) -> bool {
    if let LeanExpr::Ite {
        cond,
        then_expr,
        else_expr,
    } = lhs
    {
        let mut a = branches.clone();
        let mut b = branches.clone();
        if !expand_expr(cond, true, depth, &mut a)
            || !expand_atom(op, then_expr, rhs, pos, depth + 1, &mut a)
            || !expand_expr(cond, false, depth, &mut b)
            || !expand_atom(op, else_expr, rhs, pos, depth + 1, &mut b)
        {
            return false;
        }
        return merge_branches(a, b, branches);
    }
    if let LeanExpr::Ite {
        cond,
        then_expr,
        else_expr,
    } = rhs
    {
        let mut a = branches.clone();
        let mut b = branches.clone();
        if !expand_expr(cond, true, depth, &mut a)
            || !expand_atom(op, lhs, then_expr, pos, depth + 1, &mut a)
            || !expand_expr(cond, false, depth, &mut b)
            || !expand_atom(op, lhs, else_expr, pos, depth + 1, &mut b)
        {
            return false;
        }
        return merge_branches(a, b, branches);
    }
    let eff = if pos {
        op
    } else {
        match op {
            LeanBinOp::Eq => LeanBinOp::Ne,
            LeanBinOp::Ne => LeanBinOp::Eq,
            LeanBinOp::Lt => LeanBinOp::Ge,
            LeanBinOp::Le => LeanBinOp::Gt,
            LeanBinOp::Gt => LeanBinOp::Le,
            LeanBinOp::Ge => LeanBinOp::Lt,
            _ => return false,
        }
    };
    if lhs.infer_type() == Some(LeanType::Bool) || rhs.infer_type() == Some(LeanType::Bool) {
        return match eff {
            LeanBinOp::Eq => expand_iff(lhs, rhs, true, depth, branches),
            LeanBinOp::Ne => expand_iff(lhs, rhs, false, depth, branches),
            _ => false,
        };
    }
    if let (Some(l), Some(r)) = (to_linear(lhs), to_linear(rhs)) {
        return expand_linear_cmp(eff, l, r, branches);
    }
    if matches!(eff, LeanBinOp::Eq | LeanBinOp::Ne) {
        let eq = eff == LeanBinOp::Eq;
        let lit = match (lhs, rhs) {
            (LeanExpr::StrLit(a), LeanExpr::StrLit(b)) => {
                if (a == b) == eq {
                    IndLit::True
                } else {
                    IndLit::False
                }
            }
            (LeanExpr::StrLit(s), other) | (other, LeanExpr::StrLit(s)) => {
                let Some((k, LeanType::Str)) = term_key(other) else {
                    return false;
                };
                if eq {
                    IndLit::StrIs(k, s.clone())
                } else {
                    IndLit::StrNot(k, s.clone())
                }
            }
            _ => {
                let (Some((ka, ta)), Some((kb, tb))) = (term_key(lhs), term_key(rhs)) else {
                    return false;
                };
                if ta != tb {
                    return false;
                }
                if eq {
                    IndLit::TermEq(ka, kb)
                } else {
                    IndLit::TermNe(ka, kb)
                }
            }
        };
        for br in branches.iter_mut() {
            br.push(lit.clone());
        }
        return true;
    }
    false
}

fn expand_linear_cmp(
    eff: LeanBinOp,
    l: super::lin_form::LinForm,
    r: super::lin_form::LinForm,
    branches: &mut Vec<Vec<IndLit>>,
) -> bool {
    let (Some(diff), Some(rev)) = (l.sub(&r), r.sub(&l)) else {
        return false;
    };
    match eff {
        LeanBinOp::Le => {
            let Some(lit) = form_le_zero(diff, 0) else {
                return false;
            };
            push_all(branches, lit);
        }
        LeanBinOp::Lt => {
            let Some(lit) = form_le_zero(diff, -1) else {
                return false;
            };
            push_all(branches, lit);
        }
        LeanBinOp::Ge => {
            let Some(lit) = form_le_zero(rev, 0) else {
                return false;
            };
            push_all(branches, lit);
        }
        LeanBinOp::Gt => {
            let Some(lit) = form_le_zero(rev, -1) else {
                return false;
            };
            push_all(branches, lit);
        }
        LeanBinOp::Eq => {
            let (Some(l1), Some(l2)) = (form_le_zero(diff, 0), form_le_zero(rev, 0)) else {
                return false;
            };
            for br in branches.iter_mut() {
                br.push(l1.clone());
                br.push(l2.clone());
            }
        }
        LeanBinOp::Ne => {
            let (Some(l1), Some(l2)) = (form_le_zero(diff, -1), form_le_zero(rev, -1)) else {
                return false;
            };
            let mut a = branches.clone();
            let mut b = branches.clone();
            push_all(&mut a, l1);
            push_all(&mut b, l2);
            return merge_branches(a, b, branches);
        }
        _ => return false,
    }
    true
}

fn push_all(branches: &mut [Vec<IndLit>], lit: IndLit) {
    for br in branches.iter_mut() {
        br.push(lit.clone());
    }
}
