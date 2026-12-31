use std::collections::{HashSet, VecDeque};

use super::super::temporal_exists::{WitnessGraph, WitnessTables};
use super::scc::{is_nontrivial_scc, tarjan_sccs};
use super::{TeLiveKind, TeLivenessTables, ViolatingLasso};

const MAX_TRACK_BITS: usize = 6;

pub fn lasso_has_liveness_witness(
    lasso: &ViolatingLasso,
    graph: &WitnessGraph,
    tables: &WitnessTables,
    live: &TeLivenessTables,
) -> Result<bool, String> {
    let d = tables.domain_len;
    if d == 0 || lasso.stem.is_empty() || lasso.cycle.is_empty() {
        return Ok(false);
    }
    let _ = graph;
    let mut track_map = Vec::new();
    for (idx, ob) in live.obligations.iter().enumerate() {
        if matches!(ob.kind, TeLiveKind::Eventually | TeLiveKind::LeadsTo) {
            track_map.push(idx);
        }
    }
    if track_map.len() > MAX_TRACK_BITS {
        return Err("liveness lasso tracking obligation count exceeds limit".to_string());
    }
    let mask_count = 1usize << track_map.len();
    let update_mask = |mut mask: usize, u: usize, val: usize| -> usize {
        for (bit, &ob_idx) in track_map.iter().enumerate() {
            let ob = &live.obligations[ob_idx];
            match ob.kind {
                TeLiveKind::Eventually if !ob.is_action => {
                    if ob.state_p[u][val] {
                        mask |= 1 << bit;
                    }
                }
                TeLiveKind::LeadsTo => {
                    if ob.state_q[u][val] {
                        mask &= !(1 << bit);
                    } else if ob.state_p[u][val] {
                        mask |= 1 << bit;
                    }
                }
                _ => {}
            }
        }
        mask
    };
    let update_mask_edge = |mut mask: usize, u: usize, ei: usize, d1: usize, d2: usize| -> usize {
        for (bit, &ob_idx) in track_map.iter().enumerate() {
            let ob = &live.obligations[ob_idx];
            if ob.kind == TeLiveKind::Eventually && ob.is_action && ob.edge_p[u][ei][d1 * d + d2] {
                mask |= 1 << bit;
            }
        }
        mask
    };

    let s0 = lasso.stem[0];
    let mut cur: HashSet<(usize, usize)> = HashSet::new();
    for val in 0..d {
        if tables.init_ok[s0][val] && tables.state_ok[s0][val] {
            cur.insert((val, update_mask(0, s0, val)));
        }
    }
    for step in 0..lasso.stem_edges.len() {
        let u = lasso.stem[step];
        let ei = lasso.stem_edges[step];
        let w = lasso.stem[step + 1];
        let mut next = HashSet::new();
        for &(d1, m1) in &cur {
            for d2 in 0..d {
                if tables.state_ok[w][d2] && tables.edge_ok[u][ei][d1 * d + d2] {
                    let m2 = update_mask(update_mask_edge(m1, u, ei, d1, d2), w, d2);
                    next.insert((d2, m2));
                }
            }
        }
        cur = next;
        if cur.is_empty() {
            return Ok(false);
        }
    }

    let m = lasso.cycle.len();
    let total = m * d * mask_count;
    let node_id = |pos: usize, val: usize, mask: usize| (pos * d + val) * mask_count + mask;
    let decode = |id: usize| -> (usize, usize, usize) {
        let mask = id % mask_count;
        let rest = id / mask_count;
        (rest / d, rest % d, mask)
    };
    let mut adj: Vec<Vec<(usize, usize, usize, usize)>> = vec![Vec::new(); total];
    let mut alive = vec![false; total];
    let mut q = VecDeque::new();
    for &(val, mask) in &cur {
        let id = node_id(0, val, mask);
        if !alive[id] {
            alive[id] = true;
            q.push_back(id);
        }
    }
    while let Some(id) = q.pop_front() {
        let (pos, d1, m1) = decode(id);
        let u = lasso.cycle[pos];
        let ei = lasso.cycle_edges[pos];
        let next_pos = (pos + 1) % m;
        let w = lasso.cycle[next_pos];
        for d2 in 0..d {
            if !tables.state_ok[w][d2] || !tables.edge_ok[u][ei][d1 * d + d2] {
                continue;
            }
            let m2 = update_mask(update_mask_edge(m1, u, ei, d1, d2), w, d2);
            let nid = node_id(next_pos, d2, m2);
            adj[id].push((nid, ei, d1, d2));
            if !alive[nid] {
                alive[nid] = true;
                q.push_back(nid);
            }
        }
    }

    let mut edge_alive: Vec<Vec<bool>> = adj.iter().map(|v| vec![true; v.len()]).collect();
    let mut stack_sccs: Vec<Vec<usize>> = vec![(0..total).filter(|&i| alive[i]).collect()];
    while let Some(region) = stack_sccs.pop() {
        if region.is_empty() {
            continue;
        }
        let in_region: HashSet<usize> = region.iter().copied().collect();
        let mut sub_adj = vec![Vec::new(); total];
        for &id in &region {
            for (k, &(nid, _, _, _)) in adj[id].iter().enumerate() {
                if alive[nid] && edge_alive[id][k] && in_region.contains(&nid) {
                    sub_adj[id].push(nid);
                }
            }
        }
        for comp in tarjan_sccs(total, &sub_adj) {
            if !in_region.contains(&comp[0]) || !is_nontrivial_scc(&comp, &sub_adj) {
                continue;
            }
            let comp_set: HashSet<usize> = comp.iter().copied().collect();
            let pruned = prune_comp(
                &comp,
                &comp_set,
                lasso,
                d,
                live,
                &track_map,
                &adj,
                &mut alive,
                &mut edge_alive,
                &decode,
            );
            if !pruned {
                return Ok(true);
            }
            let remaining: Vec<usize> = comp.into_iter().filter(|&id| alive[id]).collect();
            if !remaining.is_empty() {
                stack_sccs.push(remaining);
            }
        }
    }
    Ok(false)
}

#[allow(clippy::too_many_arguments)]
fn prune_comp(
    comp: &[usize],
    comp_set: &HashSet<usize>,
    lasso: &ViolatingLasso,
    d: usize,
    live: &TeLivenessTables,
    track_map: &[usize],
    adj: &[Vec<(usize, usize, usize, usize)>],
    alive: &mut [bool],
    edge_alive: &mut [Vec<bool>],
    decode: &dyn Fn(usize) -> (usize, usize, usize),
) -> bool {
    for (ob_idx, ob) in live.obligations.iter().enumerate() {
        let has_taken = || {
            comp.iter().any(|&id| {
                let u = lasso.cycle[decode(id).0];
                adj[id].iter().enumerate().any(|(k, &(nid, ei, d1, d2))| {
                    alive[nid]
                        && edge_alive[id][k]
                        && comp_set.contains(&nid)
                        && ob.edge_p[u][ei][d1 * d + d2]
                })
            })
        };
        match ob.kind {
            TeLiveKind::Eventually => {
                let bit = track_map.iter().position(|&x| x == ob_idx).expect("bit");
                let bad: Vec<usize> = comp
                    .iter()
                    .copied()
                    .filter(|&id| (decode(id).2 & (1 << bit)) == 0)
                    .collect();
                if !bad.is_empty() {
                    for id in bad {
                        alive[id] = false;
                    }
                    return true;
                }
            }
            TeLiveKind::LeadsTo => {
                let bit = track_map.iter().position(|&x| x == ob_idx).expect("bit");
                if !comp.iter().any(|&id| (decode(id).2 & (1 << bit)) == 0) {
                    for &id in comp {
                        alive[id] = false;
                    }
                    return true;
                }
            }
            TeLiveKind::AlwaysEventually => {
                let sat = if !ob.is_action {
                    comp.iter().any(|&id| {
                        let (p, v, _) = decode(id);
                        ob.state_p[lasso.cycle[p]][v]
                    })
                } else {
                    has_taken()
                };
                if !sat {
                    for &id in comp {
                        alive[id] = false;
                    }
                    return true;
                }
            }
            TeLiveKind::EventuallyAlways => {
                if !ob.is_action {
                    let bad: Vec<usize> = comp
                        .iter()
                        .copied()
                        .filter(|&id| {
                            let (p, v, _) = decode(id);
                            !ob.state_p[lasso.cycle[p]][v]
                        })
                        .collect();
                    if !bad.is_empty() {
                        for id in bad {
                            alive[id] = false;
                        }
                        return true;
                    }
                } else {
                    let mut any_bad = false;
                    for &id in comp {
                        let u = lasso.cycle[decode(id).0];
                        for (k, &(nid, ei, d1, d2)) in adj[id].iter().enumerate() {
                            if alive[nid]
                                && edge_alive[id][k]
                                && comp_set.contains(&nid)
                                && !ob.edge_p[u][ei][d1 * d + d2]
                            {
                                edge_alive[id][k] = false;
                                any_bad = true;
                            }
                        }
                    }
                    if any_bad {
                        return true;
                    }
                }
            }
            TeLiveKind::WeakFair => {
                let any_dis = comp.iter().any(|&id| {
                    let (p, v, _) = decode(id);
                    !ob.state_p[lasso.cycle[p]][v]
                });
                if !any_dis && !has_taken() {
                    for &id in comp {
                        alive[id] = false;
                    }
                    return true;
                }
            }
            TeLiveKind::StrongFair => {
                if !has_taken() {
                    let bad: Vec<usize> = comp
                        .iter()
                        .copied()
                        .filter(|&id| {
                            let (p, v, _) = decode(id);
                            ob.state_p[lasso.cycle[p]][v]
                        })
                        .collect();
                    if !bad.is_empty() {
                        for id in bad {
                            alive[id] = false;
                        }
                        return true;
                    }
                }
            }
        }
    }
    false
}
