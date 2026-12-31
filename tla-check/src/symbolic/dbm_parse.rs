use std::collections::BTreeMap;

use tla_sema::ontology_lean_ir::{LeanBinOp, LeanExpr, LeanType, LeanUnOp};

use super::Bound;

#[derive(Debug, Clone)]
pub(super) struct DiffConstraint {
    pub(super) i: usize,
    pub(super) j: usize,
    pub(super) bound: Bound,
}

#[derive(Debug, Clone)]
pub(super) enum ClockAction {
    Tick {
        guards: Vec<DiffConstraint>,
        step: i64,
    },
    Reset {
        guards: Vec<DiffConstraint>,
        resets: Vec<(usize, i64)>,
    },
}

pub(super) fn var_index(vars: &[String], expr: &LeanExpr) -> Option<usize> {
    match expr {
        LeanExpr::StateVar {
            name,
            primed: false,
            ty: LeanType::Int,
        } => vars.iter().position(|v| v == name).map(|i| i + 1),
        _ => None,
    }
}

pub(super) fn const_int(expr: &LeanExpr, consts: &BTreeMap<String, LeanExpr>) -> Option<i64> {
    match expr {
        LeanExpr::IntLit(v) => Some(*v),
        LeanExpr::Unary {
            op: LeanUnOp::Neg,
            arg,
        } => const_int(arg, consts)?.checked_neg(),
        LeanExpr::ConstRef { name, .. } => const_int(consts.get(name)?, consts),
        _ => None,
    }
}

pub(super) fn parse_diff_constraint(
    expr: &LeanExpr,
    vars: &[String],
    consts: &BTreeMap<String, LeanExpr>,
) -> Option<Vec<DiffConstraint>> {
    let LeanExpr::Binary { op, lhs, rhs } = expr else {
        return None;
    };
    if let (Some(i), Some(c)) = (var_index(vars, lhs), const_int(rhs, consts)) {
        return match op {
            LeanBinOp::Le => Some(vec![DiffConstraint {
                i,
                j: 0,
                bound: Bound::Le(c),
            }]),
            LeanBinOp::Lt => Some(vec![DiffConstraint {
                i,
                j: 0,
                bound: Bound::Lt(c),
            }]),
            LeanBinOp::Ge => Some(vec![DiffConstraint {
                i: 0,
                j: i,
                bound: Bound::Le(-c),
            }]),
            LeanBinOp::Gt => Some(vec![DiffConstraint {
                i: 0,
                j: i,
                bound: Bound::Lt(-c),
            }]),
            LeanBinOp::Eq => Some(vec![
                DiffConstraint {
                    i,
                    j: 0,
                    bound: Bound::Le(c),
                },
                DiffConstraint {
                    i: 0,
                    j: i,
                    bound: Bound::Le(-c),
                },
            ]),
            _ => None,
        };
    }
    if let (Some(i), Some(j)) = (var_index(vars, lhs), var_index(vars, rhs)) {
        return match op {
            LeanBinOp::Le => Some(vec![DiffConstraint {
                i,
                j,
                bound: Bound::Le(0),
            }]),
            LeanBinOp::Lt => Some(vec![DiffConstraint {
                i,
                j,
                bound: Bound::Lt(0),
            }]),
            LeanBinOp::Ge => Some(vec![DiffConstraint {
                i: j,
                j: i,
                bound: Bound::Le(0),
            }]),
            LeanBinOp::Gt => Some(vec![DiffConstraint {
                i: j,
                j: i,
                bound: Bound::Lt(0),
            }]),
            _ => None,
        };
    }
    if let LeanExpr::Binary {
        op: LeanBinOp::Sub,
        lhs: a,
        rhs: b,
    } = lhs.as_ref()
    {
        if let (Some(i), Some(j), Some(c)) = (
            var_index(vars, a),
            var_index(vars, b),
            const_int(rhs, consts),
        ) {
            return match op {
                LeanBinOp::Le => Some(vec![DiffConstraint {
                    i,
                    j,
                    bound: Bound::Le(c),
                }]),
                LeanBinOp::Lt => Some(vec![DiffConstraint {
                    i,
                    j,
                    bound: Bound::Lt(c),
                }]),
                LeanBinOp::Ge => Some(vec![DiffConstraint {
                    i: j,
                    j: i,
                    bound: Bound::Le(-c),
                }]),
                LeanBinOp::Gt => Some(vec![DiffConstraint {
                    i: j,
                    j: i,
                    bound: Bound::Lt(-c),
                }]),
                _ => None,
            };
        }
    }
    None
}

pub(super) fn flatten_op<'a>(expr: &'a LeanExpr, target: LeanBinOp, out: &mut Vec<&'a LeanExpr>) {
    if let LeanExpr::Binary { op, lhs, rhs } = expr {
        if *op == target {
            flatten_op(lhs, target, out);
            flatten_op(rhs, target, out);
            return;
        }
    }
    out.push(expr);
}

fn parse_update(
    expr: &LeanExpr,
    vars: &[String],
    consts: &BTreeMap<String, LeanExpr>,
) -> Option<(usize, i64, bool)> {
    let LeanExpr::Binary {
        op: LeanBinOp::Eq,
        lhs,
        rhs,
    } = expr
    else {
        return None;
    };
    let LeanExpr::StateVar {
        name,
        primed: true,
        ty: LeanType::Int,
    } = lhs.as_ref()
    else {
        return None;
    };
    let idx = vars.iter().position(|v| v == name)? + 1;
    if let Some(c) = const_int(rhs, consts) {
        return Some((idx, c, false));
    }
    if var_index(vars, rhs) == Some(idx) {
        return Some((idx, 0, true));
    }
    if let LeanExpr::Binary {
        op: LeanBinOp::Add,
        lhs: a,
        rhs: b,
    } = rhs.as_ref()
    {
        if var_index(vars, a) == Some(idx) {
            if let Some(step) = const_int(b, consts) {
                return Some((idx, step, true));
            }
        }
    }
    None
}

pub(super) fn parse_action_branch(
    branch: &LeanExpr,
    vars: &[String],
    consts: &BTreeMap<String, LeanExpr>,
) -> Option<ClockAction> {
    let mut parts = Vec::new();
    flatten_op(branch, LeanBinOp::And, &mut parts);
    let mut guards = Vec::new();
    let mut updates = BTreeMap::new();
    for part in parts {
        if let Some((idx, val, rel)) = parse_update(part, vars, consts) {
            updates.insert(idx, (val, rel));
        } else {
            let cs = parse_diff_constraint(part, vars, consts)?;
            guards.extend(cs);
        }
    }
    if updates.len() != vars.len() {
        return None;
    }
    let all_tick = updates.values().all(|&(val, rel)| rel && val > 0);
    if all_tick {
        let step = updates.values().next()?.0;
        if updates.values().all(|&(val, _)| val == step) {
            return Some(ClockAction::Tick { guards, step });
        }
        return None;
    }
    let mut resets = Vec::new();
    for (&idx, &(val, rel)) in &updates {
        if !rel {
            resets.push((idx, val));
        } else if val != 0 {
            return None;
        }
    }
    Some(ClockAction::Reset { guards, resets })
}

pub(super) fn negate_diff(c: &DiffConstraint) -> Option<DiffConstraint> {
    let bound = match c.bound {
        Bound::Le(v) => Bound::Lt(-v),
        Bound::Lt(v) => Bound::Le(-v),
        Bound::Inf => return None,
    };
    Some(DiffConstraint {
        i: c.j,
        j: c.i,
        bound,
    })
}
