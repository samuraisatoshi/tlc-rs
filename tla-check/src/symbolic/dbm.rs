use std::collections::{BTreeMap, VecDeque};

use tla_sema::ontology_lean_ir::{LeanBinOp, LeanExpr};

use crate::inductive::cti::ScalarVal;

use super::unroll::verify_concrete_trace;

const MAX_DBM_ZONES: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    Le(i64),
    Lt(i64),
    Inf,
}

impl Bound {
    fn add(self, other: Bound) -> Bound {
        match (self, other) {
            (Bound::Inf, _) | (_, Bound::Inf) => Bound::Inf,
            (Bound::Le(a), Bound::Le(b)) => a.checked_add(b).map_or(Bound::Inf, Bound::Le),
            (Bound::Le(a), Bound::Lt(b))
            | (Bound::Lt(a), Bound::Le(b))
            | (Bound::Lt(a), Bound::Lt(b)) => a.checked_add(b).map_or(Bound::Inf, Bound::Lt),
        }
    }

    fn tighter(self, other: Bound) -> bool {
        match (self, other) {
            (Bound::Inf, _) => false,
            (_, Bound::Inf) => true,
            (Bound::Le(a), Bound::Le(b)) => a < b,
            (Bound::Lt(a), Bound::Lt(b)) => a < b,
            (Bound::Lt(a), Bound::Le(b)) => a <= b,
            (Bound::Le(a), Bound::Lt(b)) => a < b,
        }
    }

    fn is_negative(self) -> bool {
        match self {
            Bound::Le(a) => a < 0,
            Bound::Lt(a) => a <= 0,
            Bound::Inf => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dbm {
    pub dim: usize,
    pub m: Vec<Bound>,
}

impl Dbm {
    pub fn new_zero(clocks: usize) -> Self {
        let dim = clocks + 1;
        Self {
            dim,
            m: vec![Bound::Le(0); dim * dim],
        }
    }

    pub fn get(&self, i: usize, j: usize) -> Bound {
        self.m[i * self.dim + j]
    }

    pub fn set(&mut self, i: usize, j: usize, b: Bound) {
        self.m[i * self.dim + j] = b;
    }

    pub fn constrain(&mut self, i: usize, j: usize, b: Bound) {
        if b.tighter(self.get(i, j)) {
            self.set(i, j, b);
        }
    }

    pub fn canonicalize(&mut self) {
        let d = self.dim;
        for k in 0..d {
            for i in 0..d {
                let ik = self.get(i, k);
                for j in 0..d {
                    let cand = ik.add(self.get(k, j));
                    if cand.tighter(self.get(i, j)) {
                        self.set(i, j, cand);
                    }
                }
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        (0..self.dim).any(|i| self.get(i, i).is_negative())
    }

    pub fn elapse(&mut self) {
        for i in 1..self.dim {
            self.set(i, 0, Bound::Inf);
        }
        self.canonicalize();
    }

    pub fn reset(&mut self, clock: usize, val: i64) {
        let d = self.dim;
        self.set(clock, 0, Bound::Le(val));
        self.set(0, clock, Bound::Le(-val));
        for j in 1..d {
            if j != clock {
                let b_ij = self.get(0, j).add(Bound::Le(val));
                let b_ji = self.get(j, 0).add(Bound::Le(-val));
                self.set(clock, j, b_ij);
                self.set(j, clock, b_ji);
            }
        }
        self.set(clock, clock, Bound::Le(0));
    }

    pub fn subsumes(&self, other: &Dbm) -> bool {
        self.dim == other.dim
            && self
                .m
                .iter()
                .zip(other.m.iter())
                .all(|(&a, &b)| !a.tighter(b))
    }

    pub fn extrapolate(&mut self, max_c: i64) {
        for b in &mut self.m {
            match *b {
                Bound::Le(v) | Bound::Lt(v) if v > max_c => *b = Bound::Inf,
                Bound::Le(v) if v < -max_c => *b = Bound::Le(-max_c),
                Bound::Lt(v) if v < -max_c => *b = Bound::Lt(-max_c),
                _ => {}
            }
        }
        self.canonicalize();
    }

    pub fn sample_int_point(&self) -> Option<Vec<i64>> {
        if self.is_empty() {
            return None;
        }
        let d = self.dim;
        let mut pts = vec![0i64; d];
        for i in 1..d {
            let mut lo: Option<i64> = None;
            let mut hi: Option<i64> = None;
            for (j, &xj) in pts.iter().enumerate().take(i) {
                let upper = match self.get(i, j) {
                    Bound::Le(v) => Some(xj.saturating_add(v)),
                    Bound::Lt(v) => Some(xj.saturating_add(v).saturating_sub(1)),
                    Bound::Inf => None,
                };
                if let Some(u) = upper {
                    hi = Some(hi.map_or(u, |h| h.min(u)));
                }
                let lower = match self.get(j, i) {
                    Bound::Le(v) => Some(xj.saturating_sub(v)),
                    Bound::Lt(v) => Some(xj.saturating_sub(v).saturating_add(1)),
                    Bound::Inf => None,
                };
                if let Some(l) = lower {
                    lo = Some(lo.map_or(l, |cur| cur.max(l)));
                }
            }
            let val = match (lo, hi) {
                (Some(l), Some(h)) if l <= h => l,
                (Some(l), None) => l,
                (None, Some(h)) => h,
                (None, None) => 0,
                _ => return None,
            };
            pts[i] = val;
        }
        Some(pts[1..].to_vec())
    }
}

#[derive(Debug, Clone)]
pub enum DbmOutcome {
    Proved {
        zones: usize,
    },
    Refuted {
        trace: Vec<BTreeMap<String, ScalarVal>>,
    },
}

#[path = "dbm_parse.rs"]
mod parse;

use parse::{flatten_op, negate_diff, parse_action_branch, parse_diff_constraint, ClockAction};

pub fn try_verify_clock_zones(
    init: &LeanExpr,
    next: &LeanExpr,
    inv: &LeanExpr,
    vars: &[String],
    consts: &BTreeMap<String, LeanExpr>,
) -> Option<DbmOutcome> {
    if vars.is_empty() || vars.len() > 8 {
        return None;
    }
    let mut init_parts = Vec::new();
    flatten_op(init, LeanBinOp::And, &mut init_parts);
    let mut init_dbm = Dbm::new_zero(vars.len());
    let mut init_set = vec![false; vars.len()];
    for part in init_parts {
        let cs = parse_diff_constraint(part, vars, consts)?;
        for c in cs {
            init_dbm.constrain(c.i, c.j, c.bound);
            if c.i > 0 && c.j == 0 {
                init_set[c.i - 1] = true;
            }
        }
    }
    init_dbm.canonicalize();
    if init_dbm.is_empty() || init_set.iter().any(|&s| !s) {
        return None;
    }

    let mut next_branches = Vec::new();
    flatten_op(next, LeanBinOp::Or, &mut next_branches);
    let mut actions = Vec::new();
    let mut max_c = 1i64;
    for br in next_branches {
        let act = parse_action_branch(br, vars, consts)?;
        match &act {
            ClockAction::Tick { guards, step } => {
                max_c = max_c.max(*step);
                for g in guards {
                    if let Bound::Le(v) | Bound::Lt(v) = g.bound {
                        max_c = max_c.max(v.abs());
                    }
                }
            }
            ClockAction::Reset { guards, resets } => {
                for g in guards {
                    if let Bound::Le(v) | Bound::Lt(v) = g.bound {
                        max_c = max_c.max(v.abs());
                    }
                }
                for &(_, v) in resets {
                    max_c = max_c.max(v.abs());
                }
            }
        }
        actions.push(act);
    }

    let mut inv_parts = Vec::new();
    flatten_op(inv, LeanBinOp::And, &mut inv_parts);
    let mut inv_cs = Vec::new();
    for part in inv_parts {
        let cs = parse_diff_constraint(part, vars, consts)?;
        for c in &cs {
            if let Bound::Le(v) | Bound::Lt(v) = c.bound {
                max_c = max_c.max(v.abs());
            }
        }
        inv_cs.extend(cs);
    }
    let has_tick = actions
        .iter()
        .any(|a| matches!(a, ClockAction::Tick { .. }));
    if !has_tick {
        return None;
    }

    let mut visited: Vec<Dbm> = vec![init_dbm.clone()];
    let mut parents: Vec<Option<(usize, usize)>> = vec![None];
    let mut queue = VecDeque::new();
    queue.push_back(0usize);

    while let Some(z_idx) = queue.pop_front() {
        let zone = visited[z_idx].clone();
        for c in &inv_cs {
            if let Some(neg) = negate_diff(c) {
                let mut bad = zone.clone();
                bad.constrain(neg.i, neg.j, neg.bound);
                bad.canonicalize();
                if !bad.is_empty() {
                    if let Some(trace) =
                        reconstruct_dbm_trace(&visited, &parents, &actions, z_idx, &bad, vars)
                    {
                        if verify_concrete_trace(init, next, inv, consts, &trace) {
                            return Some(DbmOutcome::Refuted { trace });
                        }
                    }
                    return None;
                }
            }
        }
        for (act_idx, act) in actions.iter().enumerate() {
            let mut succ = zone.clone();
            match act {
                ClockAction::Tick { guards, step } => {
                    for g in guards {
                        succ.constrain(g.i, g.j, g.bound);
                    }
                    succ.canonicalize();
                    if succ.is_empty() {
                        continue;
                    }
                    let mut shifted = Dbm::new_zero(vars.len());
                    for i in 0..succ.dim {
                        for j in 0..succ.dim {
                            let b = succ.get(i, j);
                            let nb = if i > 0 && j == 0 {
                                b.add(Bound::Le(*step))
                            } else if i == 0 && j > 0 {
                                b.add(Bound::Le(-*step))
                            } else {
                                b
                            };
                            shifted.set(i, j, nb);
                        }
                    }
                    shifted.canonicalize();
                    succ = shifted;
                }
                ClockAction::Reset { guards, resets } => {
                    for g in guards {
                        succ.constrain(g.i, g.j, g.bound);
                    }
                    succ.canonicalize();
                    if succ.is_empty() {
                        continue;
                    }
                    for &(clk, val) in resets {
                        succ.reset(clk, val);
                    }
                    succ.canonicalize();
                }
            }
            if succ.is_empty() {
                continue;
            }
            succ.extrapolate(max_c);
            if visited.iter().any(|existing| existing.subsumes(&succ)) {
                continue;
            }
            if visited.len() >= MAX_DBM_ZONES {
                return None;
            }
            let next_idx = visited.len();
            visited.push(succ);
            parents.push(Some((z_idx, act_idx)));
            queue.push_back(next_idx);
        }
    }

    Some(DbmOutcome::Proved {
        zones: visited.len(),
    })
}

fn reconstruct_dbm_trace(
    visited: &[Dbm],
    parents: &[Option<(usize, usize)>],
    actions: &[ClockAction],
    end_idx: usize,
    bad_zone: &Dbm,
    vars: &[String],
) -> Option<Vec<BTreeMap<String, ScalarVal>>> {
    let mut chain = Vec::new();
    let mut cur = end_idx;
    while let Some((p, act_idx)) = parents[cur] {
        chain.push((p, act_idx));
        cur = p;
    }
    chain.reverse();
    let mut states = Vec::with_capacity(chain.len() + 1);
    if chain.is_empty() {
        let pt = bad_zone.sample_int_point()?;
        states.push(point_to_state(vars, &pt));
        return Some(states);
    }
    let init_pt = visited[0].sample_int_point()?;
    let mut cur_pt = init_pt;
    states.push(point_to_state(vars, &cur_pt));
    for (_, act_idx) in chain {
        match &actions[act_idx] {
            ClockAction::Tick { step, .. } => {
                for v in &mut cur_pt {
                    *v = v.saturating_add(*step);
                }
            }
            ClockAction::Reset { resets, .. } => {
                for &(clk, val) in resets {
                    cur_pt[clk - 1] = val;
                }
            }
        }
        states.push(point_to_state(vars, &cur_pt));
    }
    Some(states)
}

fn point_to_state(vars: &[String], pt: &[i64]) -> BTreeMap<String, ScalarVal> {
    vars.iter()
        .zip(pt.iter())
        .map(|(v, &val)| (v.clone(), ScalarVal::Int(i128::from(val))))
        .collect()
}
