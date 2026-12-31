use std::collections::{HashSet, VecDeque};

use super::super::temporal_exists::{reachable_states, WitnessGraph, WitnessTables};
use super::fair::{build_fair_cycle, filter_fair_sccs};
use super::{TeLiveKind, TeLiveTable, TeLivenessTables, ViolatingLasso};

pub(super) fn tarjan_sccs(n: usize, adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    struct Tarjan<'a> {
        adj: &'a [Vec<usize>],
        index: usize,
        indices: Vec<usize>,
        lowlink: Vec<usize>,
        on_stack: Vec<bool>,
        stack: Vec<usize>,
        sccs: Vec<Vec<usize>>,
    }
    impl<'a> Tarjan<'a> {
        fn strongconnect(&mut self, v: usize) {
            let mut frames: Vec<(usize, usize)> = vec![(v, 0)];
            self.indices[v] = self.index;
            self.lowlink[v] = self.index;
            self.index += 1;
            self.stack.push(v);
            self.on_stack[v] = true;
            while let Some((u, next_i)) = frames.pop() {
                if next_i < self.adj[u].len() {
                    let w = self.adj[u][next_i];
                    frames.push((u, next_i + 1));
                    if self.indices[w] == usize::MAX {
                        self.indices[w] = self.index;
                        self.lowlink[w] = self.index;
                        self.index += 1;
                        self.stack.push(w);
                        self.on_stack[w] = true;
                        frames.push((w, 0));
                    } else if self.on_stack[w] && self.indices[w] < self.lowlink[u] {
                        self.lowlink[u] = self.indices[w];
                    }
                } else {
                    if let Some(&(parent, _)) = frames.last() {
                        if self.lowlink[u] < self.lowlink[parent] {
                            self.lowlink[parent] = self.lowlink[u];
                        }
                    }
                    if self.lowlink[u] == self.indices[u] {
                        let mut comp = Vec::new();
                        while let Some(w) = self.stack.pop() {
                            self.on_stack[w] = false;
                            comp.push(w);
                            if w == u {
                                break;
                            }
                        }
                        self.sccs.push(comp);
                    }
                }
            }
        }
    }
    let mut t = Tarjan {
        adj,
        index: 1,
        indices: vec![usize::MAX; n],
        lowlink: vec![0; n],
        on_stack: vec![false; n],
        stack: Vec::new(),
        sccs: Vec::new(),
    };
    for v in 0..n {
        if t.indices[v] == usize::MAX {
            t.strongconnect(v);
        }
    }
    t.sccs
}

pub(super) fn is_nontrivial_scc(comp: &[usize], adj: &[Vec<usize>]) -> bool {
    if comp.len() > 1 {
        return true;
    }
    let u = comp[0];
    adj[u].contains(&u)
}

pub(super) fn bfs_path(
    n: usize,
    edges: &[Vec<usize>],
    sources: &[usize],
    target: usize,
    allowed_node: &[bool],
    edge_filter: &dyn Fn(usize, usize, usize) -> bool,
) -> Option<(Vec<usize>, Vec<usize>)> {
    let mut prev: Vec<Option<(usize, usize)>> = vec![None; n];
    let mut seen = vec![false; n];
    let mut q = VecDeque::new();
    for &s in sources {
        if s < n && allowed_node[s] && !seen[s] {
            seen[s] = true;
            q.push_back(s);
            if s == target {
                return Some((vec![s], Vec::new()));
            }
        }
    }
    while let Some(u) = q.pop_front() {
        for (ei, &w) in edges[u].iter().enumerate() {
            if !allowed_node[w] || !edge_filter(u, ei, w) || seen[w] {
                continue;
            }
            seen[w] = true;
            prev[w] = Some((u, ei));
            if w == target {
                let mut nodes = vec![target];
                let mut eidxs = Vec::new();
                let mut cur = target;
                while let Some((p, pe)) = prev[cur] {
                    nodes.push(p);
                    eidxs.push(pe);
                    cur = p;
                }
                nodes.reverse();
                eidxs.reverse();
                return Some((nodes, eidxs));
            }
            q.push_back(w);
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn check_single_obligation_on_mapping(
    graph: &WitnessGraph,
    ob: &TeLiveTable,
    spec_fair: &[TeLiveTable],
    d: usize,
    mapping: &[usize],
    reach: &[bool],
) -> Option<ViolatingLasso> {
    let n = graph.node_fps.len();
    let all_true = vec![true; n];
    let edge_true = |_: usize, _: usize, _: usize| true;

    type BadSubgraph<'a> = (
        Vec<usize>,
        Vec<bool>,
        Box<dyn Fn(usize, usize, usize) -> bool + 'a>,
    );
    let (stem_sources, sub_nodes, sub_edge_pred): BadSubgraph<'_> = match ob.kind {
        TeLiveKind::Eventually => {
            let mut ok_nodes = reach.to_vec();
            if !ob.is_action {
                for u in 0..n {
                    if ok_nodes[u] && ob.state_p[u][mapping[u]] {
                        ok_nodes[u] = false;
                    }
                }
            }
            let e_ok = move |u: usize, ei: usize, w: usize| {
                !ob.is_action || !ob.edge_p[u][ei][mapping[u] * d + mapping[w]]
            };
            let inits = graph
                .inits
                .iter()
                .copied()
                .filter(|&u| ok_nodes[u])
                .collect();
            (inits, ok_nodes, Box::new(e_ok))
        }
        TeLiveKind::LeadsTo => {
            let mut ok_nodes = reach.to_vec();
            for u in 0..n {
                if ok_nodes[u] && ob.state_q[u][mapping[u]] {
                    ok_nodes[u] = false;
                }
            }
            let starts = (0..n)
                .filter(|&u| ok_nodes[u] && ob.state_p[u][mapping[u]])
                .collect();
            (starts, ok_nodes, Box::new(edge_true))
        }
        TeLiveKind::AlwaysEventually => {
            let mut ok_nodes = reach.to_vec();
            if !ob.is_action {
                for u in 0..n {
                    if ok_nodes[u] && ob.state_p[u][mapping[u]] {
                        ok_nodes[u] = false;
                    }
                }
            }
            let e_ok = move |u: usize, ei: usize, w: usize| {
                !ob.is_action || !ob.edge_p[u][ei][mapping[u] * d + mapping[w]]
            };
            return find_bad_scc_lasso(graph, reach, &ok_nodes, &e_ok, None, spec_fair, d, mapping);
        }
        TeLiveKind::WeakFair => {
            let mut ok_nodes = reach.to_vec();
            for u in 0..n {
                if ok_nodes[u] && !ob.state_p[u][mapping[u]] {
                    ok_nodes[u] = false;
                }
            }
            let e_ok =
                move |u: usize, ei: usize, w: usize| !ob.edge_p[u][ei][mapping[u] * d + mapping[w]];
            return find_bad_scc_lasso(graph, reach, &ok_nodes, &e_ok, None, spec_fair, d, mapping);
        }
        TeLiveKind::StrongFair => {
            let e_ok =
                move |u: usize, ei: usize, w: usize| !ob.edge_p[u][ei][mapping[u] * d + mapping[w]];
            let need_node = |u: usize| ob.state_p[u][mapping[u]];
            return find_bad_scc_lasso(
                graph,
                reach,
                reach,
                &e_ok,
                Some(&need_node),
                spec_fair,
                d,
                mapping,
            );
        }
        TeLiveKind::EventuallyAlways => {
            for raw_comp in tarjan_sccs(n, &graph.edges) {
                if !reach[raw_comp[0]] || !is_nontrivial_scc(&raw_comp, &graph.edges) {
                    continue;
                }
                for comp in
                    filter_fair_sccs(n, raw_comp, &graph.edges, &edge_true, spec_fair, d, mapping)
                {
                    let comp_set: HashSet<usize> = comp.iter().copied().collect();
                    if !ob.is_action {
                        if let Some(&bad_u) = comp.iter().find(|&&u| !ob.state_p[u][mapping[u]]) {
                            let (stem, stem_edges) = bfs_path(
                                n,
                                &graph.edges,
                                &graph.inits,
                                bad_u,
                                &all_true,
                                &edge_true,
                            )?;
                            let (cycle, cycle_edges) = build_fair_cycle(
                                n,
                                &graph.edges,
                                &comp_set,
                                bad_u,
                                None,
                                &edge_true,
                                spec_fair,
                                d,
                                mapping,
                            )?;
                            return Some(ViolatingLasso {
                                stem,
                                stem_edges,
                                cycle,
                                cycle_edges,
                            });
                        }
                    } else {
                        for &u in &comp {
                            for (ei, &w) in graph.edges[u].iter().enumerate() {
                                if comp_set.contains(&w)
                                    && !ob.edge_p[u][ei][mapping[u] * d + mapping[w]]
                                {
                                    let (stem, stem_edges) = bfs_path(
                                        n,
                                        &graph.edges,
                                        &graph.inits,
                                        u,
                                        &all_true,
                                        &edge_true,
                                    )?;
                                    let (cycle, cycle_edges) = build_fair_cycle(
                                        n,
                                        &graph.edges,
                                        &comp_set,
                                        u,
                                        Some((u, ei)),
                                        &edge_true,
                                        spec_fair,
                                        d,
                                        mapping,
                                    )?;
                                    return Some(ViolatingLasso {
                                        stem,
                                        stem_edges,
                                        cycle,
                                        cycle_edges,
                                    });
                                }
                            }
                        }
                    }
                }
            }
            return None;
        }
    };

    if stem_sources.is_empty() {
        return None;
    }
    let mut sub_adj = vec![Vec::new(); n];
    for u in 0..n {
        if !sub_nodes[u] {
            continue;
        }
        for (ei, &w) in graph.edges[u].iter().enumerate() {
            if sub_nodes[w] && sub_edge_pred(u, ei, w) {
                sub_adj[u].push(w);
            }
        }
    }
    let mut reach_from_src = vec![false; n];
    let mut q = VecDeque::new();
    for &s in &stem_sources {
        if !reach_from_src[s] {
            reach_from_src[s] = true;
            q.push_back(s);
        }
    }
    while let Some(u) = q.pop_front() {
        for &w in &sub_adj[u] {
            if !reach_from_src[w] {
                reach_from_src[w] = true;
                q.push_back(w);
            }
        }
    }
    for raw_comp in tarjan_sccs(n, &sub_adj) {
        if !reach_from_src[raw_comp[0]] || !is_nontrivial_scc(&raw_comp, &sub_adj) {
            continue;
        }
        if let Some(comp) = filter_fair_sccs(
            n,
            raw_comp,
            &graph.edges,
            &*sub_edge_pred,
            spec_fair,
            d,
            mapping,
        )
        .into_iter()
        .next()
        {
            let target = comp[0];
            let comp_set: HashSet<usize> = comp.iter().copied().collect();
            let (stem, stem_edges) = match ob.kind {
                TeLiveKind::Eventually => bfs_path(
                    n,
                    &graph.edges,
                    &graph.inits,
                    target,
                    &sub_nodes,
                    &*sub_edge_pred,
                )?,
                TeLiveKind::LeadsTo => {
                    let mid = stem_sources.iter().copied().find(|&s| {
                        bfs_path(n, &graph.edges, &[s], target, &sub_nodes, &edge_true).is_some()
                    })?;
                    let (mut p1, mut e1) =
                        bfs_path(n, &graph.edges, &graph.inits, mid, &all_true, &edge_true)?;
                    let (p2, mut e2) =
                        bfs_path(n, &graph.edges, &[mid], target, &sub_nodes, &edge_true)?;
                    p1.extend_from_slice(&p2[1..]);
                    e1.append(&mut e2);
                    (p1, e1)
                }
                _ => unreachable!(),
            };
            let (cycle, cycle_edges) = build_fair_cycle(
                n,
                &graph.edges,
                &comp_set,
                target,
                None,
                &*sub_edge_pred,
                spec_fair,
                d,
                mapping,
            )?;
            return Some(ViolatingLasso {
                stem,
                stem_edges,
                cycle,
                cycle_edges,
            });
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn find_bad_scc_lasso(
    graph: &WitnessGraph,
    reach: &[bool],
    sub_nodes: &[bool],
    edge_filter: &dyn Fn(usize, usize, usize) -> bool,
    need_node: Option<&dyn Fn(usize) -> bool>,
    spec_fair: &[TeLiveTable],
    d: usize,
    mapping: &[usize],
) -> Option<ViolatingLasso> {
    let n = graph.node_fps.len();
    let all_true = vec![true; n];
    let edge_true = |_: usize, _: usize, _: usize| true;
    let mut sub_adj = vec![Vec::new(); n];
    for u in 0..n {
        if !sub_nodes[u] {
            continue;
        }
        for (ei, &w) in graph.edges[u].iter().enumerate() {
            if sub_nodes[w] && edge_filter(u, ei, w) {
                sub_adj[u].push(w);
            }
        }
    }
    for raw_comp in tarjan_sccs(n, &sub_adj) {
        if !reach[raw_comp[0]] || !sub_nodes[raw_comp[0]] || !is_nontrivial_scc(&raw_comp, &sub_adj)
        {
            continue;
        }
        for comp in filter_fair_sccs(
            n,
            raw_comp,
            &graph.edges,
            edge_filter,
            spec_fair,
            d,
            mapping,
        ) {
            let target = match need_node {
                Some(pred) => match comp.iter().copied().find(|&u| pred(u)) {
                    Some(u) => u,
                    None => continue,
                },
                None => comp[0],
            };
            let comp_set: HashSet<usize> = comp.iter().copied().collect();
            let (stem, stem_edges) =
                bfs_path(n, &graph.edges, &graph.inits, target, &all_true, &edge_true)?;
            let (cycle, cycle_edges) = build_fair_cycle(
                n,
                &graph.edges,
                &comp_set,
                target,
                None,
                edge_filter,
                spec_fair,
                d,
                mapping,
            )?;
            return Some(ViolatingLasso {
                stem,
                stem_edges,
                cycle,
                cycle_edges,
            });
        }
    }
    None
}

pub fn check_mapping_liveness(
    graph: &WitnessGraph,
    tables: &WitnessTables,
    live: &TeLivenessTables,
    mapping: &[usize],
) -> Option<ViolatingLasso> {
    check_mapping_liveness_with_fair(graph, tables, live, &[], mapping)
}

pub fn check_mapping_liveness_with_fair(
    graph: &WitnessGraph,
    tables: &WitnessTables,
    live: &TeLivenessTables,
    spec_fair: &[TeLiveTable],
    mapping: &[usize],
) -> Option<ViolatingLasso> {
    let reach = reachable_states(graph);
    let d = tables.domain_len;
    for ob in &live.obligations {
        if let Some(lasso) =
            check_single_obligation_on_mapping(graph, ob, spec_fair, d, mapping, &reach)
        {
            return Some(lasso);
        }
    }
    None
}
