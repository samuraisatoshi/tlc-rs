use std::collections::{BTreeMap, BTreeSet};

use crate::ontology_lean_atoms::{atom_to_dnf, branch_is_unsat, var_term, Lit};
use crate::ontology_lean_ir::{LeanBinOp, LeanExpr, LeanType, LeanUnOp};

const MAX_BRANCHES: usize = 64;
const MAX_DEPTH: usize = 32;

pub(crate) fn can_auto_discharge(
    premises: &[&LeanExpr],
    conclusion: &LeanExpr,
    const_values: &BTreeMap<String, LeanExpr>,
    symbolic_consts: &BTreeSet<String>,
) -> bool {
    if conclusion.has_symbolic_const(symbolic_consts)
        || premises
            .iter()
            .any(|p| p.has_symbolic_const(symbolic_consts))
    {
        return false;
    }
    let mut branches = vec![Vec::<Lit>::new()];
    for premise in premises {
        let inlined = inline_consts(premise, const_values);
        if has_rejected_node(&inlined) || !expand_into(&inlined, true, 0, &mut branches) {
            return false;
        }
    }
    let concl = inline_consts(conclusion, const_values);
    if has_rejected_node(&concl) || !expand_into(&concl, false, 0, &mut branches) {
        return false;
    }
    branches.iter().all(|b| branch_is_unsat(b))
}

fn inline_consts(expr: &LeanExpr, const_values: &BTreeMap<String, LeanExpr>) -> LeanExpr {
    match expr {
        LeanExpr::ConstRef { name, .. } => const_values
            .get(name)
            .cloned()
            .unwrap_or_else(|| expr.clone()),
        LeanExpr::Unary { op, arg } => LeanExpr::Unary {
            op: *op,
            arg: Box::new(inline_consts(arg, const_values)),
        },
        LeanExpr::Binary { op, lhs, rhs } => LeanExpr::Binary {
            op: *op,
            lhs: Box::new(inline_consts(lhs, const_values)),
            rhs: Box::new(inline_consts(rhs, const_values)),
        },
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => LeanExpr::Ite {
            cond: Box::new(inline_consts(cond, const_values)),
            then_expr: Box::new(inline_consts(then_expr, const_values)),
            else_expr: Box::new(inline_consts(else_expr, const_values)),
        },
        _ => expr.clone(),
    }
}

fn has_rejected_node(expr: &LeanExpr) -> bool {
    match expr {
        LeanExpr::Quant { .. } | LeanExpr::BoundVar { .. } => true,
        LeanExpr::Unary { arg, .. } => has_rejected_node(arg),
        LeanExpr::Binary { op, lhs, rhs } => {
            matches!(op, LeanBinOp::Div | LeanBinOp::Mod)
                || has_rejected_node(lhs)
                || has_rejected_node(rhs)
        }
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => {
            has_rejected_node(cond) || has_rejected_node(then_expr) || has_rejected_node(else_expr)
        }
        _ => false,
    }
}

fn expand_into(expr: &LeanExpr, pos: bool, depth: usize, branches: &mut Vec<Vec<Lit>>) -> bool {
    if depth > MAX_DEPTH || branches.is_empty() || branches.len() > MAX_BRANCHES {
        return false;
    }
    match expr {
        LeanExpr::BoolLit(b) => {
            let eff = if pos { *b } else { !*b };
            if !eff {
                for br in branches.iter_mut() {
                    br.push(Lit::False);
                }
            }
            true
        }
        LeanExpr::Unary {
            op: LeanUnOp::Not,
            arg,
        } => expand_into(arg, !pos, depth + 1, branches),
        LeanExpr::Binary {
            op: LeanBinOp::And,
            lhs,
            rhs,
        } => {
            if pos {
                expand_into(lhs, true, depth + 1, branches)
                    && expand_into(rhs, true, depth + 1, branches)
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
                expand_into(lhs, false, depth + 1, branches)
                    && expand_into(rhs, false, depth + 1, branches)
            }
        }
        LeanExpr::Binary {
            op: LeanBinOp::Implies,
            lhs,
            rhs,
        } => {
            if pos {
                true
            } else {
                expand_into(lhs, true, depth + 1, branches)
                    && expand_into(rhs, false, depth + 1, branches)
            }
        }
        LeanExpr::Binary {
            op: LeanBinOp::Iff,
            lhs,
            rhs,
        } => {
            if pos {
                true
            } else {
                let mut left = branches.clone();
                let mut right = branches.clone();
                if !expand_into(lhs, true, depth + 1, &mut left)
                    || !expand_into(rhs, false, depth + 1, &mut left)
                    || !expand_into(lhs, false, depth + 1, &mut right)
                    || !expand_into(rhs, true, depth + 1, &mut right)
                {
                    return false;
                }
                merge_branches(left, right, branches)
            }
        }
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } if expr.infer_type() == Some(LeanType::Bool) => {
            let mut left = branches.clone();
            let mut right = branches.clone();
            if !expand_into(cond, true, depth + 1, &mut left)
                || !expand_into(then_expr, pos, depth + 1, &mut left)
                || !expand_into(cond, false, depth + 1, &mut right)
                || !expand_into(else_expr, pos, depth + 1, &mut right)
            {
                return false;
            }
            merge_branches(left, right, branches)
        }
        LeanExpr::Binary { op, lhs, rhs } => {
            if let Some((cond, t, e, on_lhs)) = extract_first_ite(lhs, rhs) {
                let br_t = LeanExpr::Binary {
                    op: *op,
                    lhs: Box::new(if on_lhs { t.clone() } else { (**lhs).clone() }),
                    rhs: Box::new(if on_lhs { (**rhs).clone() } else { t }),
                };
                let br_e = LeanExpr::Binary {
                    op: *op,
                    lhs: Box::new(if on_lhs { e.clone() } else { (**lhs).clone() }),
                    rhs: Box::new(if on_lhs { (**rhs).clone() } else { e }),
                };
                let mut left = branches.clone();
                let mut right = branches.clone();
                if !expand_into(&cond, true, depth + 1, &mut left)
                    || !expand_into(&br_t, pos, depth + 1, &mut left)
                    || !expand_into(&cond, false, depth + 1, &mut right)
                    || !expand_into(&br_e, pos, depth + 1, &mut right)
                {
                    return false;
                }
                return merge_branches(left, right, branches);
            }
            let atom_lits = atom_to_dnf(op, lhs, rhs, pos);
            append_dnf(branches, atom_lits)
        }
        LeanExpr::StateVar {
            name,
            primed,
            ty: LeanType::Bool,
        } => {
            let term = var_term(name, *primed);
            let lit = if pos {
                Lit::BoolIs(term, true)
            } else {
                Lit::BoolNot(term, true)
            };
            for br in branches.iter_mut() {
                br.push(lit.clone());
            }
            true
        }
        _ => true,
    }
}

fn split_or(
    lhs: &LeanExpr,
    lpos: bool,
    rhs: &LeanExpr,
    rpos: bool,
    depth: usize,
    branches: &mut Vec<Vec<Lit>>,
) -> bool {
    let mut left = branches.clone();
    let mut right = branches.clone();
    if !expand_into(lhs, lpos, depth, &mut left) || !expand_into(rhs, rpos, depth, &mut right) {
        return false;
    }
    merge_branches(left, right, branches)
}

fn merge_branches(mut left: Vec<Vec<Lit>>, right: Vec<Vec<Lit>>, out: &mut Vec<Vec<Lit>>) -> bool {
    left.extend(right);
    if left.len() > MAX_BRANCHES {
        return false;
    }
    *out = left;
    true
}

fn append_dnf(branches: &mut Vec<Vec<Lit>>, atom_dnf: Vec<Vec<Lit>>) -> bool {
    let mut next = Vec::new();
    for br in branches.iter() {
        for add in &atom_dnf {
            if next.len() >= MAX_BRANCHES {
                return false;
            }
            let mut merged = br.clone();
            merged.extend(add.iter().cloned());
            next.push(merged);
        }
    }
    *branches = next;
    true
}

fn extract_first_ite(
    lhs: &LeanExpr,
    rhs: &LeanExpr,
) -> Option<(LeanExpr, LeanExpr, LeanExpr, bool)> {
    if let LeanExpr::Ite {
        cond,
        then_expr,
        else_expr,
    } = lhs
    {
        return Some((
            (**cond).clone(),
            (**then_expr).clone(),
            (**else_expr).clone(),
            true,
        ));
    }
    if let LeanExpr::Ite {
        cond,
        then_expr,
        else_expr,
    } = rhs
    {
        return Some((
            (**cond).clone(),
            (**then_expr).clone(),
            (**else_expr).clone(),
            false,
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn int_var(name: &str, primed: bool) -> LeanExpr {
        LeanExpr::StateVar {
            name: name.to_string(),
            primed,
            ty: LeanType::Int,
        }
    }

    fn bool_var(name: &str, primed: bool) -> LeanExpr {
        LeanExpr::StateVar {
            name: name.to_string(),
            primed,
            ty: LeanType::Bool,
        }
    }

    fn bin(op: LeanBinOp, lhs: LeanExpr, rhs: LeanExpr) -> LeanExpr {
        LeanExpr::Binary {
            op,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        }
    }

    #[test]
    fn proves_inductive_int_and_bool_and_rejects_counterexample() {
        let init = bin(
            LeanBinOp::And,
            bin(LeanBinOp::Eq, int_var("x", false), LeanExpr::IntLit(0)),
            bin(
                LeanBinOp::Eq,
                bool_var("b", false),
                LeanExpr::BoolLit(false),
            ),
        );
        let inv = bin(
            LeanBinOp::And,
            bin(
                LeanBinOp::Or,
                bin(LeanBinOp::Eq, int_var("x", false), LeanExpr::IntLit(0)),
                bin(LeanBinOp::Eq, int_var("x", false), LeanExpr::IntLit(1)),
            ),
            bin(
                LeanBinOp::Or,
                bin(LeanBinOp::Eq, bool_var("b", false), LeanExpr::BoolLit(true)),
                bin(
                    LeanBinOp::Eq,
                    bool_var("b", false),
                    LeanExpr::BoolLit(false),
                ),
            ),
        );
        assert!(can_auto_discharge(
            &[&init],
            &inv,
            &BTreeMap::new(),
            &BTreeSet::new()
        ));
        let bad_inv = bin(LeanBinOp::Eq, int_var("x", false), LeanExpr::IntLit(1));
        assert!(!can_auto_discharge(
            &[&init],
            &bad_inv,
            &BTreeMap::new(),
            &BTreeSet::new()
        ));
    }

    #[test]
    fn rejects_symbolic_div_and_positive_implies() {
        let sym = BTreeSet::from(["N".to_string()]);
        let c = LeanExpr::ConstRef {
            name: "N".to_string(),
            ty: LeanType::Int,
        };
        let p = bin(LeanBinOp::Eq, int_var("x", false), c.clone());
        let q = bin(LeanBinOp::Le, int_var("x", false), c);
        assert!(!can_auto_discharge(&[&p], &q, &BTreeMap::new(), &sym));

        let pos_imp = bin(
            LeanBinOp::Implies,
            LeanExpr::BoolLit(true),
            bin(LeanBinOp::Eq, int_var("x", false), LeanExpr::IntLit(0)),
        );
        let goal = bin(LeanBinOp::Eq, int_var("x", false), LeanExpr::IntLit(0));
        assert!(!can_auto_discharge(
            &[&pos_imp],
            &goal,
            &BTreeMap::new(),
            &BTreeSet::new()
        ));
    }
}
