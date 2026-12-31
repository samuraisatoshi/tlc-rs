use std::collections::HashSet;
use std::sync::Arc;

use tla_eval::context::Context;
use tla_eval::lock::lock;
use tla_eval::obj::Obj;
use tla_eval::opcode::*;
use tla_eval::state::StateMut;
use tla_eval::tool::ToolInner;
use tla_eval::values::LazyValue;
use tla_sema::graph::{Data, Nid};
use tla_value::error::VResult;
use tla_value::{MVPerm, Value};

use super::live_expr::LiveExpr;
use super::solution::OrderOfSolution;

#[path = "sym_quotient_check.rs"]
mod check;

pub(crate) use check::check_on_the_fly;

#[derive(Debug, Clone)]
pub(crate) struct SymGroup {
    pub(crate) perms: Vec<MVPerm>,
    pub(crate) mul: Vec<Vec<usize>>,
    pub(crate) inv: Vec<usize>,
    pub(crate) closed: bool,
}

impl SymGroup {
    pub(crate) fn from_perms(input: &[MVPerm]) -> SymGroup {
        let mut perms = Vec::with_capacity(input.len() + 1);
        perms.push(MVPerm::new());
        for p in input {
            if !p.is_identity() && !perms.contains(p) {
                perms.push(p.clone());
            }
        }
        let n = perms.len();
        let mut mul = vec![vec![0usize; n]; n];
        let mut inv = vec![usize::MAX; n];
        let mut closed = true;
        for a in 0..n {
            for b in 0..n {
                let composed = perms[a].compose(&perms[b]);
                if let Some(idx) = perms.iter().position(|p| p == &composed) {
                    mul[a][b] = idx;
                    if idx == 0 {
                        inv[a] = b;
                    }
                } else {
                    closed = false;
                }
            }
            if inv[a] == usize::MAX {
                closed = false;
                inv[a] = 0;
            }
        }
        SymGroup {
            perms,
            mul,
            inv,
            closed,
        }
    }

    pub(crate) fn find_mapping(&self, src: &StateMut, dst: &StateMut) -> VResult<Option<usize>> {
        for (idx, perm) in self.perms.iter().enumerate() {
            let mapped = permute_state(src, perm)?;
            if states_equal(&mapped, dst)? {
                return Ok(Some(idx));
            }
        }
        Ok(None)
    }
}

pub(crate) fn permute_state(state: &StateMut, perm: &MVPerm) -> VResult<Arc<StateMut>> {
    if perm.is_identity() {
        return Ok(Arc::new(state.unshared_copy()));
    }
    let values = state.with_values(|slots| -> VResult<Vec<Value>> {
        let mut out = Vec::with_capacity(slots.len());
        for slot in slots {
            match slot {
                Some(v) => out.push(v.permute(perm)?),
                None => out.push(Value::Null),
            }
        }
        Ok(out)
    })?;
    Ok(Arc::new(StateMut::from_values(values)))
}

pub(crate) fn states_equal(a: &StateMut, b: &StateMut) -> VResult<bool> {
    a.with_values(|sa| {
        b.with_values(|sb| {
            if sa.len() != sb.len() {
                return Ok(false);
            }
            for (x, y) in sa.iter().zip(sb.iter()) {
                match (x, y) {
                    (None, None) => {}
                    (Some(vx), Some(vy)) => {
                        if !vx.equals(vy)? {
                            return Ok(false);
                        }
                    }
                    _ => return Ok(false),
                }
            }
            Ok(true)
        })
    })
}

pub(crate) struct SymPreparedStep {
    pub(crate) current: Arc<StateMut>,
    pub(crate) current_fp: u64,
    pub(crate) successors: Vec<(Arc<StateMut>, u64)>,
}

#[derive(Debug, Clone)]
pub(crate) struct SymStabilizer {
    pub(crate) subgroup: Vec<usize>,
    pub(crate) coset_of: Vec<usize>,
    pub(crate) coset_rep: Vec<usize>,
    pub(crate) coset_count: usize,
}

impl SymStabilizer {
    pub(crate) fn trivial(group_len: usize) -> Self {
        Self {
            subgroup: vec![0],
            coset_of: (0..group_len).collect(),
            coset_rep: (0..group_len).collect(),
            coset_count: group_len,
        }
    }

    pub(crate) fn from_fixed_values(group: &SymGroup, fixed: &[Value]) -> Self {
        if !group.closed {
            return Self::trivial(group.perms.len());
        }
        let n = group.perms.len();
        let mut subgroup = Vec::new();
        for (h, perm) in group.perms.iter().enumerate().take(n) {
            let keeps_all = fixed.iter().all(|val| {
                matches!(
                    val.permute(perm).and_then(|mapped| mapped.equals(val)),
                    Ok(true)
                )
            });
            if keeps_all {
                subgroup.push(h);
            }
        }
        if !subgroup.contains(&0) {
            return Self::trivial(n);
        }
        let h_set: HashSet<usize> = subgroup.iter().copied().collect();
        for &a in &subgroup {
            if !h_set.contains(&group.inv[a]) {
                return Self::trivial(n);
            }
            for &b in &subgroup {
                if !h_set.contains(&group.mul[a][b]) {
                    return Self::trivial(n);
                }
            }
        }
        let mut coset_of = vec![usize::MAX; n];
        let mut coset_rep = Vec::new();
        for g in 0..n {
            if coset_of[g] != usize::MAX {
                continue;
            }
            let cid = coset_rep.len();
            coset_rep.push(g);
            for &h in &subgroup {
                let member = group.mul[g][h];
                coset_of[member] = cid;
            }
        }
        let coset_count = coset_rep.len();
        Self {
            subgroup,
            coset_of,
            coset_rep,
            coset_count,
        }
    }
}

fn is_non_sym_name(name: &str) -> bool {
    matches!(
        name,
        "RandomElement" | "ToString" | "TLCGet" | "JavaTime" | "Print" | "PrintT"
    )
}

fn scan_sym_node(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
    mut fixed: Option<&mut Vec<Value>>,
    seen: &mut HashSet<Nid>,
    depth: usize,
) -> bool {
    if depth > 64 {
        return false;
    }
    if node.is_null() || !seen.insert(node) {
        return true;
    }
    let ok = match &tool.sema.node(node).data {
        Data::LetIn(li) => {
            let defs_ok = li.op_defs.iter().all(|&d| match &tool.sema.node(d).data {
                Data::OpDef(od) => {
                    scan_sym_node(tool, od.body, con, fixed.as_deref_mut(), seen, depth + 1)
                }
                _ => true,
            });
            defs_ok && scan_sym_node(tool, li.body, con, fixed, seen, depth + 1)
        }
        Data::Label(lb) => scan_sym_node(tool, lb.body, con, fixed, seen, depth + 1),
        Data::SubstIn(s) | Data::ApSubstIn(s) => {
            let mut con1 = con.clone();
            let args_ok = s.substs.iter().all(|sub| {
                scan_sym_node(tool, sub.expr, con, fixed.as_deref_mut(), seen, depth + 1)
            });
            for sub in &s.substs {
                con1.push(sub.op, tool.get_val(sub.expr, con, false));
            }
            args_ok && scan_sym_node(tool, s.body, &con1, fixed, seen, depth + 1)
        }
        Data::OpAppl(appl) => {
            let op_name = tool.sema.name(appl.operator);
            let code = op_code(&op_name);
            if code == OPCODE_BC || code == OPCODE_UC || is_non_sym_name(&op_name) {
                seen.remove(&node);
                return false;
            }
            let args_ok = appl
                .ranges
                .iter()
                .chain(appl.operands.iter())
                .all(|&a| scan_sym_node(tool, a, con, fixed.as_deref_mut(), seen, depth + 1));
            if !args_ok {
                false
            } else if code != 0 {
                true
            } else {
                match tool.lookup(appl.operator, con, false) {
                    Obj::Node(def) if tool.sema.is_op_def(def) => {
                        let od = tool.sema.op_def(def);
                        if od.in_recursive {
                            false
                        } else {
                            let formals = od.params.as_deref().unwrap_or(&[]);
                            let con1 =
                                if formals.len() == appl.operands.len() && !formals.is_empty() {
                                    tool.get_op_context(def, &appl.operands, con, false)
                                } else {
                                    con.clone()
                                };
                            scan_sym_node(tool, od.body, &con1, fixed, seen, depth + 1)
                        }
                    }
                    Obj::Value(val) => {
                        if let Some(lazy) = LazyValue::of(&val) {
                            scan_sym_node(tool, lazy.expr, &lazy.con, fixed, seen, depth + 1)
                        } else {
                            if let Some(out) = fixed {
                                out.push(val);
                            }
                            true
                        }
                    }
                    _ => true,
                }
            }
        }
        _ => true,
    };
    seen.remove(&node);
    ok
}

fn scan_live_expr(
    tool: &ToolInner,
    expr: &LiveExpr,
    fixed: &mut Vec<Value>,
    seen: &mut HashSet<Nid>,
) -> bool {
    match expr {
        LiveExpr::Bool(_) => true,
        LiveExpr::Conj(xs) | LiveExpr::Disj(xs) => {
            xs.iter().all(|x| scan_live_expr(tool, x, fixed, seen))
        }
        LiveExpr::Neg(x) | LiveExpr::All(x) | LiveExpr::Even(x) | LiveExpr::NextExpr(x) => {
            scan_live_expr(tool, x, fixed, seen)
        }
        LiveExpr::Next(nid, con) => scan_sym_node(tool, *nid, con, Some(fixed), seen, 0),
        LiveExpr::State(nid, con, _, sub)
        | LiveExpr::StateEnabled(nid, con, _, sub)
        | LiveExpr::Action(nid, con, _, sub) => {
            scan_sym_node(tool, *nid, con, Some(fixed), seen, 0)
                && sub.is_none_or(|s| scan_sym_node(tool, s, con, Some(fixed), seen, 0))
        }
    }
}

pub(crate) fn compute_stabilizer(
    tool: &ToolInner,
    group: &SymGroup,
    solutions: &[OrderOfSolution],
    mc_bundle: Option<&[OrderOfSolution]>,
    wp_solution: Option<&OrderOfSolution>,
) -> SymStabilizer {
    if !group.closed || group.perms.len() <= 1 {
        return SymStabilizer::trivial(group.perms.len());
    }
    let (init_preds, next_pred, temps, implied) = {
        let spec = lock(&tool.spec);
        (
            spec.init_preds.clone(),
            spec.next_pred.clone(),
            spec.temporals.clone(),
            spec.implied_temporals.clone(),
        )
    };
    let mut fixed = Vec::new();
    let mut seen = HashSet::new();
    let init_ok = init_preds.iter().all(|a| {
        let con = tool.action_context(a, false);
        scan_sym_node(tool, a.pred, &con, None, &mut seen, 0)
    });
    let next_ok = next_pred.as_ref().is_none_or(|a| {
        let con = tool.action_context(a, false);
        scan_sym_node(tool, a.pred, &con, None, &mut seen, 0)
    });
    let temps_ok = temps.iter().chain(implied.iter()).all(|(a, _)| {
        let con = tool.action_context(a, false);
        scan_sym_node(tool, a.pred, &con, Some(&mut fixed), &mut seen, 0)
    });
    if !init_ok || !next_ok || !temps_ok {
        return SymStabilizer::trivial(group.perms.len());
    }
    let all_sols = solutions
        .iter()
        .chain(mc_bundle.unwrap_or(&[]).iter())
        .chain(wp_solution);
    for sol in all_sols {
        for expr in sol
            .check_state()
            .iter()
            .chain(sol.check_action().iter())
            .chain(sol.promises().iter())
        {
            if !scan_live_expr(tool, expr, &mut fixed, &mut seen) {
                return SymStabilizer::trivial(group.perms.len());
            }
        }
    }
    SymStabilizer::from_fixed_values(group, &fixed)
}
