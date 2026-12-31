use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LeanType {
    Int,
    Bool,
    Str,
}

impl LeanType {
    pub fn lean_name(self) -> &'static str {
        match self {
            LeanType::Int => "Int",
            LeanType::Bool => "Bool",
            LeanType::Str => "String",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeanUnOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeanBinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    Implies,
    Iff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeanQuantKind {
    Forall,
    Exists,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeanExpr {
    IntLit(i64),
    BoolLit(bool),
    StrLit(String),
    StateVar {
        name: String,
        primed: bool,
        ty: LeanType,
    },
    ConstRef {
        name: String,
        ty: LeanType,
    },
    BoundVar {
        name: String,
        ty: LeanType,
    },
    Unary {
        op: LeanUnOp,
        arg: Box<LeanExpr>,
    },
    Binary {
        op: LeanBinOp,
        lhs: Box<LeanExpr>,
        rhs: Box<LeanExpr>,
    },
    Ite {
        cond: Box<LeanExpr>,
        then_expr: Box<LeanExpr>,
        else_expr: Box<LeanExpr>,
    },
    Quant {
        kind: LeanQuantKind,
        var: String,
        ty: LeanType,
        domain: Option<Box<LeanExpr>>,
        body: Box<LeanExpr>,
    },
}

impl LeanExpr {
    pub fn and_all(mut exprs: Vec<LeanExpr>) -> LeanExpr {
        if exprs.is_empty() {
            return LeanExpr::BoolLit(true);
        }
        let mut iter = exprs.drain(..);
        let first = iter.next().unwrap_or(LeanExpr::BoolLit(true));
        iter.fold(first, |acc, rhs| LeanExpr::Binary {
            op: LeanBinOp::And,
            lhs: Box::new(acc),
            rhs: Box::new(rhs),
        })
    }

    pub fn or_all(mut exprs: Vec<LeanExpr>) -> LeanExpr {
        if exprs.is_empty() {
            return LeanExpr::BoolLit(false);
        }
        let mut iter = exprs.drain(..);
        let first = iter.next().unwrap_or(LeanExpr::BoolLit(false));
        iter.fold(first, |acc, rhs| LeanExpr::Binary {
            op: LeanBinOp::Or,
            lhs: Box::new(acc),
            rhs: Box::new(rhs),
        })
    }

    pub fn infer_type(&self) -> Option<LeanType> {
        match self {
            LeanExpr::IntLit(_) => Some(LeanType::Int),
            LeanExpr::BoolLit(_) => Some(LeanType::Bool),
            LeanExpr::StrLit(_) => Some(LeanType::Str),
            LeanExpr::StateVar { ty, .. }
            | LeanExpr::ConstRef { ty, .. }
            | LeanExpr::BoundVar { ty, .. } => Some(*ty),
            LeanExpr::Unary { op, .. } => match op {
                LeanUnOp::Neg => Some(LeanType::Int),
                LeanUnOp::Not => Some(LeanType::Bool),
            },
            LeanExpr::Binary { op, .. } => match op {
                LeanBinOp::Add
                | LeanBinOp::Sub
                | LeanBinOp::Mul
                | LeanBinOp::Div
                | LeanBinOp::Mod => Some(LeanType::Int),
                LeanBinOp::Eq
                | LeanBinOp::Ne
                | LeanBinOp::Lt
                | LeanBinOp::Le
                | LeanBinOp::Gt
                | LeanBinOp::Ge
                | LeanBinOp::And
                | LeanBinOp::Or
                | LeanBinOp::Implies
                | LeanBinOp::Iff => Some(LeanType::Bool),
            },
            LeanExpr::Ite { then_expr, .. } => then_expr.infer_type(),
            LeanExpr::Quant { .. } => Some(LeanType::Bool),
        }
    }

    pub fn substitute_vars(
        &self,
        map: &BTreeMap<String, LeanExpr>,
        primed_map: &BTreeMap<String, LeanExpr>,
    ) -> LeanExpr {
        match self {
            LeanExpr::StateVar { name, primed, .. } => {
                let target = if *primed { primed_map } else { map };
                target.get(name).cloned().unwrap_or_else(|| self.clone())
            }
            LeanExpr::Unary { op, arg } => LeanExpr::Unary {
                op: *op,
                arg: Box::new(arg.substitute_vars(map, primed_map)),
            },
            LeanExpr::Binary { op, lhs, rhs } => LeanExpr::Binary {
                op: *op,
                lhs: Box::new(lhs.substitute_vars(map, primed_map)),
                rhs: Box::new(rhs.substitute_vars(map, primed_map)),
            },
            LeanExpr::Ite {
                cond,
                then_expr,
                else_expr,
            } => LeanExpr::Ite {
                cond: Box::new(cond.substitute_vars(map, primed_map)),
                then_expr: Box::new(then_expr.substitute_vars(map, primed_map)),
                else_expr: Box::new(else_expr.substitute_vars(map, primed_map)),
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
                domain: domain
                    .as_ref()
                    .map(|d| Box::new(d.substitute_vars(map, primed_map))),
                body: Box::new(body.substitute_vars(map, primed_map)),
            },
            _ => self.clone(),
        }
    }

    pub fn collect_consts(&self, out: &mut BTreeSet<String>) {
        match self {
            LeanExpr::ConstRef { name, .. } => {
                out.insert(name.clone());
            }
            LeanExpr::Unary { arg, .. } => arg.collect_consts(out),
            LeanExpr::Binary { lhs, rhs, .. } => {
                lhs.collect_consts(out);
                rhs.collect_consts(out);
            }
            LeanExpr::Ite {
                cond,
                then_expr,
                else_expr,
            } => {
                cond.collect_consts(out);
                then_expr.collect_consts(out);
                else_expr.collect_consts(out);
            }
            LeanExpr::Quant { domain, body, .. } => {
                if let Some(d) = domain {
                    d.collect_consts(out);
                }
                body.collect_consts(out);
            }
            _ => {}
        }
    }

    pub fn has_symbolic_const(&self, symbolic: &BTreeSet<String>) -> bool {
        match self {
            LeanExpr::ConstRef { name, .. } => symbolic.contains(name),
            LeanExpr::Unary { arg, .. } => arg.has_symbolic_const(symbolic),
            LeanExpr::Binary { lhs, rhs, .. } => {
                lhs.has_symbolic_const(symbolic) || rhs.has_symbolic_const(symbolic)
            }
            LeanExpr::Ite {
                cond,
                then_expr,
                else_expr,
            } => {
                cond.has_symbolic_const(symbolic)
                    || then_expr.has_symbolic_const(symbolic)
                    || else_expr.has_symbolic_const(symbolic)
            }
            LeanExpr::Quant { domain, body, .. } => {
                domain
                    .as_ref()
                    .is_some_and(|d| d.has_symbolic_const(symbolic))
                    || body.has_symbolic_const(symbolic)
            }
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeanFormulaStatus {
    Translated(LeanExpr),
    Opaque(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeanRefinementMap {
    pub abstract_spec: String,
    pub alias: Option<String>,
    pub abs_variables: Vec<(String, LeanType)>,
    pub abs_init: LeanFormulaStatus,
    pub abs_next: LeanFormulaStatus,
    pub subst_map: BTreeMap<String, LeanFormulaStatus>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LeanSpecSemantics {
    pub var_types: BTreeMap<String, LeanType>,
    pub untranslatable_vars: BTreeSet<String>,
    pub const_types: BTreeMap<String, LeanType>,
    pub const_values: BTreeMap<String, LeanExpr>,
    pub symbolic_consts: BTreeSet<String>,
    pub assumes: Vec<LeanFormulaStatus>,
    pub init: Option<LeanFormulaStatus>,
    pub next: Option<LeanFormulaStatus>,
    pub invariants: BTreeMap<String, LeanFormulaStatus>,
    pub refinement_maps: Vec<LeanRefinementMap>,
}
