use std::collections::BTreeMap;

use tla_sema::ontology_lean_ir::{LeanBinOp, LeanExpr, LeanType, LeanUnOp};

use super::lia_cert::IndLit;

#[derive(Debug, Clone)]
pub(super) struct LinForm {
    pub(super) coeffs: BTreeMap<String, i128>,
    pub(super) constant: i128,
}

impl LinForm {
    pub(super) fn constant(c: i128) -> Self {
        Self {
            coeffs: BTreeMap::new(),
            constant: c,
        }
    }

    pub(super) fn var(name: String) -> Self {
        let mut coeffs = BTreeMap::new();
        coeffs.insert(name, 1);
        Self {
            coeffs,
            constant: 0,
        }
    }

    pub(super) fn add(&self, other: &Self) -> Option<Self> {
        let mut coeffs = self.coeffs.clone();
        for (k, &v) in &other.coeffs {
            let next = coeffs.get(k).copied().unwrap_or(0).checked_add(v)?;
            if next == 0 {
                coeffs.remove(k);
            } else {
                coeffs.insert(k.clone(), next);
            }
        }
        Some(Self {
            coeffs,
            constant: self.constant.checked_add(other.constant)?,
        })
    }

    pub(super) fn neg(&self) -> Option<Self> {
        let mut coeffs = BTreeMap::new();
        for (k, &v) in &self.coeffs {
            coeffs.insert(k.clone(), v.checked_neg()?);
        }
        Some(Self {
            coeffs,
            constant: self.constant.checked_neg()?,
        })
    }

    pub(super) fn sub(&self, other: &Self) -> Option<Self> {
        self.add(&other.neg()?)
    }

    pub(super) fn scale(&self, f: i128) -> Option<Self> {
        if f == 0 {
            return Some(Self::constant(0));
        }
        let mut coeffs = BTreeMap::new();
        for (k, &v) in &self.coeffs {
            coeffs.insert(k.clone(), v.checked_mul(f)?);
        }
        Some(Self {
            coeffs,
            constant: self.constant.checked_mul(f)?,
        })
    }
}

pub(super) fn to_linear(expr: &LeanExpr) -> Option<LinForm> {
    match expr {
        LeanExpr::IntLit(v) => Some(LinForm::constant(i128::from(*v))),
        LeanExpr::StateVar {
            name,
            primed,
            ty: LeanType::Int,
        } => {
            let key = if *primed {
                format!("{name}'")
            } else {
                name.clone()
            };
            Some(LinForm::var(key))
        }
        LeanExpr::ConstRef {
            name,
            ty: LeanType::Int,
        } => Some(LinForm::var(format!("const:{name}"))),
        LeanExpr::Unary {
            op: LeanUnOp::Neg,
            arg,
        } => to_linear(arg)?.neg(),
        LeanExpr::Binary { op, lhs, rhs } => {
            let l = to_linear(lhs)?;
            let r = to_linear(rhs)?;
            match op {
                LeanBinOp::Add => l.add(&r),
                LeanBinOp::Sub => l.sub(&r),
                LeanBinOp::Mul => {
                    if l.coeffs.is_empty() {
                        r.scale(l.constant)
                    } else if r.coeffs.is_empty() {
                        l.scale(r.constant)
                    } else {
                        None
                    }
                }
                _ => None,
            }
        }
        _ => None,
    }
}

pub(super) fn form_le_zero(form: LinForm, offset: i128) -> Option<IndLit> {
    let bound = offset.checked_sub(form.constant)?;
    Some(IndLit::IntLe {
        coeffs: form.coeffs,
        bound,
    })
}

pub(super) fn term_key(expr: &LeanExpr) -> Option<(String, LeanType)> {
    match expr {
        LeanExpr::StateVar { name, primed, ty } => {
            let key = if *primed {
                format!("{name}'")
            } else {
                name.clone()
            };
            Some((key, *ty))
        }
        LeanExpr::ConstRef { name, ty } => Some((format!("const:{name}"), *ty)),
        _ => None,
    }
}

pub(super) fn has_unsupported_node(expr: &LeanExpr) -> bool {
    match expr {
        LeanExpr::Quant { .. } | LeanExpr::BoundVar { .. } => true,
        LeanExpr::Unary { arg, .. } => has_unsupported_node(arg),
        LeanExpr::Binary { op, lhs, rhs } => {
            if matches!(op, LeanBinOp::Div | LeanBinOp::Mod) {
                return true;
            }
            if *op == LeanBinOp::Mul && to_linear(expr).is_none() {
                return true;
            }
            has_unsupported_node(lhs) || has_unsupported_node(rhs)
        }
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => {
            has_unsupported_node(cond)
                || has_unsupported_node(then_expr)
                || has_unsupported_node(else_expr)
        }
        _ => false,
    }
}

pub(super) fn collect_terms(expr: &LeanExpr, out: &mut BTreeMap<String, LeanType>) {
    match expr {
        LeanExpr::StateVar { name, primed, ty } => {
            let key = if *primed {
                format!("{name}'")
            } else {
                name.clone()
            };
            out.insert(key, *ty);
        }
        LeanExpr::ConstRef { name, ty } => {
            out.insert(format!("const:{name}"), *ty);
        }
        LeanExpr::Unary { arg, .. } => collect_terms(arg, out),
        LeanExpr::Binary { lhs, rhs, .. } => {
            collect_terms(lhs, out);
            collect_terms(rhs, out);
        }
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => {
            collect_terms(cond, out);
            collect_terms(then_expr, out);
            collect_terms(else_expr, out);
        }
        LeanExpr::Quant { domain, body, .. } => {
            if let Some(d) = domain {
                collect_terms(d, out);
            }
            collect_terms(body, out);
        }
        _ => {}
    }
}

pub(super) fn inline_consts(
    expr: &LeanExpr,
    const_values: &BTreeMap<String, LeanExpr>,
) -> LeanExpr {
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
