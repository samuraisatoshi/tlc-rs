use std::collections::{HashMap, VecDeque};

use tla_check::liveness::bt_graph::CheckBits;
use tla_check::liveness::compact_graph::{CompactBehaviorGraph, CompactStep};
use tla_check::liveness::machine_closure::{
    check_machine_closure, MachineClosureResult, MachineClosureViolation,
};
use tla_check::liveness::solution::OrderOfSolution;
use tla_check::liveness::tb_graph::TBGraph;
use tla_check::liveness::LiveExpr;
use tla_eval::context::Context;
use tla_sema::graph::Nid;

#[derive(Clone)]
pub struct OracleEdge {
    pub from: usize,
    pub to: usize,
    pub actions: Vec<bool>,
}

#[derive(Clone)]
pub struct OracleGraph {
    pub nodes: usize,
    pub fps: Vec<u64>,
    pub inits: Vec<usize>,
    pub state_labels: Vec<Vec<bool>>,
    pub edges: Vec<OracleEdge>,
}

pub fn mk_edge(from: usize, to: usize, actions: &[bool]) -> OracleEdge {
    OracleEdge {
        from,
        to,
        actions: actions.to_vec(),
    }
}

pub fn mk_graph(
    fps: &[u64],
    inits: &[usize],
    labels: &[&[bool]],
    edges: Vec<OracleEdge>,
) -> OracleGraph {
    OracleGraph {
        nodes: fps.len(),
        fps: fps.to_vec(),
        inits: inits.to_vec(),
        state_labels: labels.iter().map(|row| row.to_vec()).collect(),
        edges,
    }
}

pub fn state_expr(id: u32) -> LiveExpr {
    LiveExpr::State(Nid(id), Context::empty(), 0, None)
}

pub fn action_expr(id: u32) -> LiveExpr {
    LiveExpr::Action(Nid(id), Context::empty(), 0, None)
}

fn eval_state(labels: &[bool], expr: &LiveExpr) -> bool {
    match expr {
        LiveExpr::State(Nid(id), _, _, _) => labels.get(*id as usize).copied().unwrap_or(false),
        LiveExpr::Bool(b) => *b,
        _ => false,
    }
}

fn eval_action(labels: &[bool], expr: &LiveExpr) -> bool {
    match expr {
        LiveExpr::Action(Nid(id), _, _, _) => labels.get(*id as usize).copied().unwrap_or(false),
        LiveExpr::Bool(b) => *b,
        _ => false,
    }
}

fn tableau_matches(labels: &[bool], tb: &TBGraph, tab_idx: usize) -> bool {
    tb.get_node(tab_idx)
        .state_preds()
        .iter()
        .all(|pred| match pred {
            LiveExpr::Neg(body) => !eval_state(labels, body),
            other => eval_state(labels, other),
        })
}

fn to_check_bits(exprs: &[LiveExpr], labels: &[bool], is_action: bool) -> CheckBits {
    let flags: Vec<bool> = exprs
        .iter()
        .map(|e| {
            if is_action {
                eval_action(labels, e)
            } else {
                eval_state(labels, e)
            }
        })
        .collect();
    CheckBits::from_bools(&flags)
}

impl OracleGraph {
    pub fn to_compact(&self, solutions: &[OrderOfSolution]) -> CompactBehaviorGraph {
        let mut graph = CompactBehaviorGraph::from_solutions(solutions, false);
        let state_bits_for = |node: usize| -> Vec<CheckBits> {
            solutions
                .iter()
                .map(|sol| to_check_bits(sol.state_bin(), &self.state_labels[node], false))
                .collect()
        };
        for &init in &self.inits {
            graph.add_init(self.fps[init], &state_bits_for(init));
        }
        for node in 0..self.nodes {
            let out: Vec<&OracleEdge> = self.edges.iter().filter(|e| e.from == node).collect();
            if out.is_empty() {
                continue;
            }
            let target_fps: Vec<u64> = out.iter().map(|e| self.fps[e.to]).collect();
            let has_dup_fp = target_fps
                .iter()
                .enumerate()
                .any(|(i, fp)| target_fps[i + 1..].contains(fp));
            let per_solution_actions: Vec<Vec<CheckBits>> = solutions
                .iter()
                .map(|sol| {
                    out.iter()
                        .map(|e| to_check_bits(sol.check_action(), &e.actions, true))
                        .collect()
                })
                .collect();
            let per_solution_consistent: Vec<Vec<CheckBits>> = solutions
                .iter()
                .map(|sol| match sol.tableau() {
                    Some(tb) => out
                        .iter()
                        .map(|e| {
                            let flags: Vec<bool> = (0..tb.len())
                                .map(|idx| tableau_matches(&self.state_labels[e.to], tb, idx))
                                .collect();
                            CheckBits::from_bools(&flags)
                        })
                        .collect(),
                    None => Vec::new(),
                })
                .collect();
            let generation: Vec<u32> = (0..out.len() as u32).collect();
            let state_bits = state_bits_for(node);
            graph.record_step(CompactStep {
                current_fp: self.fps[node],
                state_bits: &state_bits,
                target_fps: &target_fps,
                per_solution_actions: &per_solution_actions,
                per_solution_consistent: &per_solution_consistent,
                generation: &generation,
                has_dup_fp,
            });
        }
        graph
    }
}

fn floyd_warshall(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<bool>> {
    let mut reach = vec![vec![false; n]; n];
    for &(u, v) in edges {
        reach[u][v] = true;
    }
    for k in 0..n {
        for i in 0..n {
            if !reach[i][k] {
                continue;
            }
            for j in 0..n {
                reach[i][j] |= reach[k][j];
            }
        }
    }
    reach
}

struct SolOracle {
    has_tableau: bool,
    tab_len: usize,
    offset: usize,
    valid: Vec<bool>,
    init_tabs: Vec<Vec<usize>>,
    good_prod: Vec<bool>,
}

fn build_sol_oracle(graph: &OracleGraph, sol: &OrderOfSolution, offset: usize) -> SolOracle {
    let tab = sol.tableau();
    let tab_len = tab.map_or(1, |t| t.len());
    let prod_n = graph.nodes * tab_len;
    let pid = |s: usize, t: usize| s * tab_len + t;
    let mut valid = vec![false; prod_n];
    let mut init_tabs = vec![Vec::new(); graph.nodes];
    for s in 0..graph.nodes {
        for t in 0..tab_len {
            let ok = tab.is_none_or(|tb| tableau_matches(&graph.state_labels[s], tb, t));
            valid[pid(s, t)] = ok;
            if ok && tab.is_none_or(|tb| t < tb.get_init_cnt()) {
                init_tabs[s].push(t);
            }
        }
    }
    let mut union_good = vec![false; prod_n];
    for pem in sol.pems() {
        let mut all_edges = Vec::new();
        let mut ea_edges = Vec::new();
        for edge in &graph.edges {
            let passes_ea = pem
                .ea_action
                .iter()
                .all(|&idx| eval_action(&edge.actions, &sol.check_action()[idx]));
            let aflags: Vec<bool> = sol
                .check_action()
                .iter()
                .map(|e| eval_action(&edge.actions, e))
                .collect();
            for t in 0..tab_len {
                if !valid[pid(edge.from, t)] {
                    continue;
                }
                let next_len = tab.map_or(1, |tb| tb.get_node(t).next_size());
                for k in 0..next_len {
                    let nt = tab.map_or(0, |tb| tb.get_node(t).next_at(k));
                    if !valid[pid(edge.to, nt)] {
                        continue;
                    }
                    let (u, v) = (pid(edge.from, t), pid(edge.to, nt));
                    all_edges.push((u, v));
                    if passes_ea {
                        ea_edges.push((u, v, aflags.clone()));
                    }
                }
            }
        }
        let ea_pairs: Vec<(usize, usize)> = ea_edges.iter().map(|&(u, v, _)| (u, v)).collect();
        let reach_ea = floyd_warshall(prod_n, &ea_pairs);
        let reach_all = floyd_warshall(prod_n, &all_edges);
        let accepting: Vec<bool> = (0..prod_n)
            .map(|u| {
                if !reach_ea[u][u] {
                    return false;
                }
                let cyc: Vec<usize> = (0..prod_n)
                    .filter(|&x| reach_ea[u][x] && reach_ea[x][u])
                    .collect();
                let ae_s = pem.ae_state.iter().all(|&c| {
                    cyc.iter().any(|&x| {
                        eval_state(&graph.state_labels[x / tab_len], &sol.check_state()[c])
                    })
                });
                let prom = sol.promises().iter().all(|p| {
                    let tb = tab.expect("promise needs tableau");
                    cyc.iter()
                        .any(|&x| tb.get_node(x % tab_len).get_par().is_fulfilling(p))
                });
                let ae_a = pem.ae_action.iter().all(|&c| {
                    ea_edges
                        .iter()
                        .any(|(a, b, f)| cyc.contains(a) && cyc.contains(b) && f[c])
                });
                ae_s && prom && ae_a
            })
            .collect();
        for (p, slot) in union_good.iter_mut().enumerate() {
            *slot |= accepting[p] || (0..prod_n).any(|q| accepting[q] && reach_all[p][q]);
        }
    }
    SolOracle {
        has_tableau: tab.is_some(),
        tab_len,
        offset,
        valid,
        init_tabs,
        good_prod: union_good,
    }
}

fn oracle_check(
    graph: &OracleGraph,
    solutions: &[OrderOfSolution],
) -> (Option<(usize, usize, usize)>, Vec<SolOracle>) {
    let mut oracles = Vec::new();
    let mut total_bits = 0usize;
    for sol in solutions {
        let off = total_bits;
        let o = build_sol_oracle(graph, sol, off);
        if o.has_tableau {
            total_bits += o.tab_len;
        }
        oracles.push(o);
    }
    if graph.inits.is_empty() {
        return (None, oracles);
    }
    let reachable = count_oracle_reachable(graph);
    if solutions.is_empty() {
        return (Some((0, reachable, 0)), oracles);
    }
    let words = total_bits.div_ceil(64);
    let mut free_good = vec![false; graph.nodes];
    let mut good_masks = vec![vec![0u64; words].into_boxed_slice(); graph.nodes];
    let mut init_masks = vec![vec![0u64; words].into_boxed_slice(); graph.nodes];
    for o in &oracles {
        if !o.has_tableau {
            for (s, slot) in free_good.iter_mut().enumerate() {
                *slot |= o.good_prod[s];
            }
            continue;
        }
        for s in 0..graph.nodes {
            for t in 0..o.tab_len {
                if o.good_prod[s * o.tab_len + t] {
                    let bit = o.offset + t;
                    good_masks[s][bit >> 6] |= 1u64 << (bit & 63);
                }
            }
            for &t in &o.init_tabs[s] {
                let bit = o.offset + t;
                init_masks[s][bit >> 6] |= 1u64 << (bit & 63);
            }
        }
    }
    let mut visited: HashMap<(usize, Box<[u64]>), usize> = HashMap::new();
    let mut queue: VecDeque<(usize, Box<[u64]>, usize)> = VecDeque::new();
    let mut has_good = vec![false; graph.nodes];
    let mut has_dead = vec![false; graph.nodes];
    let mut first_dist: Option<usize> = None;
    for &init in &graph.inits {
        let key = (init, init_masks[init].clone());
        if visited.contains_key(&key) {
            continue;
        }
        visited.insert(key.clone(), 0);
        queue.push_back((init, key.1, 0));
    }
    while let Some((s, mask, dist)) = queue.pop_front() {
        let ok = free_good[s]
            || mask
                .iter()
                .zip(good_masks[s].iter())
                .any(|(&a, &b)| (a & b) != 0);
        if ok {
            has_good[s] = true;
        } else {
            has_dead[s] = true;
            if first_dist.is_none() {
                first_dist = Some(dist);
            }
        }
        let mut nexts = Vec::new();
        for edge in &graph.edges {
            if edge.from == s && !nexts.contains(&edge.to) {
                nexts.push(edge.to);
            }
        }
        for ns in nexts {
            let mut nm = vec![0u64; words].into_boxed_slice();
            for (sol, o) in solutions.iter().zip(oracles.iter()) {
                if !o.has_tableau {
                    continue;
                }
                let tb = sol.tableau().expect("tableau");
                for t in 0..o.tab_len {
                    let bit = o.offset + t;
                    if ((mask[bit >> 6] >> (bit & 63)) & 1) == 0 || !o.valid[s * o.tab_len + t] {
                        continue;
                    }
                    for k in 0..tb.get_node(t).next_size() {
                        let nt = tb.get_node(t).next_at(k);
                        if o.valid[ns * o.tab_len + nt] {
                            let nbit = o.offset + nt;
                            nm[nbit >> 6] |= 1u64 << (nbit & 63);
                        }
                    }
                }
            }
            let key = (ns, nm.clone());
            if let std::collections::hash_map::Entry::Vacant(e) = visited.entry(key) {
                e.insert(dist + 1);
                queue.push_back((ns, nm, dist + 1));
            }
        }
    }
    let fair = (0..graph.nodes)
        .filter(|&s| has_good[s] && !has_dead[s])
        .count();
    (first_dist.map(|d| (d, reachable, fair)), oracles)
}

fn count_oracle_reachable(graph: &OracleGraph) -> usize {
    let mut seen = vec![false; graph.nodes];
    let mut q = VecDeque::new();
    for &init in &graph.inits {
        if !seen[init] {
            seen[init] = true;
            q.push_back(init);
        }
    }
    while let Some(s) = q.pop_front() {
        for edge in &graph.edges {
            if edge.from == s && !seen[edge.to] {
                seen[edge.to] = true;
                q.push_back(edge.to);
            }
        }
    }
    seen.into_iter().filter(|&v| v).count()
}

fn assert_prefix_is_dead(
    graph: &OracleGraph,
    solutions: &[OrderOfSolution],
    oracles: &[SolOracle],
    witness_path: &[u64],
) {
    let path: Vec<usize> = witness_path
        .iter()
        .map(|&fp| graph.fps.iter().position(|&x| x == fp).expect("fp"))
        .collect();
    for (sol, o) in solutions.iter().zip(oracles.iter()) {
        if !o.has_tableau {
            assert!(!o.good_prod[*path.last().expect("non-empty")]);
            continue;
        }
        let tb = sol.tableau().expect("tableau");
        let mut active: Vec<bool> = vec![false; o.tab_len];
        for &t in &o.init_tabs[path[0]] {
            active[t] = true;
        }
        for &ns in &path[1..] {
            let mut next_active = vec![false; o.tab_len];
            for (t, &is_active) in active.iter().enumerate().take(o.tab_len) {
                if !is_active {
                    continue;
                }
                for k in 0..tb.get_node(t).next_size() {
                    let nt = tb.get_node(t).next_at(k);
                    if o.valid[ns * o.tab_len + nt] {
                        next_active[nt] = true;
                    }
                }
            }
            active = next_active;
        }
        let end = *path.last().expect("non-empty");
        for (t, &live) in active.iter().enumerate() {
            assert!(
                !(live && o.good_prod[end * o.tab_len + t]),
                "prefix {witness_path:?} can still extend to fair cycle via tab {t}"
            );
        }
    }
}

pub fn assert_matches_oracle(
    graph: &OracleGraph,
    solutions: &[OrderOfSolution],
    name: &str,
) -> Option<MachineClosureViolation> {
    let compact = graph.to_compact(solutions);
    let got = check_machine_closure(solutions, &compact);
    let (expected, oracles) = oracle_check(graph, solutions);
    match (got, expected) {
        (MachineClosureResult::Closed, None) => None,
        (MachineClosureResult::Violated(v), Some((exp_dist, exp_reach, exp_fair))) => {
            assert!(!v.witness_path.is_empty());
            let init_fps: Vec<u64> = graph.inits.iter().map(|&s| graph.fps[s]).collect();
            assert!(init_fps.contains(&v.witness_path[0]), "{name}: init fp");
            assert_eq!(v.witness_path.last(), Some(&v.dead_fp), "{name}: last fp");
            assert_eq!(compact.node_fp(v.dead_state), v.dead_fp, "{name}: dead_fp");
            for pair in v.witness_path.windows(2) {
                let has_edge = graph
                    .edges
                    .iter()
                    .any(|e| graph.fps[e.from] == pair[0] && graph.fps[e.to] == pair[1]);
                assert!(has_edge, "{name}: witness step {pair:?} not a real edge");
            }
            assert_eq!(v.reachable_count, exp_reach, "{name}: reachable_count");
            assert_eq!(v.fair_reachable_count, exp_fair, "{name}: fair_count");
            assert_eq!(v.witness_path.len() - 1, exp_dist, "{name}: witness dist");
            assert_prefix_is_dead(graph, solutions, &oracles, &v.witness_path);
            Some(v)
        }
        (g, e) => panic!("{name}: verdict mismatch: got={g:?} expected={e:?}"),
    }
}
