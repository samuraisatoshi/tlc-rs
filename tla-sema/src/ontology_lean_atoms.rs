use std::collections::{BTreeMap, BTreeSet};

use crate::ontology_lean_ir::{LeanBinOp, LeanExpr, LeanType, LeanUnOp};

const MAX_LIA_VARS: usize = 12;
const MAX_LIA_CONSTRAINTS: usize = 48;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Lit {
    False,
    True,
    IntLe {
        coeffs: BTreeMap<String, i128>,
        bound: i128,
    },
    TermEq(String, String),
    TermNe(String, String),
    BoolIs(String, bool),
    BoolNot(String, bool),
    StrIs(String, String),
    StrNot(String, String),
    Unknown,
}

#[derive(Debug, Clone)]
struct LinearForm {
    coeffs: BTreeMap<String, i128>,
    constant: i128,
}

impl LinearForm {
    fn from_const(c: i128) -> Self {
        Self {
            coeffs: BTreeMap::new(),
            constant: c,
        }
    }

    fn from_var(name: String) -> Self {
        let mut coeffs = BTreeMap::new();
        coeffs.insert(name, 1);
        Self {
            coeffs,
            constant: 0,
        }
    }

    fn add(&self, other: &Self) -> Option<Self> {
        let mut coeffs = self.coeffs.clone();
        for (k, v) in &other.coeffs {
            let next = coeffs.get(k).copied().unwrap_or(0).checked_add(*v)?;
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

    fn negate(&self) -> Option<Self> {
        let mut coeffs = BTreeMap::new();
        for (k, v) in &self.coeffs {
            coeffs.insert(k.clone(), v.checked_neg()?);
        }
        Some(Self {
            coeffs,
            constant: self.constant.checked_neg()?,
        })
    }

    fn scale(&self, factor: i128) -> Option<Self> {
        if factor == 0 {
            return Some(Self::from_const(0));
        }
        let mut coeffs = BTreeMap::new();
        for (k, v) in &self.coeffs {
            coeffs.insert(k.clone(), v.checked_mul(factor)?);
        }
        Some(Self {
            coeffs,
            constant: self.constant.checked_mul(factor)?,
        })
    }

    fn is_const(&self) -> Option<i128> {
        self.coeffs.is_empty().then_some(self.constant)
    }
}

pub(super) fn var_term(name: &str, primed: bool) -> String {
    if primed {
        format!("{name}'")
    } else {
        name.to_string()
    }
}

pub(super) fn atom_to_dnf(
    op: &LeanBinOp,
    lhs: &LeanExpr,
    rhs: &LeanExpr,
    pos: bool,
) -> Vec<Vec<Lit>> {
    let eff_op = if pos {
        *op
    } else {
        match op {
            LeanBinOp::Eq => LeanBinOp::Ne,
            LeanBinOp::Ne => LeanBinOp::Eq,
            LeanBinOp::Lt => LeanBinOp::Ge,
            LeanBinOp::Le => LeanBinOp::Gt,
            LeanBinOp::Gt => LeanBinOp::Le,
            LeanBinOp::Ge => LeanBinOp::Lt,
            _ => return vec![vec![Lit::Unknown]],
        }
    };
    match lhs.infer_type().or_else(|| rhs.infer_type()) {
        Some(LeanType::Int) => int_atom_dnf(eff_op, lhs, rhs),
        Some(LeanType::Bool) => bool_atom_dnf(eff_op, lhs, rhs),
        Some(LeanType::Str) => str_atom_dnf(eff_op, lhs, rhs),
        None => vec![vec![Lit::Unknown]],
    }
}

fn int_atom_dnf(op: LeanBinOp, lhs: &LeanExpr, rhs: &LeanExpr) -> Vec<Vec<Lit>> {
    let (Some(lf), Some(rf)) = (to_linear(lhs), to_linear(rhs)) else {
        return vec![vec![Lit::Unknown]];
    };
    let (Some(neg_r), Some(neg_l)) = (rf.negate(), lf.negate()) else {
        return vec![vec![Lit::Unknown]];
    };
    match op {
        LeanBinOp::Le => vec![vec![make_le(&lf, &neg_r, 0)]],
        LeanBinOp::Lt => vec![vec![make_le(&lf, &neg_r, -1)]],
        LeanBinOp::Ge => vec![vec![make_le(&rf, &neg_l, 0)]],
        LeanBinOp::Gt => vec![vec![make_le(&rf, &neg_l, -1)]],
        LeanBinOp::Eq => vec![vec![make_le(&lf, &neg_r, 0), make_le(&rf, &neg_l, 0)]],
        LeanBinOp::Ne => vec![
            vec![make_le(&lf, &neg_r, -1)],
            vec![make_le(&rf, &neg_l, -1)],
        ],
        _ => vec![vec![Lit::Unknown]],
    }
}

fn make_le(a: &LinearForm, neg_b: &LinearForm, extra: i128) -> Lit {
    let Some(diff) = a.add(neg_b) else {
        return Lit::Unknown;
    };
    let Some(bound) = extra.checked_sub(diff.constant) else {
        return Lit::Unknown;
    };
    if diff.coeffs.is_empty() {
        return if bound >= 0 { Lit::True } else { Lit::False };
    }
    Lit::IntLe {
        coeffs: diff.coeffs,
        bound,
    }
}

fn bool_atom_dnf(op: LeanBinOp, lhs: &LeanExpr, rhs: &LeanExpr) -> Vec<Vec<Lit>> {
    match (lhs, rhs, op) {
        (LeanExpr::BoolLit(a), LeanExpr::BoolLit(b), LeanBinOp::Eq) => {
            vec![vec![if a == b { Lit::True } else { Lit::False }]]
        }
        (LeanExpr::BoolLit(a), LeanExpr::BoolLit(b), LeanBinOp::Ne) => {
            vec![vec![if a != b { Lit::True } else { Lit::False }]]
        }
        (LeanExpr::StateVar { name, primed, .. }, LeanExpr::BoolLit(b), LeanBinOp::Eq)
        | (LeanExpr::BoolLit(b), LeanExpr::StateVar { name, primed, .. }, LeanBinOp::Eq) => {
            vec![vec![Lit::BoolIs(var_term(name, *primed), *b)]]
        }
        (LeanExpr::StateVar { name, primed, .. }, LeanExpr::BoolLit(b), LeanBinOp::Ne)
        | (LeanExpr::BoolLit(b), LeanExpr::StateVar { name, primed, .. }, LeanBinOp::Ne) => {
            vec![vec![Lit::BoolNot(var_term(name, *primed), *b)]]
        }
        (
            LeanExpr::StateVar {
                name: a,
                primed: pa,
                ..
            },
            LeanExpr::StateVar {
                name: b,
                primed: pb,
                ..
            },
            LeanBinOp::Eq,
        ) => vec![vec![Lit::TermEq(var_term(a, *pa), var_term(b, *pb))]],
        (
            LeanExpr::StateVar {
                name: a,
                primed: pa,
                ..
            },
            LeanExpr::StateVar {
                name: b,
                primed: pb,
                ..
            },
            LeanBinOp::Ne,
        ) => vec![vec![Lit::TermNe(var_term(a, *pa), var_term(b, *pb))]],
        _ => vec![vec![Lit::Unknown]],
    }
}

fn str_atom_dnf(op: LeanBinOp, lhs: &LeanExpr, rhs: &LeanExpr) -> Vec<Vec<Lit>> {
    match (lhs, rhs, op) {
        (LeanExpr::StrLit(a), LeanExpr::StrLit(b), LeanBinOp::Eq) => {
            vec![vec![if a == b { Lit::True } else { Lit::False }]]
        }
        (LeanExpr::StrLit(a), LeanExpr::StrLit(b), LeanBinOp::Ne) => {
            vec![vec![if a != b { Lit::True } else { Lit::False }]]
        }
        (LeanExpr::StateVar { name, primed, .. }, LeanExpr::StrLit(s), LeanBinOp::Eq)
        | (LeanExpr::StrLit(s), LeanExpr::StateVar { name, primed, .. }, LeanBinOp::Eq) => {
            vec![vec![Lit::StrIs(var_term(name, *primed), s.clone())]]
        }
        (LeanExpr::StateVar { name, primed, .. }, LeanExpr::StrLit(s), LeanBinOp::Ne)
        | (LeanExpr::StrLit(s), LeanExpr::StateVar { name, primed, .. }, LeanBinOp::Ne) => {
            vec![vec![Lit::StrNot(var_term(name, *primed), s.clone())]]
        }
        (
            LeanExpr::StateVar {
                name: a,
                primed: pa,
                ..
            },
            LeanExpr::StateVar {
                name: b,
                primed: pb,
                ..
            },
            LeanBinOp::Eq,
        ) => vec![vec![Lit::TermEq(var_term(a, *pa), var_term(b, *pb))]],
        (
            LeanExpr::StateVar {
                name: a,
                primed: pa,
                ..
            },
            LeanExpr::StateVar {
                name: b,
                primed: pb,
                ..
            },
            LeanBinOp::Ne,
        ) => vec![vec![Lit::TermNe(var_term(a, *pa), var_term(b, *pb))]],
        _ => vec![vec![Lit::Unknown]],
    }
}

fn to_linear(expr: &LeanExpr) -> Option<LinearForm> {
    match expr {
        LeanExpr::IntLit(v) => Some(LinearForm::from_const(*v as i128)),
        LeanExpr::StateVar {
            name,
            primed,
            ty: LeanType::Int,
        } => Some(LinearForm::from_var(var_term(name, *primed))),
        LeanExpr::Unary {
            op: LeanUnOp::Neg,
            arg,
        } => to_linear(arg)?.negate(),
        LeanExpr::Binary {
            op: LeanBinOp::Add,
            lhs,
            rhs,
        } => to_linear(lhs)?.add(&to_linear(rhs)?),
        LeanExpr::Binary {
            op: LeanBinOp::Sub,
            lhs,
            rhs,
        } => to_linear(lhs)?.add(&to_linear(rhs)?.negate()?),
        LeanExpr::Binary {
            op: LeanBinOp::Mul,
            lhs,
            rhs,
        } => {
            let lf = to_linear(lhs)?;
            let rf = to_linear(rhs)?;
            if let Some(c) = lf.is_const() {
                rf.scale(c)
            } else if let Some(c) = rf.is_const() {
                lf.scale(c)
            } else {
                None
            }
        }
        _ => None,
    }
}

pub(super) fn branch_is_unsat(lits: &[Lit]) -> bool {
    lits.iter().any(|l| matches!(l, Lit::False)) || congruence_unsat(lits) || lia_unsat(lits)
}

fn uf_find(parent: &BTreeMap<String, String>, x: &str) -> String {
    let mut cur = x.to_string();
    while let Some(p) = parent.get(&cur) {
        if p == &cur {
            break;
        }
        cur = p.clone();
    }
    cur
}

fn uf_union(parent: &mut BTreeMap<String, String>, a: &str, b: &str) {
    let ra = uf_find(parent, a);
    let rb = uf_find(parent, b);
    if ra != rb {
        parent.insert(ra, rb);
    }
}

fn congruence_unsat(lits: &[Lit]) -> bool {
    let mut parent: BTreeMap<String, String> = BTreeMap::new();
    let mut disequalities: Vec<(String, String)> = Vec::new();
    let mut bool_terms: BTreeSet<String> = BTreeSet::new();
    for lit in lits {
        match lit {
            Lit::TermEq(a, b) => uf_union(&mut parent, a, b),
            Lit::TermNe(a, b) => disequalities.push((a.clone(), b.clone())),
            Lit::BoolIs(a, b) => {
                bool_terms.insert(a.clone());
                uf_union(
                    &mut parent,
                    a,
                    if *b { "#bool:true" } else { "#bool:false" },
                );
            }
            Lit::BoolNot(a, b) => {
                bool_terms.insert(a.clone());
                let c = if *b { "#bool:true" } else { "#bool:false" };
                disequalities.push((a.clone(), c.to_string()));
            }
            Lit::StrIs(a, s) => uf_union(&mut parent, a, &format!("#str:{s}")),
            Lit::StrNot(a, s) => disequalities.push((a.clone(), format!("#str:{s}"))),
            _ => {}
        }
    }
    let mut class_const: BTreeMap<String, String> = BTreeMap::new();
    let keys: BTreeSet<String> = parent.keys().chain(parent.values()).cloned().collect();
    for k in keys {
        if k.starts_with('#') {
            let root = uf_find(&parent, &k);
            if let Some(prev) = class_const.insert(root, k.clone()) {
                if prev != k {
                    return true;
                }
            }
        }
    }
    if disequalities
        .iter()
        .any(|(a, b)| uf_find(&parent, a) == uf_find(&parent, b))
    {
        return true;
    }
    for term in bool_terms {
        let rt = uf_find(&parent, &term);
        let not_t = disequalities.iter().any(|(a, b)| {
            (uf_find(&parent, a) == rt && b == "#bool:true")
                || (uf_find(&parent, b) == rt && a == "#bool:true")
        });
        let not_f = disequalities.iter().any(|(a, b)| {
            (uf_find(&parent, a) == rt && b == "#bool:false")
                || (uf_find(&parent, b) == rt && a == "#bool:false")
        });
        if not_t && not_f {
            return true;
        }
    }
    false
}

fn lia_unsat(lits: &[Lit]) -> bool {
    let mut cons: Vec<(BTreeMap<String, i128>, i128)> = Vec::new();
    let mut vars: BTreeSet<String> = BTreeSet::new();
    for lit in lits {
        if let Lit::IntLe { coeffs, bound } = lit {
            if coeffs.is_empty() {
                if *bound < 0 {
                    return true;
                }
                continue;
            }
            for k in coeffs.keys() {
                vars.insert(k.clone());
            }
            cons.push((coeffs.clone(), *bound));
            if cons.len() > MAX_LIA_CONSTRAINTS || vars.len() > MAX_LIA_VARS {
                return false;
            }
        }
    }
    if cons.is_empty() {
        return false;
    }
    for v in vars {
        let mut pos = Vec::new();
        let mut neg = Vec::new();
        let mut zero = Vec::new();
        for c in cons {
            match c.0.get(&v).copied().unwrap_or(0).cmp(&0) {
                std::cmp::Ordering::Greater => pos.push(c),
                std::cmp::Ordering::Less => neg.push(c),
                std::cmp::Ordering::Equal => zero.push(c),
            }
        }
        let mut next = zero;
        for (pc, pb) in &pos {
            let ap = pc[&v];
            for (nc, nb) in &neg {
                let Some(an) = nc[&v].checked_abs() else {
                    return false;
                };
                let Some(mut merged) = combine_coeffs(pc, an, nc, ap) else {
                    return false;
                };
                merged.remove(&v);
                let Some(bound) = pb
                    .checked_mul(an)
                    .and_then(|x| nb.checked_mul(ap).and_then(|y| x.checked_add(y)))
                else {
                    return false;
                };
                if merged.is_empty() {
                    if bound < 0 {
                        return true;
                    }
                    continue;
                }
                next.push((merged, bound));
                if next.len() > MAX_LIA_CONSTRAINTS {
                    return false;
                }
            }
        }
        cons = next;
    }
    false
}

fn combine_coeffs(
    a: &BTreeMap<String, i128>,
    ma: i128,
    b: &BTreeMap<String, i128>,
    mb: i128,
) -> Option<BTreeMap<String, i128>> {
    let mut out = BTreeMap::new();
    for (k, v) in a {
        let val = v.checked_mul(ma)?;
        if val != 0 {
            out.insert(k.clone(), val);
        }
    }
    for (k, v) in b {
        let val = out
            .get(k)
            .copied()
            .unwrap_or(0)
            .checked_add(v.checked_mul(mb)?)?;
        if val == 0 {
            out.remove(k);
        } else {
            out.insert(k.clone(), val);
        }
    }
    Some(out)
}
