use std::collections::VecDeque;

use tla_check::liveness::bt_graph::CheckBits;
use tla_check::liveness::compact_graph::{CompactBehaviorGraph, CompactStep};
use tla_check::liveness::machine_closure::{check_machine_closure, MachineClosureViolation};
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

fn oracle_good_states(graph: &OracleGraph, solutions: &[OrderOfSolution]) -> Vec<bool> {
    let mut fair_state = vec![false; graph.nodes];
    for sol in solutions {
        let tab = sol.tableau();
        let tab_len = tab.map_or(1, |t| t.len());
        let prod_n = graph.nodes * tab_len;
        let pid = |s: usize, t: usize| s * tab_len + t;
        let mut init_tabs = vec![0u64; graph.nodes];
        let mut valid = vec![false; prod_n];
        for s in 0..graph.nodes {
            for t in 0..tab_len {
                let ok = tab.is_none_or(|tb| tableau_matches(&graph.state_labels[s], tb, t));
                valid[pid(s, t)] = ok;
                if ok && tab.is_none_or(|tb| t < tb.get_init_cnt()) {
                    init_tabs[s] |= 1u64 << t;
                }
            }
        }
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
            let good_prod: Vec<bool> = (0..prod_n)
                .map(|p| accepting[p] || (0..prod_n).any(|q| accepting[q] && reach_all[p][q]))
                .collect();
            if tab.is_none() {
                for (s, slot) in fair_state.iter_mut().enumerate() {
                    *slot |= good_prod[pid(s, 0)];
                }
            } else {
                mark_oracle_tableau(
                    graph,
                    tab,
                    tab_len,
                    &init_tabs,
                    &valid,
                    &good_prod,
                    &mut fair_state,
                );
            }
        }
    }
    fair_state
}

fn mark_oracle_tableau(
    graph: &OracleGraph,
    tab: Option<&TBGraph>,
    tab_len: usize,
    init_tabs: &[u64],
    valid: &[bool],
    good_prod: &[bool],
    fair_state: &mut [bool],
) {
    let pid = |s: usize, t: usize| s * tab_len + t;
    let mut seen: Vec<(usize, u64)> = Vec::new();
    let mut q: VecDeque<(usize, u64)> = VecDeque::new();
    let mut has_good = vec![false; graph.nodes];
    let mut has_dead = vec![false; graph.nodes];
    for &init in &graph.inits {
        let pair = (init, init_tabs[init]);
        if !seen.contains(&pair) {
            seen.push(pair);
            q.push_back(pair);
        }
    }
    while let Some((s, mask)) = q.pop_front() {
        let ok = (0..tab_len).any(|t| ((mask >> t) & 1) != 0 && good_prod[pid(s, t)]);
        if ok {
            has_good[s] = true;
        } else {
            has_dead[s] = true;
        }
        let mut nexts = Vec::new();
        for edge in &graph.edges {
            if edge.from == s && !nexts.contains(&edge.to) {
                nexts.push(edge.to);
            }
        }
        for ns in nexts {
            let mut nm = 0u64;
            if let Some(tb) = tab {
                for t in 0..tab_len {
                    if ((mask >> t) & 1) == 0 {
                        continue;
                    }
                    for k in 0..tb.get_node(t).next_size() {
                        let nt = tb.get_node(t).next_at(k);
                        if valid[pid(ns, nt)] {
                            nm |= 1u64 << nt;
                        }
                    }
                }
            }
            let pair = (ns, nm);
            if !seen.contains(&pair) {
                seen.push(pair);
                q.push_back(pair);
            }
        }
    }
    for s in 0..graph.nodes {
        if has_good[s] && !has_dead[s] {
            fair_state[s] = true;
        }
    }
}

fn oracle_shortest_violation(
    graph: &OracleGraph,
    solutions: &[OrderOfSolution],
) -> Option<(usize, usize, usize)> {
    if graph.inits.is_empty() {
        return None;
    }
    let mut dist = vec![usize::MAX; graph.nodes];
    let mut queue = VecDeque::new();
    for &init in &graph.inits {
        if dist[init] == usize::MAX {
            dist[init] = 0;
            queue.push_back(init);
        }
    }
    while let Some(s) = queue.pop_front() {
        for edge in &graph.edges {
            if edge.from == s && dist[edge.to] == usize::MAX {
                dist[edge.to] = dist[s] + 1;
                queue.push_back(edge.to);
            }
        }
    }
    let reachable = dist.iter().filter(|&&d| d != usize::MAX).count();
    if solutions.is_empty() {
        return Some((0, reachable, 0));
    }
    let good = oracle_good_states(graph, solutions);
    let fair = (0..graph.nodes)
        .filter(|&s| dist[s] != usize::MAX && good[s])
        .count();
    let best = (0..graph.nodes)
        .filter(|&s| dist[s] != usize::MAX && !good[s])
        .min_by_key(|&s| dist[s])?;
    Some((dist[best], reachable, fair))
}

fn assert_witness_valid(
    graph: &OracleGraph,
    compact: &CompactBehaviorGraph,
    v: &MachineClosureViolation,
) -> usize {
    assert!(!v.witness_path.is_empty());
    let init_fps: Vec<u64> = graph.inits.iter().map(|&s| graph.fps[s]).collect();
    assert!(init_fps.contains(&v.witness_path[0]));
    assert_eq!(v.witness_path.last(), Some(&v.dead_fp));
    assert_eq!(compact.node_fp(v.dead_state), v.dead_fp);
    for pair in v.witness_path.windows(2) {
        let has_edge = graph
            .edges
            .iter()
            .any(|e| graph.fps[e.from] == pair[0] && graph.fps[e.to] == pair[1]);
        assert!(has_edge, "witness step {:?} is not a real edge", pair);
    }
    graph
        .fps
        .iter()
        .position(|&fp| fp == v.dead_fp)
        .expect("dead_fp exists in oracle graph")
}

pub fn assert_matches_oracle(graph: &OracleGraph, solutions: &[OrderOfSolution], name: &str) {
    let compact = graph.to_compact(solutions);
    let got = check_machine_closure(solutions, &compact);
    let expected = oracle_shortest_violation(graph, solutions);
    match (got, expected) {
        (None, None) => {}
        (Some(v), Some((exp_dist, exp_reach, exp_fair))) => {
            let dead_node = assert_witness_valid(graph, &compact, &v);
            assert_eq!(v.reachable_count, exp_reach, "{name}: reachable_count");
            assert_eq!(v.fair_reachable_count, exp_fair, "{name}: fair_count");
            assert_eq!(v.witness_path.len() - 1, exp_dist, "{name}: witness dist");
            let good = oracle_good_states(graph, solutions);
            assert!(
                solutions.is_empty() || !good[dead_node],
                "{name}: oracle node {dead_node} (fp {}) must be dead",
                v.dead_fp
            );
        }
        (g, e) => panic!("{name}: verdict mismatch: got={g:?} expected={e:?}"),
    }
}
