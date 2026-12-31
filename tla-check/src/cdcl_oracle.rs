use crate::cdcl_lrat::{
    build_empty_hints, build_learnt_hints, decode_clause_lits, finalize_cert, luby,
    preprocess_clauses, verify_model, Level0Reason, PreprocessResult,
};
use crate::proof_cert::{ProofStep, SatProofCert};
use crate::witness_port::{CertifiedSatVerdict, Clause, Literal, SatVerdict, WitnessOraclePort};

pub struct CdclOracle;

const DEFAULT_MAX_CONFLICTS: usize = 1_000_000;
const VAR_DECAY: f64 = 0.95;
const RESCALE_LIMIT: f64 = 1e100;
const RESCALE_FACTOR: f64 = 1e-100;
const RESTART_BASE: usize = 100;

impl WitnessOraclePort for CdclOracle {
    fn solve(&self, clauses: &[Clause]) -> SatVerdict {
        match self.solve_certified(clauses) {
            CertifiedSatVerdict::Sat(model) => SatVerdict::Sat(model),
            CertifiedSatVerdict::Unsat(_) => SatVerdict::Unsat,
            CertifiedSatVerdict::Unknown(msg) => SatVerdict::Unknown(msg),
        }
    }

    fn solve_certified(&self, clauses: &[Clause]) -> CertifiedSatVerdict {
        solve_certified_with_config(clauses, DEFAULT_MAX_CONFLICTS, RESTART_BASE)
    }
}

#[cfg(test)]
pub(crate) fn solve_with_config(
    clauses: &[Clause],
    max_conflicts: usize,
    restart_base: usize,
) -> SatVerdict {
    match solve_certified_with_config(clauses, max_conflicts, restart_base) {
        CertifiedSatVerdict::Sat(model) => SatVerdict::Sat(model),
        CertifiedSatVerdict::Unsat(_) => SatVerdict::Unsat,
        CertifiedSatVerdict::Unknown(msg) => SatVerdict::Unknown(msg),
    }
}

pub(crate) fn solve_certified_with_config(
    clauses: &[Clause],
    max_conflicts: usize,
    restart_base: usize,
) -> CertifiedSatVerdict {
    let (vars, units, multi, early_empty) = match preprocess_clauses(clauses) {
        PreprocessResult::Early(verdict) => return verdict,
        PreprocessResult::Ready {
            vars,
            units,
            multi,
            early_empty,
        } => (vars, units, multi, early_empty),
    };
    let mut state = CdclState::new(
        vars.len(),
        max_conflicts,
        restart_base.max(1),
        (clauses.len() as u64) + 1,
    );
    if let Some(orig_cid) = early_empty {
        state.push_empty_step(vec![orig_cid]);
        return finalize_cert(clauses, state.build_cert(clauses));
    }
    for (orig_cid, lit) in units {
        match state.lit_value(lit) {
            Some(true) => {}
            Some(false) => {
                let hints = build_empty_hints(
                    &[lit >> 1],
                    orig_cid,
                    &state.level0_reason,
                    &state.trail_pos,
                );
                state.push_empty_step(hints);
                return finalize_cert(clauses, state.build_cert(clauses));
            }
            None => state.enqueue_level0(lit, orig_cid, Vec::new()),
        }
    }
    for (orig_cid, lits) in multi {
        state.add_clause(lits, orig_cid);
    }
    match state.solve(&vars) {
        SolveResult::Sat(model) => {
            if verify_model(clauses, &model) {
                CertifiedSatVerdict::Sat(model)
            } else {
                CertifiedSatVerdict::Unknown("internal model verification failed".to_string())
            }
        }
        SolveResult::Unsat => finalize_cert(clauses, state.build_cert(clauses)),
        SolveResult::Unknown(msg) => CertifiedSatVerdict::Unknown(msg),
    }
}

enum SolveResult {
    Sat(Vec<Literal>),
    Unsat,
    Unknown(String),
}

struct CdclState {
    num_vars: usize,
    clauses: Vec<Vec<usize>>,
    clause_ids: Vec<u64>,
    next_id: u64,
    steps: Vec<ProofStep>,
    watches: Vec<Vec<usize>>,
    assigns: Vec<Option<bool>>,
    saved_phase: Vec<bool>,
    levels: Vec<usize>,
    reasons: Vec<Option<usize>>,
    level0_reason: Vec<Option<Level0Reason>>,
    trail_pos: Vec<Option<usize>>,
    trail: Vec<usize>,
    trail_lim: Vec<usize>,
    qhead: usize,
    activity: Vec<f64>,
    var_inc: f64,
    seen: Vec<bool>,
    conflicts: usize,
    max_conflicts: usize,
    restart_base: usize,
}

impl CdclState {
    fn new(num_vars: usize, max_conflicts: usize, restart_base: usize, next_id: u64) -> Self {
        Self {
            num_vars,
            clauses: Vec::new(),
            clause_ids: Vec::new(),
            next_id,
            steps: Vec::new(),
            watches: vec![Vec::new(); num_vars * 2],
            assigns: vec![None; num_vars],
            saved_phase: vec![false; num_vars],
            levels: vec![0; num_vars],
            reasons: vec![None; num_vars],
            level0_reason: vec![None; num_vars],
            trail_pos: vec![None; num_vars],
            trail: Vec::with_capacity(num_vars),
            trail_lim: Vec::new(),
            qhead: 0,
            activity: vec![0.0; num_vars],
            var_inc: 1.0,
            seen: vec![false; num_vars],
            conflicts: 0,
            max_conflicts,
            restart_base,
        }
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn push_empty_step(&mut self, hints: Vec<u64>) {
        let id = self.alloc_id();
        self.steps.push(ProofStep {
            id,
            clause: Vec::new(),
            hints,
        });
    }

    fn build_cert(&self, clauses: &[Clause]) -> SatProofCert {
        SatProofCert {
            label: "cdcl".to_string(),
            cnf: clauses.to_vec(),
            steps: self.steps.clone(),
        }
    }

    fn decision_level(&self) -> usize {
        self.trail_lim.len()
    }

    fn lit_value(&self, lit: usize) -> Option<bool> {
        let var = lit >> 1;
        let is_neg = (lit & 1) == 1;
        self.assigns[var].map(|val| if is_neg { !val } else { val })
    }

    fn add_clause(&mut self, lits: Vec<usize>, cid: u64) {
        let idx = self.clauses.len();
        let w0 = lits[0];
        let w1 = lits[1];
        self.clauses.push(lits);
        self.clause_ids.push(cid);
        self.watches[w0].push(idx);
        self.watches[w1].push(idx);
    }

    fn enqueue_level0(&mut self, lit: usize, cid: u64, dep_vars: Vec<usize>) {
        let var = lit >> 1;
        if self.assigns[var].is_some() {
            return;
        }
        let pos = self.trail.len();
        self.assigns[var] = Some((lit & 1) == 0);
        self.levels[var] = 0;
        self.reasons[var] = None;
        self.level0_reason[var] = Some(Level0Reason {
            cid,
            vars: dep_vars,
        });
        self.trail_pos[var] = Some(pos);
        self.trail.push(lit);
    }

    fn enqueue(&mut self, lit: usize, reason: Option<usize>) -> bool {
        match self.lit_value(lit) {
            Some(true) => true,
            Some(false) => false,
            None => {
                let var = lit >> 1;
                let lvl = self.decision_level();
                let pos = self.trail.len();
                self.assigns[var] = Some((lit & 1) == 0);
                self.levels[var] = lvl;
                self.reasons[var] = reason;
                if lvl == 0 {
                    if let Some(cidx) = reason {
                        let cid = self.clause_ids[cidx];
                        let deps: Vec<usize> = self.clauses[cidx]
                            .iter()
                            .map(|&l| l >> 1)
                            .filter(|&v| v != var)
                            .collect();
                        self.level0_reason[var] = Some(Level0Reason { cid, vars: deps });
                        self.trail_pos[var] = Some(pos);
                    }
                }
                self.trail.push(lit);
                true
            }
        }
    }

    fn propagate(&mut self) -> Option<usize> {
        while self.qhead < self.trail.len() {
            let false_lit = self.trail[self.qhead] ^ 1;
            self.qhead += 1;
            let mut ws = std::mem::take(&mut self.watches[false_lit]);
            let mut i = 0;
            let mut conflict = None;
            while i < ws.len() {
                let cidx = ws[i];
                if self.clauses[cidx][0] == false_lit {
                    self.clauses[cidx].swap(0, 1);
                }
                let first = self.clauses[cidx][0];
                if self.lit_value(first) == Some(true) {
                    i += 1;
                    continue;
                }
                let mut found_new = false;
                for k in 2..self.clauses[cidx].len() {
                    if self.lit_value(self.clauses[cidx][k]) != Some(false) {
                        self.clauses[cidx].swap(1, k);
                        let new_watch = self.clauses[cidx][1];
                        self.watches[new_watch].push(cidx);
                        ws.swap_remove(i);
                        found_new = true;
                        break;
                    }
                }
                if found_new {
                    continue;
                }
                i += 1;
                if self.lit_value(first) == Some(false) {
                    conflict = Some(cidx);
                    break;
                }
                self.enqueue(first, Some(cidx));
            }
            if !self.watches[false_lit].is_empty() {
                ws.append(&mut self.watches[false_lit]);
            }
            self.watches[false_lit] = ws;
            if conflict.is_some() {
                return conflict;
            }
        }
        None
    }

    fn bump_var(&mut self, var: usize) {
        self.activity[var] += self.var_inc;
        if self.activity[var] > RESCALE_LIMIT {
            for act in &mut self.activity {
                *act *= RESCALE_FACTOR;
            }
            self.var_inc *= RESCALE_FACTOR;
        }
    }

    fn analyze(&mut self, conflict: usize) -> (Vec<usize>, usize, Vec<u64>) {
        let mut learnt = vec![0usize];
        let mut path_c = 0usize;
        let mut p_var: Option<usize> = None;
        let mut index = self.trail.len();
        let mut cidx = conflict;
        let cur_level = self.decision_level();
        let mut resolved_cids = Vec::new();
        let mut level0_seeds = Vec::new();
        let conflict_cid = self.clause_ids[conflict];
        let uip_lit = loop {
            let clause = self.clauses[cidx].clone();
            if cidx != conflict {
                resolved_cids.push(self.clause_ids[cidx]);
            }
            for q in clause {
                let q_var = q >> 1;
                if p_var == Some(q_var) {
                    continue;
                }
                if self.levels[q_var] == 0 {
                    level0_seeds.push(q_var);
                    continue;
                }
                if !self.seen[q_var] {
                    self.seen[q_var] = true;
                    self.bump_var(q_var);
                    if self.levels[q_var] >= cur_level {
                        path_c += 1;
                    } else {
                        learnt.push(q);
                    }
                }
            }
            loop {
                index -= 1;
                if self.seen[self.trail[index] >> 1] {
                    break;
                }
            }
            let lit = self.trail[index];
            let var = lit >> 1;
            self.seen[var] = false;
            path_c -= 1;
            p_var = Some(var);
            if path_c == 0 {
                break lit;
            }
            cidx = self.reasons[var].expect("propagated literal must have reason");
        };
        learnt[0] = uip_lit ^ 1;
        for &lit in &learnt[1..] {
            self.seen[lit >> 1] = false;
        }
        let bt_level = if learnt.len() == 1 {
            0
        } else {
            let mut max_idx = 1;
            let mut max_lvl = self.levels[learnt[1] >> 1];
            for (idx, &lit) in learnt.iter().enumerate().skip(2) {
                let lvl = self.levels[lit >> 1];
                if lvl > max_lvl {
                    max_lvl = lvl;
                    max_idx = idx;
                }
            }
            learnt.swap(1, max_idx);
            max_lvl
        };
        self.var_inc /= VAR_DECAY;
        let hints = build_learnt_hints(
            &level0_seeds,
            &resolved_cids,
            conflict_cid,
            &self.level0_reason,
            &self.trail_pos,
        );
        (learnt, bt_level, hints)
    }

    fn backtrack(&mut self, target_level: usize) {
        if self.decision_level() <= target_level {
            return;
        }
        let lim = self.trail_lim[target_level];
        for i in lim..self.trail.len() {
            let var = self.trail[i] >> 1;
            if let Some(val) = self.assigns[var] {
                self.saved_phase[var] = val;
            }
            self.assigns[var] = None;
            self.reasons[var] = None;
        }
        self.trail.truncate(lim);
        self.trail_lim.truncate(target_level);
        self.qhead = self.trail.len();
    }

    fn pick_branch_var(&self) -> Option<usize> {
        let mut best: Option<(usize, f64)> = None;
        for var in 0..self.num_vars {
            if self.assigns[var].is_some() {
                continue;
            }
            let act = self.activity[var];
            match best {
                None => best = Some((var, act)),
                Some((_, best_act)) if act > best_act => best = Some((var, act)),
                _ => {}
            }
        }
        best.map(|(var, _)| var)
    }

    fn solve(&mut self, vars: &[u32]) -> SolveResult {
        let mut restart_count = 0usize;
        let mut next_restart = self.restart_base.saturating_mul(luby(restart_count));
        loop {
            if let Some(conflict) = self.propagate() {
                self.conflicts += 1;
                if self.decision_level() == 0 {
                    let conflict_vars: Vec<usize> =
                        self.clauses[conflict].iter().map(|&l| l >> 1).collect();
                    let hints = build_empty_hints(
                        &conflict_vars,
                        self.clause_ids[conflict],
                        &self.level0_reason,
                        &self.trail_pos,
                    );
                    self.push_empty_step(hints);
                    return SolveResult::Unsat;
                }
                if self.conflicts >= self.max_conflicts {
                    return SolveResult::Unknown("conflict budget exceeded".to_string());
                }
                let (learnt, bt_level, hints) = self.analyze(conflict);
                let learnt_id = self.alloc_id();
                self.steps.push(ProofStep {
                    id: learnt_id,
                    clause: decode_clause_lits(&learnt, vars),
                    hints,
                });
                self.backtrack(bt_level);
                if learnt.len() == 1 {
                    let lit = learnt[0];
                    match self.lit_value(lit) {
                        Some(true) => {}
                        Some(false) => {
                            let eh = build_empty_hints(
                                &[lit >> 1],
                                learnt_id,
                                &self.level0_reason,
                                &self.trail_pos,
                            );
                            self.push_empty_step(eh);
                            return SolveResult::Unsat;
                        }
                        None => self.enqueue_level0(lit, learnt_id, Vec::new()),
                    }
                } else {
                    let w0 = learnt[0];
                    let new_idx = self.clauses.len();
                    self.add_clause(learnt, learnt_id);
                    self.enqueue(w0, Some(new_idx));
                }
            } else {
                if self.conflicts >= next_restart {
                    self.backtrack(0);
                    restart_count = restart_count.saturating_add(1);
                    next_restart = self
                        .conflicts
                        .saturating_add(self.restart_base.saturating_mul(luby(restart_count)));
                }
                match self.pick_branch_var() {
                    Some(var) => {
                        self.trail_lim.push(self.trail.len());
                        self.enqueue((var << 1) | usize::from(!self.saved_phase[var]), None);
                    }
                    None => {
                        let model = (0..self.num_vars)
                            .map(|var| {
                                if self.assigns[var].unwrap_or(false) {
                                    Literal::pos(vars[var])
                                } else {
                                    Literal::neg(vars[var])
                                }
                            })
                            .collect();
                        return SolveResult::Sat(model);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "cdcl_oracle_tests.rs"]
mod tests;
