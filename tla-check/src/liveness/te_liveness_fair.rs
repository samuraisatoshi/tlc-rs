use std::collections::HashSet;

use super::scc::{bfs_path, is_nontrivial_scc, tarjan_sccs};
use super::{TeLiveKind, TeLiveTable};

pub(super) fn filter_fair_sccs(
    n: usize,
    comp: Vec<usize>,
    edges: &[Vec<usize>],
    edge_filter: &dyn Fn(usize, usize, usize) -> bool,
    spec_fair: &[TeLiveTable],
    d: usize,
    mapping: &[usize],
) -> Vec<Vec<usize>> {
    if spec_fair.is_empty() {
        return vec![comp];
    }
    let mut alive = vec![false; n];
    for &u in &comp {
        alive[u] = true;
    }
    let mut out = Vec::new();
    let mut stack = vec![comp];
    while let Some(region) = stack.pop() {
        if region.is_empty() {
            continue;
        }
        let in_reg: HashSet<usize> = region.iter().copied().collect();
        let mut sub_adj = vec![Vec::new(); n];
        for &u in &region {
            for (ei, &w) in edges[u].iter().enumerate() {
                if alive[w] && in_reg.contains(&w) && edge_filter(u, ei, w) {
                    sub_adj[u].push(w);
                }
            }
        }
        for scc in tarjan_sccs(n, &sub_adj) {
            if !in_reg.contains(&scc[0]) || !is_nontrivial_scc(&scc, &sub_adj) {
                continue;
            }
            let scc_set: HashSet<usize> = scc.iter().copied().collect();
            let mut pruned = false;
            for f in spec_fair {
                let any_taken = scc.iter().any(|&u| {
                    edges[u].iter().enumerate().any(|(ei, &w)| {
                        scc_set.contains(&w)
                            && edge_filter(u, ei, w)
                            && f.edge_p[u][ei][mapping[u] * d + mapping[w]]
                    })
                });
                if any_taken {
                    continue;
                }
                match f.kind {
                    TeLiveKind::WeakFair => {
                        let all_en = scc.iter().all(|&u| f.state_p[u][mapping[u]]);
                        if all_en {
                            for &u in &scc {
                                alive[u] = false;
                            }
                            pruned = true;
                            break;
                        }
                    }
                    TeLiveKind::StrongFair => {
                        let bad: Vec<usize> = scc
                            .iter()
                            .copied()
                            .filter(|&u| f.state_p[u][mapping[u]])
                            .collect();
                        if !bad.is_empty() {
                            for u in bad {
                                alive[u] = false;
                            }
                            pruned = true;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if !pruned {
                out.push(scc);
            } else {
                let rem: Vec<usize> = scc.into_iter().filter(|&u| alive[u]).collect();
                if !rem.is_empty() {
                    stack.push(rem);
                }
            }
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_fair_cycle(
    n: usize,
    edges: &[Vec<usize>],
    comp_set: &HashSet<usize>,
    start: usize,
    first_edge_req: Option<(usize, usize)>,
    edge_filter: &dyn Fn(usize, usize, usize) -> bool,
    spec_fair: &[TeLiveTable],
    d: usize,
    mapping: &[usize],
) -> Option<(Vec<usize>, Vec<usize>)> {
    let mut allowed = vec![false; n];
    for &v in comp_set {
        allowed[v] = true;
    }
    let mut required_edges: Vec<(usize, usize)> = Vec::new();
    if let Some(req) = first_edge_req {
        required_edges.push(req);
    }
    for f in spec_fair {
        let need_taken = match f.kind {
            TeLiveKind::WeakFair => comp_set.iter().all(|&u| f.state_p[u][mapping[u]]),
            TeLiveKind::StrongFair => comp_set.iter().any(|&u| f.state_p[u][mapping[u]]),
            _ => false,
        };
        if !need_taken {
            continue;
        }
        let found = comp_set.iter().find_map(|&u| {
            edges[u].iter().enumerate().find_map(|(ei, &w)| {
                if comp_set.contains(&w)
                    && edge_filter(u, ei, w)
                    && f.edge_p[u][ei][mapping[u] * d + mapping[w]]
                {
                    Some((u, ei))
                } else {
                    None
                }
            })
        });
        if let Some(e) = found {
            if !required_edges.contains(&e) {
                required_edges.push(e);
            }
        }
    }
    if required_edges.is_empty() {
        let (ei, w) = edges[start]
            .iter()
            .enumerate()
            .find(|&(ei, &w)| comp_set.contains(&w) && edge_filter(start, ei, w))?;
        if *w == start {
            return Some((vec![start], vec![ei]));
        }
        let (tail_nodes, mut tail_edges) = bfs_path(n, edges, &[*w], start, &allowed, edge_filter)?;
        let mut cycle = vec![start];
        cycle.extend_from_slice(&tail_nodes[..tail_nodes.len().saturating_sub(1)]);
        let mut cedges = vec![ei];
        cedges.append(&mut tail_edges);
        return Some((cycle, cedges));
    }
    let mut cycle: Vec<usize> = Vec::new();
    let mut cedges: Vec<usize> = Vec::new();
    let mut cur = start;
    for &(u, ei) in &required_edges {
        if cur != u {
            let (p, mut pe) = bfs_path(n, edges, &[cur], u, &allowed, edge_filter)?;
            cycle.extend_from_slice(&p[..p.len().saturating_sub(1)]);
            cedges.append(&mut pe);
        }
        cycle.push(u);
        cedges.push(ei);
        cur = edges[u][ei];
    }
    if cur != cycle[0] {
        let (p, mut pe) = bfs_path(n, edges, &[cur], cycle[0], &allowed, edge_filter)?;
        cycle.extend_from_slice(&p[..p.len().saturating_sub(1)]);
        cedges.append(&mut pe);
    }
    Some((cycle, cedges))
}
