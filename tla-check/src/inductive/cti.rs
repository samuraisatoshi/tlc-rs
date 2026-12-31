use std::collections::{BTreeMap, BTreeSet};

use tla_sema::ontology_lean_ir::{LeanBinOp, LeanExpr, LeanType, LeanUnOp};

use super::lia_cert::IndLit;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScalarVal {
    Int(i128),
    Bool(bool),
    Str(String),
}

impl ScalarVal {
    pub fn display_value(&self) -> String {
        match self {
            ScalarVal::Int(v) => v.to_string(),
            ScalarVal::Bool(b) => if *b { "TRUE" } else { "FALSE" }.to_string(),
            ScalarVal::Str(s) => format!("\"{s}\""),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CtiWitness {
    pub pre_state: BTreeMap<String, ScalarVal>,
    pub post_state: BTreeMap<String, ScalarVal>,
    pub consts: BTreeMap<String, ScalarVal>,
}

impl CtiWitness {
    pub fn lookup_term(&self, key: &str) -> Option<&ScalarVal> {
        if let Some(name) = key.strip_prefix("const:") {
            self.consts.get(name)
        } else if let Some(name) = key.strip_suffix('\'') {
            self.post_state.get(name)
        } else {
            self.pre_state.get(key)
        }
    }

    pub fn set_term(&mut self, key: &str, val: ScalarVal) {
        if let Some(name) = key.strip_prefix("const:") {
            self.consts.insert(name.to_string(), val);
        } else if let Some(name) = key.strip_suffix('\'') {
            self.post_state.insert(name.to_string(), val);
        } else {
            self.pre_state.insert(key.to_string(), val);
        }
    }

    pub fn summary_line(&self) -> String {
        let mut parts = Vec::new();
        for (k, v) in &self.consts {
            parts.push(format!("{k}={}", v.display_value()));
        }
        for (k, v) in &self.pre_state {
            parts.push(format!("{k}={}", v.display_value()));
        }
        for (k, v) in &self.post_state {
            parts.push(format!("{k}'={}", v.display_value()));
        }
        parts.join(", ")
    }
}

pub fn eval_scalar(expr: &LeanExpr, wit: &CtiWitness) -> Option<ScalarVal> {
    match expr {
        LeanExpr::IntLit(v) => Some(ScalarVal::Int(i128::from(*v))),
        LeanExpr::BoolLit(b) => Some(ScalarVal::Bool(*b)),
        LeanExpr::StrLit(s) => Some(ScalarVal::Str(s.clone())),
        LeanExpr::StateVar { name, primed, .. } => {
            if *primed {
                wit.post_state.get(name).cloned()
            } else {
                wit.pre_state.get(name).cloned()
            }
        }
        LeanExpr::ConstRef { name, .. } => wit.consts.get(name).cloned(),
        LeanExpr::BoundVar { .. } | LeanExpr::Quant { .. } => None,
        LeanExpr::Unary { op, arg } => match (op, eval_scalar(arg, wit)?) {
            (LeanUnOp::Neg, ScalarVal::Int(v)) => Some(ScalarVal::Int(v.checked_neg()?)),
            (LeanUnOp::Not, ScalarVal::Bool(b)) => Some(ScalarVal::Bool(!b)),
            _ => None,
        },
        LeanExpr::Binary { op, lhs, rhs } => {
            let l = eval_scalar(lhs, wit)?;
            let r = eval_scalar(rhs, wit)?;
            eval_binary(*op, l, r)
        }
        LeanExpr::Ite {
            cond,
            then_expr,
            else_expr,
        } => match eval_scalar(cond, wit)? {
            ScalarVal::Bool(true) => eval_scalar(then_expr, wit),
            ScalarVal::Bool(false) => eval_scalar(else_expr, wit),
            _ => None,
        },
    }
}

fn eval_binary(op: LeanBinOp, l: ScalarVal, r: ScalarVal) -> Option<ScalarVal> {
    match (op, l, r) {
        (LeanBinOp::Add, ScalarVal::Int(a), ScalarVal::Int(b)) => {
            Some(ScalarVal::Int(a.checked_add(b)?))
        }
        (LeanBinOp::Sub, ScalarVal::Int(a), ScalarVal::Int(b)) => {
            Some(ScalarVal::Int(a.checked_sub(b)?))
        }
        (LeanBinOp::Mul, ScalarVal::Int(a), ScalarVal::Int(b)) => {
            Some(ScalarVal::Int(a.checked_mul(b)?))
        }
        (LeanBinOp::Div, ScalarVal::Int(a), ScalarVal::Int(b)) if b > 0 => {
            Some(ScalarVal::Int(a.div_euclid(b)))
        }
        (LeanBinOp::Mod, ScalarVal::Int(a), ScalarVal::Int(b)) if b > 0 => {
            Some(ScalarVal::Int(a.rem_euclid(b)))
        }
        (LeanBinOp::Eq, a, b) => Some(ScalarVal::Bool(a == b)),
        (LeanBinOp::Ne, a, b) => Some(ScalarVal::Bool(a != b)),
        (LeanBinOp::Lt, ScalarVal::Int(a), ScalarVal::Int(b)) => Some(ScalarVal::Bool(a < b)),
        (LeanBinOp::Le, ScalarVal::Int(a), ScalarVal::Int(b)) => Some(ScalarVal::Bool(a <= b)),
        (LeanBinOp::Gt, ScalarVal::Int(a), ScalarVal::Int(b)) => Some(ScalarVal::Bool(a > b)),
        (LeanBinOp::Ge, ScalarVal::Int(a), ScalarVal::Int(b)) => Some(ScalarVal::Bool(a >= b)),
        (LeanBinOp::And, ScalarVal::Bool(a), ScalarVal::Bool(b)) => Some(ScalarVal::Bool(a && b)),
        (LeanBinOp::Or, ScalarVal::Bool(a), ScalarVal::Bool(b)) => Some(ScalarVal::Bool(a || b)),
        (LeanBinOp::Implies, ScalarVal::Bool(a), ScalarVal::Bool(b)) => {
            Some(ScalarVal::Bool(!a || b))
        }
        (LeanBinOp::Iff, ScalarVal::Bool(a), ScalarVal::Bool(b)) => Some(ScalarVal::Bool(a == b)),
        _ => None,
    }
}

pub fn eval_bool(expr: &LeanExpr, wit: &CtiWitness) -> Option<bool> {
    match eval_scalar(expr, wit)? {
        ScalarVal::Bool(b) => Some(b),
        _ => None,
    }
}

pub fn verify_cti(premises: &[&LeanExpr], conclusion: &LeanExpr, wit: &CtiWitness) -> bool {
    premises.iter().all(|p| eval_bool(p, wit) == Some(true))
        && eval_bool(conclusion, wit) == Some(false)
}

pub fn synthesize_cti(
    branch: &[IndLit],
    premises: &[&LeanExpr],
    conclusion: &LeanExpr,
    all_terms: &BTreeMap<String, LeanType>,
) -> Option<CtiWitness> {
    let mut wit = CtiWitness::default();
    let mut int_rows: Vec<(BTreeMap<String, i128>, i128)> = Vec::new();
    let mut int_terms = BTreeSet::new();
    let mut str_forbidden: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (term, ty) in all_terms {
        match ty {
            LeanType::Int => {
                int_terms.insert(term.clone());
                wit.set_term(term, ScalarVal::Int(0));
            }
            LeanType::Bool => wit.set_term(term, ScalarVal::Bool(false)),
            LeanType::Str => wit.set_term(term, ScalarVal::Str(String::new())),
        }
    }
    for lit in branch {
        match lit {
            IndLit::False => return None,
            IndLit::True => {}
            IndLit::BoolIs(t, b) => wit.set_term(t, ScalarVal::Bool(*b)),
            IndLit::BoolNot(t, b) => wit.set_term(t, ScalarVal::Bool(!b)),
            IndLit::StrIs(t, s) => wit.set_term(t, ScalarVal::Str(s.clone())),
            IndLit::StrNot(t, s) => {
                str_forbidden
                    .entry(t.clone())
                    .or_default()
                    .insert(s.clone());
            }
            IndLit::IntLe { coeffs, bound } => {
                for k in coeffs.keys() {
                    int_terms.insert(k.clone());
                }
                int_rows.push((coeffs.clone(), *bound));
            }
            IndLit::TermEq(_, _) | IndLit::TermNe(_, _) => return None,
        }
    }
    for (t, forbid) in &str_forbidden {
        let mut candidate = String::new();
        let mut idx = 0usize;
        while forbid.contains(&candidate) {
            candidate = format!("s{idx}");
            idx += 1;
        }
        if matches!(wit.lookup_term(t), Some(ScalarVal::Str(s)) if forbid.contains(s)) {
            wit.set_term(t, ScalarVal::Str(candidate));
        }
    }
    if !int_terms.is_empty() {
        let vars: Vec<String> = int_terms.into_iter().collect();
        let vals = solve_int_sample(&vars, &int_rows)?;
        for (v, val) in vars.into_iter().zip(vals) {
            wit.set_term(&v, ScalarVal::Int(val));
        }
    }
    verify_cti(premises, conclusion, &wit).then_some(wit)
}

fn solve_int_sample(vars: &[String], rows: &[(BTreeMap<String, i128>, i128)]) -> Option<Vec<i128>> {
    let mut assign: BTreeMap<String, i128> = BTreeMap::new();
    let mut lo: BTreeMap<String, i128> = BTreeMap::new();
    let mut hi: BTreeMap<String, i128> = BTreeMap::new();
    for _ in 0..=vars.len().saturating_mul(2) {
        let mut changed = false;
        let mut unsatisfied = false;
        for (coeffs, bound) in rows {
            let mut sum = 0i128;
            let mut free = Vec::new();
            for (k, &c) in coeffs {
                if let Some(&val) = assign.get(k) {
                    sum = sum.checked_add(c.checked_mul(val)?)?;
                } else {
                    free.push((k.clone(), c));
                }
            }
            if free.is_empty() {
                if sum > *bound {
                    unsatisfied = true;
                }
            } else if free.len() == 1 {
                let (k, c) = &free[0];
                let rhs = bound.checked_sub(sum)?;
                if *c > 0 {
                    let u = rhs.div_euclid(*c);
                    let cur = hi.entry(k.clone()).or_insert(u);
                    if u < *cur {
                        *cur = u;
                    }
                } else if *c < 0 {
                    let pos_c = c.checked_neg()?;
                    let l = rhs.checked_neg()?.checked_add(pos_c - 1)?.div_euclid(pos_c);
                    let cur = lo.entry(k.clone()).or_insert(l);
                    if l > *cur {
                        *cur = l;
                    }
                }
                if let (Some(&l), Some(&h)) = (lo.get(k), hi.get(k)) {
                    if l == h && !assign.contains_key(k) {
                        assign.insert(k.clone(), l);
                        changed = true;
                    }
                }
            }
        }
        if !unsatisfied && !changed {
            break;
        }
    }
    let mut out = Vec::with_capacity(vars.len());
    for v in vars {
        let val = if let Some(&a) = assign.get(v) {
            a
        } else {
            match (lo.get(v), hi.get(v)) {
                (Some(&l), Some(&h)) if l <= h => 0.clamp(l, h),
                (Some(&l), None) => l.max(0),
                (None, Some(&h)) => h.min(0),
                _ => 0,
            }
        };
        out.push(val);
    }
    if satisfy_rows_backtrack(vars, &mut out, rows, 0) {
        Some(out)
    } else {
        None
    }
}

fn satisfy_rows_backtrack(
    vars: &[String],
    vals: &mut [i128],
    rows: &[(BTreeMap<String, i128>, i128)],
    depth: usize,
) -> bool {
    let eval_ok = |cur: &[i128]| -> bool {
        rows.iter().all(|(coeffs, bound)| {
            let mut sum = 0i128;
            for (k, &c) in coeffs {
                let Some(idx) = vars.iter().position(|v| v == k) else {
                    return false;
                };
                let Some(term) = c.checked_mul(cur[idx]) else {
                    return false;
                };
                let Some(next) = sum.checked_add(term) else {
                    return false;
                };
                sum = next;
            }
            sum <= *bound
        })
    };
    if eval_ok(vals) {
        return true;
    }
    if depth >= 16 || vars.len() > 6 {
        return false;
    }
    let mut lo = vec![-8i128; vars.len()];
    let mut hi = vec![8i128; vars.len()];
    for (coeffs, bound) in rows {
        if coeffs.len() == 1 {
            if let Some((k, &c)) = coeffs.iter().next() {
                if let Some(idx) = vars.iter().position(|v| v == k) {
                    if c > 0 {
                        hi[idx] = hi[idx].min(bound.div_euclid(c));
                    } else if c < 0 {
                        if let Some(pos_c) = c.checked_neg() {
                            if let Some(neg_b) = bound.checked_neg() {
                                let lb = neg_b.saturating_add(pos_c - 1).div_euclid(pos_c);
                                lo[idx] = lo[idx].max(lb);
                            }
                        }
                    }
                }
            }
        }
    }
    let mut probe = vec![0i128; vars.len()];
    search_grid(vars, &lo, &hi, rows, 0, &mut probe, vals, &mut 0)
}

#[allow(clippy::too_many_arguments)]
fn search_grid(
    vars: &[String],
    lo: &[i128],
    hi: &[i128],
    rows: &[(BTreeMap<String, i128>, i128)],
    idx: usize,
    probe: &mut [i128],
    out: &mut [i128],
    budget: &mut usize,
) -> bool {
    if *budget > 4096 {
        return false;
    }
    if idx == vars.len() {
        *budget += 1;
        let ok = rows.iter().all(|(coeffs, bound)| {
            let mut sum = 0i128;
            for (k, &c) in coeffs {
                let Some(p) = vars.iter().position(|v| v == k) else {
                    return false;
                };
                let Some(t) = c.checked_mul(probe[p]) else {
                    return false;
                };
                let Some(n) = sum.checked_add(t) else {
                    return false;
                };
                sum = n;
            }
            sum <= *bound
        });
        if ok {
            out.copy_from_slice(probe);
        }
        return ok;
    }
    if lo[idx] > hi[idx] {
        return false;
    }
    let start = lo[idx];
    let end = hi[idx].min(start.saturating_add(16));
    let mut v = start;
    loop {
        probe[idx] = v;
        if search_grid(vars, lo, hi, rows, idx + 1, probe, out, budget) {
            return true;
        }
        if v == end {
            break;
        }
        v += 1;
    }
    false
}
