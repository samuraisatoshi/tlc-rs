use std::collections::{HashMap, HashSet};

use crate::witness_port::{CertifiedSatVerdict, Clause, Literal, WitnessOraclePort};

use super::super::temporal_exists::{reachable_states, WitnessGraph, WitnessTables};
use super::{
    check_mapping_liveness_with_fair, lasso_has_liveness_witness, LivenessWitnessOutcome,
    TeLiveTable, TeLivenessTables, ViolatingLasso,
};

const MAX_TRANSDUCER_VARS: usize = 500_000;

pub(super) fn solve_transducer_cegis(
    oracle: &dyn WitnessOraclePort,
    graph: &WitnessGraph,
    tables: &WitnessTables,
    live: &TeLivenessTables,
    spec_fair: &[TeLiveTable],
    max_rounds: usize,
) -> Result<LivenessWitnessOutcome, String> {
    let n = graph.node_fps.len();
    let d = tables.domain_len;
    let reach = reachable_states(graph);

    let mut next_var = 1usize;
    let mut active_var: HashMap<(usize, usize), u32> = HashMap::new();
    for (u, &is_reach) in reach.iter().enumerate().take(n) {
        if !is_reach {
            continue;
        }
        for (val, &ok) in tables.state_ok[u].iter().enumerate().take(d) {
            if ok {
                if next_var > MAX_TRANSDUCER_VARS {
                    return Err("liveness transducer variable budget exceeded".to_string());
                }
                active_var.insert((u, val), next_var as u32);
                next_var += 1;
            }
        }
    }

    let mut trans_var: HashMap<(usize, usize, usize, usize), u32> = HashMap::new();
    let mut trans_base: HashMap<(usize, usize, usize), (usize, Vec<usize>)> = HashMap::new();
    for (u, &is_reach) in reach.iter().enumerate().take(n) {
        if !is_reach {
            continue;
        }
        for (ei, &w) in graph.edges[u].iter().enumerate() {
            if !reach[w] {
                continue;
            }
            for d1 in 0..d {
                if !active_var.contains_key(&(u, d1)) {
                    continue;
                }
                let allowed_d2: Vec<usize> = (0..d)
                    .filter(|&d2| {
                        active_var.contains_key(&(w, d2)) && tables.edge_ok[u][ei][d1 * d + d2]
                    })
                    .collect();
                let base = next_var;
                next_var = next_var
                    .checked_add(allowed_d2.len())
                    .ok_or_else(|| "liveness transducer variable overflow".to_string())?;
                if next_var > MAX_TRANSDUCER_VARS {
                    return Err("liveness transducer variable budget exceeded".to_string());
                }
                for (offset, &d2) in allowed_d2.iter().enumerate() {
                    trans_var.insert((u, ei, d1, d2), (base + offset) as u32);
                }
                trans_base.insert((u, ei, d1), (base, allowed_d2));
            }
        }
    }

    let mut clauses = Vec::new();
    for &u0 in &graph.inits {
        let mut init_lits = Vec::new();
        for (val, &ok) in tables.init_ok[u0].iter().enumerate().take(d) {
            if ok {
                if let Some(&v) = active_var.get(&(u0, val)) {
                    init_lits.push(Literal::pos(v));
                }
            }
        }
        if init_lits.is_empty() {
            return Ok(LivenessWitnessOutcome::Refuted {
                lasso: ViolatingLasso {
                    stem: vec![u0],
                    stem_edges: Vec::new(),
                    cycle: vec![u0],
                    cycle_edges: vec![0],
                },
            });
        }
        clauses.push(Clause(init_lits));
    }

    for (u, &is_reach) in reach.iter().enumerate().take(n) {
        if !is_reach {
            continue;
        }
        for (ei, &w) in graph.edges[u].iter().enumerate() {
            if !reach[w] {
                continue;
            }
            for d1 in 0..d {
                let Some(&act_u) = active_var.get(&(u, d1)) else {
                    continue;
                };
                let (base, allowed_d2) = trans_base
                    .get(&(u, ei, d1))
                    .expect("trans_base present for active source");
                if allowed_d2.is_empty() {
                    clauses.push(Clause(vec![Literal::neg(act_u)]));
                    continue;
                }
                let mut alo = Vec::with_capacity(allowed_d2.len() + 1);
                alo.push(Literal::neg(act_u));
                for (offset, &d2) in allowed_d2.iter().enumerate() {
                    let tv = (*base + offset) as u32;
                    alo.push(Literal::pos(tv));
                    if let Some(&act_w) = active_var.get(&(w, d2)) {
                        clauses.push(Clause(vec![Literal::neg(tv), Literal::pos(act_w)]));
                    }
                }
                clauses.push(Clause(alo));
                if allowed_d2.len() > 1 {
                    for i in 0..allowed_d2.len() {
                        for j in (i + 1)..allowed_d2.len() {
                            clauses.push(Clause(vec![
                                Literal::neg((*base + i) as u32),
                                Literal::neg((*base + j) as u32),
                            ]));
                        }
                    }
                }
            }
        }
    }

    for round in 0..max_rounds {
        match oracle.solve_certified(&clauses) {
            CertifiedSatVerdict::Sat(model) => {
                let mut val_of: HashMap<u32, bool> = HashMap::with_capacity(model.len());
                for lit in &model {
                    val_of.insert(lit.var, lit.positive);
                }
                let mut prod_idx: HashMap<(usize, usize), usize> = HashMap::new();
                let mut prod_nodes: Vec<(usize, usize)> = Vec::new();
                for (&(u, val), &var) in &active_var {
                    if *val_of.get(&var).unwrap_or(&false) {
                        let idx = prod_nodes.len();
                        prod_idx.insert((u, val), idx);
                        prod_nodes.push((u, val));
                    }
                }
                let pn = prod_nodes.len();
                let mut prod_inits = Vec::new();
                for &u0 in &graph.inits {
                    for (val, &ok) in tables.init_ok[u0].iter().enumerate().take(d) {
                        if ok {
                            if let Some(&pi) = prod_idx.get(&(u0, val)) {
                                prod_inits.push(pi);
                            }
                        }
                    }
                }
                let mut prod_edges = vec![Vec::new(); pn];
                let mut prod_orig_edge: Vec<Vec<(usize, usize, usize, usize)>> =
                    vec![Vec::new(); pn];
                for (pi, &(u, d1)) in prod_nodes.iter().enumerate() {
                    for (ei, &w) in graph.edges[u].iter().enumerate() {
                        let Some((_, allowed_d2)) = trans_base.get(&(u, ei, d1)) else {
                            continue;
                        };
                        for &d2 in allowed_d2 {
                            let tv = trans_var[&(u, ei, d1, d2)];
                            if *val_of.get(&tv).unwrap_or(&false) {
                                if let Some(&qi) = prod_idx.get(&(w, d2)) {
                                    if !prod_edges[pi].contains(&qi) {
                                        prod_edges[pi].push(qi);
                                        prod_orig_edge[pi].push((u, ei, d1, d2));
                                    }
                                }
                            }
                        }
                    }
                }
                let prod_graph = WitnessGraph {
                    node_fps: (0..pn).map(|i| i as u64).collect(),
                    inits: prod_inits,
                    edges: prod_edges,
                };
                let prod_tables =
                    lift_tables_to_product(tables, &prod_nodes, &prod_graph.edges, &prod_orig_edge);
                let prod_live =
                    lift_live_to_product(live, d, &prod_nodes, &prod_graph.edges, &prod_orig_edge);
                let prod_fair = lift_live_to_product(
                    &TeLivenessTables {
                        obligations: spec_fair.to_vec(),
                    },
                    d,
                    &prod_nodes,
                    &prod_graph.edges,
                    &prod_orig_edge,
                );
                let id_map = vec![0usize; pn];
                match check_mapping_liveness_with_fair(
                    &prod_graph,
                    &prod_tables,
                    &prod_live,
                    &prod_fair.obligations,
                    &id_map,
                ) {
                    None => return Ok(LivenessWitnessOutcome::HistoryVerified),
                    Some(prod_lasso) => {
                        let conc_lasso = project_lasso(&prod_lasso, &prod_nodes, &prod_orig_edge);
                        if !lasso_has_liveness_witness(&conc_lasso, graph, tables, live)? {
                            return Ok(LivenessWitnessOutcome::Refuted { lasso: conc_lasso });
                        }
                        let mut seen = HashSet::new();
                        let mut block = Vec::new();
                        for (pos, &pi) in prod_lasso.stem.iter().enumerate() {
                            if let Some(&v) = active_var.get(&prod_nodes[pi]) {
                                if seen.insert(v) {
                                    block.push(Literal::neg(v));
                                }
                            }
                            if let Some(&pei) = prod_lasso.stem_edges.get(pos) {
                                let key = prod_orig_edge[pi][pei];
                                let tv = trans_var[&key];
                                if seen.insert(tv) {
                                    block.push(Literal::neg(tv));
                                }
                            }
                        }
                        for (pos, &pi) in prod_lasso.cycle.iter().enumerate() {
                            let pei = prod_lasso.cycle_edges[pos];
                            let key = prod_orig_edge[pi][pei];
                            let tv = trans_var[&key];
                            if seen.insert(tv) {
                                block.push(Literal::neg(tv));
                            }
                        }
                        if block.is_empty() {
                            return Err("transducer CEGIS blocking clause was empty".to_string());
                        }
                        clauses.push(Clause(block));
                    }
                }
            }
            CertifiedSatVerdict::Unsat(mut cert) => {
                cert.label = format!("3a_liveness_transducer_unsat_round_{round}");
                crate::engine::record_proof_cert(cert);
                return Err("no finite-state liveness witness transducer found".to_string());
            }
            CertifiedSatVerdict::Unknown(msg) => {
                return Err(format!("transducer CEGIS solver inconclusive: {msg}"));
            }
        }
    }
    Err("liveness transducer CEGIS round limit exceeded".to_string())
}

fn lift_tables_to_product(
    tables: &WitnessTables,
    prod_nodes: &[(usize, usize)],
    prod_edges: &[Vec<usize>],
    prod_orig: &[Vec<(usize, usize, usize, usize)>],
) -> WitnessTables {
    let pn = prod_nodes.len();
    let d = tables.domain_len;
    let init_ok = prod_nodes
        .iter()
        .map(|&(u, val)| vec![tables.init_ok[u][val]])
        .collect();
    let state_ok = prod_nodes
        .iter()
        .map(|&(u, val)| vec![tables.state_ok[u][val]])
        .collect();
    let edge_ok = (0..pn)
        .map(|pi| {
            (0..prod_edges[pi].len())
                .map(|pei| {
                    let (u, ei, d1, d2) = prod_orig[pi][pei];
                    vec![tables.edge_ok[u][ei][d1 * d + d2]]
                })
                .collect()
        })
        .collect();
    WitnessTables {
        domain_len: 1,
        init_ok,
        state_ok,
        edge_ok,
    }
}

fn lift_live_to_product(
    live: &TeLivenessTables,
    d: usize,
    prod_nodes: &[(usize, usize)],
    prod_edges: &[Vec<usize>],
    prod_orig: &[Vec<(usize, usize, usize, usize)>],
) -> TeLivenessTables {
    let pn = prod_nodes.len();
    let obligations = live
        .obligations
        .iter()
        .map(|ob| {
            let state_p = if !ob.state_p.is_empty() {
                prod_nodes
                    .iter()
                    .map(|&(u, val)| vec![ob.state_p[u][val]])
                    .collect()
            } else {
                Vec::new()
            };
            let state_q = if !ob.state_q.is_empty() {
                prod_nodes
                    .iter()
                    .map(|&(u, val)| vec![ob.state_q[u][val]])
                    .collect()
            } else {
                Vec::new()
            };
            let edge_p = if !ob.edge_p.is_empty() {
                (0..pn)
                    .map(|pi| {
                        (0..prod_edges[pi].len())
                            .map(|pei| {
                                let (u, ei, d1, d2) = prod_orig[pi][pei];
                                vec![ob.edge_p[u][ei][d1 * d + d2]]
                            })
                            .collect()
                    })
                    .collect()
            } else {
                Vec::new()
            };
            TeLiveTable {
                kind: ob.kind,
                is_action: ob.is_action,
                state_p,
                state_q,
                edge_p,
            }
        })
        .collect();
    TeLivenessTables { obligations }
}

fn project_lasso(
    prod_lasso: &ViolatingLasso,
    prod_nodes: &[(usize, usize)],
    prod_orig: &[Vec<(usize, usize, usize, usize)>],
) -> ViolatingLasso {
    let stem = prod_lasso.stem.iter().map(|&pi| prod_nodes[pi].0).collect();
    let stem_edges = prod_lasso
        .stem_edges
        .iter()
        .enumerate()
        .map(|(i, &pei)| prod_orig[prod_lasso.stem[i]][pei].1)
        .collect();
    let cycle = prod_lasso
        .cycle
        .iter()
        .map(|&pi| prod_nodes[pi].0)
        .collect();
    let cycle_edges = prod_lasso
        .cycle_edges
        .iter()
        .enumerate()
        .map(|(i, &pei)| prod_orig[prod_lasso.cycle[i]][pei].1)
        .collect();
    ViolatingLasso {
        stem,
        stem_edges,
        cycle,
        cycle_edges,
    }
}
