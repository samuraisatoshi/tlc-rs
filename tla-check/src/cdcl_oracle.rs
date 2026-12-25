use crate::witness_port::{Clause, Literal, SatVerdict, WitnessOraclePort};

pub struct CdclOracle;

const DEFAULT_MAX_CONFLICTS: usize = 1_000_000;
const VAR_DECAY: f64 = 0.95;
const RESCALE_LIMIT: f64 = 1e100;
const RESCALE_FACTOR: f64 = 1e-100;
const RESTART_BASE: usize = 100;

impl WitnessOraclePort for CdclOracle {
    fn solve(&self, clauses: &[Clause]) -> SatVerdict {
        if clauses.is_empty() {
            return SatVerdict::Sat(Vec::new());
        }
        let mut max_var = 0u32;
        for clause in clauses {
            for lit in &clause.0 {
                if lit.var == 0 {
                    return SatVerdict::Unknown("literal variable index must be >= 1".to_string());
                }
                if lit.var > max_var {
                    max_var = lit.var;
                }
            }
        }
        if max_var == 0 {
            return SatVerdict::Unsat;
        }
        let num_vars = max_var as usize;
        let mut state = CdclState::new(num_vars, DEFAULT_MAX_CONFLICTS);
        for clause in clauses {
            let mut lits = Vec::with_capacity(clause.0.len());
            let mut tautology = false;
            for lit in &clause.0 {
                let code = encode_lit(*lit);
                if lits.contains(&(code ^ 1)) {
                    tautology = true;
                    break;
                }
                if !lits.contains(&code) {
                    lits.push(code);
                }
            }
            if tautology {
                continue;
            }
            match lits.len() {
                0 => return SatVerdict::Unsat,
                1 => {
                    if !state.enqueue(lits[0], None) {
                        return SatVerdict::Unsat;
                    }
                }
                _ => state.add_clause(lits),
            }
        }
        state.solve()
    }
}

fn encode_lit(lit: Literal) -> usize {
    let var = (lit.var - 1) as usize;
    (var << 1) | usize::from(!lit.positive)
}

fn luby(mut x: usize) -> usize {
    let mut size = 1usize;
    let mut seq = 0usize;
    while size < x + 1 {
        seq += 1;
        size = 2 * size + 1;
    }
    while size - 1 != x {
        size = (size - 1) >> 1;
        seq -= 1;
        x %= size;
    }
    1usize << seq
}

struct CdclState {
    num_vars: usize,
    clauses: Vec<Vec<usize>>,
    watches: Vec<Vec<usize>>,
    assigns: Vec<Option<bool>>,
    saved_phase: Vec<bool>,
    levels: Vec<usize>,
    reasons: Vec<Option<usize>>,
    trail: Vec<usize>,
    trail_lim: Vec<usize>,
    qhead: usize,
    activity: Vec<f64>,
    var_inc: f64,
    seen: Vec<bool>,
    conflicts: usize,
    max_conflicts: usize,
}

impl CdclState {
    fn new(num_vars: usize, max_conflicts: usize) -> Self {
        Self {
            num_vars,
            clauses: Vec::new(),
            watches: vec![Vec::new(); num_vars * 2],
            assigns: vec![None; num_vars],
            saved_phase: vec![false; num_vars],
            levels: vec![0; num_vars],
            reasons: vec![None; num_vars],
            trail: Vec::with_capacity(num_vars),
            trail_lim: Vec::new(),
            qhead: 0,
            activity: vec![0.0; num_vars],
            var_inc: 1.0,
            seen: vec![false; num_vars],
            conflicts: 0,
            max_conflicts,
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

    fn add_clause(&mut self, lits: Vec<usize>) {
        let idx = self.clauses.len();
        let w0 = lits[0];
        let w1 = lits[1];
        self.clauses.push(lits);
        self.watches[w0].push(idx);
        self.watches[w1].push(idx);
    }

    fn enqueue(&mut self, lit: usize, reason: Option<usize>) -> bool {
        match self.lit_value(lit) {
            Some(true) => true,
            Some(false) => false,
            None => {
                let var = lit >> 1;
                let val = (lit & 1) == 0;
                self.assigns[var] = Some(val);
                self.levels[var] = self.decision_level();
                self.reasons[var] = reason;
                self.trail.push(lit);
                true
            }
        }
    }

    fn propagate(&mut self) -> Option<usize> {
        while self.qhead < self.trail.len() {
            let p = self.trail[self.qhead];
            self.qhead += 1;
            let false_lit = p ^ 1;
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

    fn analyze(&mut self, conflict: usize) -> (Vec<usize>, usize) {
        let mut learnt = vec![0usize];
        let mut path_c = 0usize;
        let mut p_var: Option<usize> = None;
        let mut index = self.trail.len();
        let mut cidx = conflict;
        let cur_level = self.decision_level();
        let uip_lit = loop {
            let clause = self.clauses[cidx].clone();
            for q in clause {
                let q_var = q >> 1;
                if p_var == Some(q_var) {
                    continue;
                }
                if !self.seen[q_var] && self.levels[q_var] > 0 {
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
                let lit = self.trail[index];
                if self.seen[lit >> 1] {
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
        (learnt, bt_level)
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

    fn solve(&mut self) -> SatVerdict {
        let mut restart_count = 0usize;
        let mut next_restart = RESTART_BASE * luby(restart_count);
        loop {
            if let Some(conflict) = self.propagate() {
                self.conflicts += 1;
                if self.decision_level() == 0 {
                    return SatVerdict::Unsat;
                }
                if self.conflicts >= self.max_conflicts {
                    return SatVerdict::Unknown("conflict budget exceeded".to_string());
                }
                let (learnt, bt_level) = self.analyze(conflict);
                self.backtrack(bt_level);
                if learnt.len() == 1 {
                    if !self.enqueue(learnt[0], None) {
                        return SatVerdict::Unsat;
                    }
                } else {
                    let w0 = learnt[0];
                    let new_idx = self.clauses.len();
                    self.add_clause(learnt);
                    self.enqueue(w0, Some(new_idx));
                }
            } else {
                if self.conflicts >= next_restart {
                    self.backtrack(0);
                    restart_count += 1;
                    next_restart = self.conflicts + RESTART_BASE * luby(restart_count);
                }
                match self.pick_branch_var() {
                    Some(var) => {
                        self.trail_lim.push(self.trail.len());
                        let lit = (var << 1) | usize::from(!self.saved_phase[var]);
                        self.enqueue(lit, None);
                    }
                    None => {
                        let model = (0..self.num_vars)
                            .map(|var| {
                                let dimacs = (var + 1) as u32;
                                if self.assigns[var].unwrap_or(false) {
                                    Literal::pos(dimacs)
                                } else {
                                    Literal::neg(dimacs)
                                }
                            })
                            .collect();
                        return SatVerdict::Sat(model);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval_clauses(clauses: &[Clause], model: &[Literal]) -> bool {
        clauses.iter().all(|clause| {
            clause.0.iter().any(|lit| {
                let assigned = model
                    .iter()
                    .find(|m| m.var == lit.var)
                    .map(|m| m.positive)
                    .unwrap_or(false);
                assigned == lit.positive
            })
        })
    }

    fn bruteforce_sat(num_vars: u32, clauses: &[Clause]) -> bool {
        let total = 1usize << num_vars;
        for mask in 0..total {
            let ok = clauses.iter().all(|clause| {
                clause.0.iter().any(|lit| {
                    let val = ((mask >> (lit.var - 1)) & 1) == 1;
                    val == lit.positive
                })
            });
            if ok {
                return true;
            }
        }
        false
    }

    fn pigeonhole_clauses(pigeons: u32, holes: u32) -> Vec<Clause> {
        let var = |p: u32, h: u32| -> u32 { p * holes + h + 1 };
        let mut clauses = Vec::new();
        for p in 0..pigeons {
            let lits = (0..holes).map(|h| Literal::pos(var(p, h))).collect();
            clauses.push(Clause(lits));
        }
        for h in 0..holes {
            for p1 in 0..pigeons {
                for p2 in (p1 + 1)..pigeons {
                    clauses.push(Clause(vec![
                        Literal::neg(var(p1, h)),
                        Literal::neg(var(p2, h)),
                    ]));
                }
            }
        }
        clauses
    }

    fn xorshift64(state: &mut u64) -> u64 {
        let mut x = *state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *state = x;
        x
    }

    #[test]
    fn cdcl_handles_sat_unsat_empty_tautology_and_invalid_var() {
        let oracle = CdclOracle;
        assert_eq!(oracle.solve(&[]), SatVerdict::Sat(Vec::new()));
        assert_eq!(oracle.solve(&[Clause(Vec::new())]), SatVerdict::Unsat);
        let taut = vec![Clause(vec![Literal::pos(1), Literal::neg(1)])];
        match oracle.solve(&taut) {
            SatVerdict::Sat(model) => assert!(eval_clauses(&taut, &model)),
            other => panic!("expected Sat for tautology, got {other:?}"),
        }
        let dup_sat = vec![
            Clause(vec![Literal::pos(1), Literal::pos(1), Literal::pos(2)]),
            Clause(vec![Literal::neg(1), Literal::neg(1)]),
        ];
        match oracle.solve(&dup_sat) {
            SatVerdict::Sat(model) => assert!(eval_clauses(&dup_sat, &model)),
            other => panic!("expected Sat for dup formula, got {other:?}"),
        }
        let unsat = vec![Clause(vec![Literal::pos(1)]), Clause(vec![Literal::neg(1)])];
        assert_eq!(oracle.solve(&unsat), SatVerdict::Unsat);
        let invalid = oracle.solve(&[Clause(vec![Literal::pos(0)])]);
        assert_eq!(
            invalid,
            SatVerdict::Unknown("literal variable index must be >= 1".to_string())
        );
    }

    #[test]
    fn cdcl_proves_pigeonhole_3_2_and_4_3_unsat() {
        let oracle = CdclOracle;
        assert_eq!(oracle.solve(&pigeonhole_clauses(3, 2)), SatVerdict::Unsat);
        assert_eq!(oracle.solve(&pigeonhole_clauses(4, 3)), SatVerdict::Unsat);
    }

    #[test]
    fn cdcl_matches_bruteforce_oracle_on_random_3sat_corpus() {
        let oracle = CdclOracle;
        let mut rng = 0x5EED_CAFE_BABE_1234u64;
        for case_idx in 0..120usize {
            let n = 6 + (case_idx % 3) as u32;
            let m = 22 + (case_idx % 15);
            let mut clauses = Vec::with_capacity(m);
            for _ in 0..m {
                let mut lits = Vec::with_capacity(3);
                for _ in 0..3 {
                    let var = 1 + (xorshift64(&mut rng) % n as u64) as u32;
                    let positive = (xorshift64(&mut rng) & 1) == 1;
                    lits.push(if positive {
                        Literal::pos(var)
                    } else {
                        Literal::neg(var)
                    });
                }
                clauses.push(Clause(lits));
            }
            let expected_sat = bruteforce_sat(n, &clauses);
            match oracle.solve(&clauses) {
                SatVerdict::Sat(model) => {
                    assert!(
                        expected_sat,
                        "case {case_idx}: solver returned Sat on Unsat"
                    );
                    assert!(
                        eval_clauses(&clauses, &model),
                        "case {case_idx}: returned model fails clauses"
                    );
                }
                SatVerdict::Unsat => {
                    assert!(
                        !expected_sat,
                        "case {case_idx}: solver returned Unsat on Sat"
                    );
                }
                SatVerdict::Unknown(reason) => {
                    panic!("case {case_idx}: unexpected Unknown({reason})");
                }
            }
        }
    }
}
