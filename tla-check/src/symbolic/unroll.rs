use std::collections::BTreeMap;

use tla_sema::ontology_lean_ir::{LeanExpr, LeanQuantKind};

use crate::inductive::cti::{eval_scalar, CtiWitness, ScalarVal};

pub fn rename_at_step(expr: &LeanExpr, step: usize) -> LeanExpr {
    match expr {
        LeanExpr::StateVar { name, primed, ty } => {
            let idx = if *primed { step + 1 } else { step };
            LeanExpr::StateVar {
                name: format!("{name}@{idx}"),
                primed: false,
                ty: *ty,
            }
        }
        LeanExpr::Unary { op, arg } => LeanExpr::Unary {
            op: *op,
            arg: Box::new(rename_at_step(arg, step)),
        },
        LeanExpr::Binary { op, lhs, rhs } => LeanExpr::Binary {
            op: *op,
            lhs: Box::new(rename_at_step(lhs, step)),
            rhs: Box::new(rename_at_step(rhs, step)),
        },
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => LeanExpr::Ite {
            cond: Box::new(rename_at_step(cond, step)),
            then_expr: Box::new(rename_at_step(then_expr, step)),
            else_expr: Box::new(rename_at_step(else_expr, step)),
        },
        LeanExpr::Quant {
            kind,
            var,
            ty,
            domain,
            body,
        } => LeanExpr::Quant {
            kind: match kind {
                LeanQuantKind::Forall => LeanQuantKind::Forall,
                LeanQuantKind::Exists => LeanQuantKind::Exists,
            },
            var: var.clone(),
            ty: *ty,
            domain: domain.as_ref().map(|d| Box::new(rename_at_step(d, step))),
            body: Box::new(rename_at_step(body, step)),
        },
        other => other.clone(),
    }
}

pub fn unroll_init_and_steps(init: &LeanExpr, next: &LeanExpr, k: usize) -> Vec<LeanExpr> {
    let mut out = Vec::with_capacity(k + 1);
    out.push(rename_at_step(init, 0));
    for step in 0..k {
        out.push(rename_at_step(next, step));
    }
    out
}

pub fn const_map_to_scalars(consts: &BTreeMap<String, LeanExpr>) -> BTreeMap<String, ScalarVal> {
    let mut out = BTreeMap::new();
    for (k, v) in consts {
        if let Some(sv) = match v {
            LeanExpr::IntLit(i) => Some(ScalarVal::Int(i128::from(*i))),
            LeanExpr::BoolLit(b) => Some(ScalarVal::Bool(*b)),
            LeanExpr::StrLit(s) => Some(ScalarVal::Str(s.clone())),
            _ => None,
        } {
            out.insert(k.clone(), sv);
        }
    }
    out
}

pub fn eval_at_states(
    expr: &LeanExpr,
    pre: &BTreeMap<String, ScalarVal>,
    post: Option<&BTreeMap<String, ScalarVal>>,
    consts: &BTreeMap<String, ScalarVal>,
) -> Option<ScalarVal> {
    let wit = CtiWitness {
        pre_state: pre.clone(),
        post_state: post.cloned().unwrap_or_default(),
        consts: consts.clone(),
    };
    eval_scalar(expr, &wit)
}

pub fn extract_trace_from_cti(
    cti: &CtiWitness,
    vars: &[String],
    depth: usize,
) -> Option<Vec<BTreeMap<String, ScalarVal>>> {
    let mut trace = Vec::with_capacity(depth + 1);
    for step in 0..=depth {
        let mut st = BTreeMap::new();
        for v in vars {
            let key = format!("{v}@{step}");
            let val = cti
                .pre_state
                .get(&key)
                .cloned()
                .unwrap_or(ScalarVal::Int(0));
            st.insert(v.clone(), val);
        }
        trace.push(st);
    }
    Some(trace)
}

pub fn verify_concrete_trace(
    init: &LeanExpr,
    next: &LeanExpr,
    inv: &LeanExpr,
    consts: &BTreeMap<String, LeanExpr>,
    trace: &[BTreeMap<String, ScalarVal>],
) -> bool {
    if trace.is_empty() {
        return false;
    }
    let cmap = const_map_to_scalars(consts);
    if eval_at_states(init, &trace[0], None, &cmap) != Some(ScalarVal::Bool(true)) {
        return false;
    }
    for pair in trace.windows(2) {
        if eval_at_states(next, &pair[0], Some(&pair[1]), &cmap) != Some(ScalarVal::Bool(true)) {
            return false;
        }
    }
    let last = &trace[trace.len() - 1];
    eval_at_states(inv, last, None, &cmap) == Some(ScalarVal::Bool(false))
}
