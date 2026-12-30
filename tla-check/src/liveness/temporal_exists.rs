use std::collections::{HashSet, VecDeque};

use crate::witness_port::{CertifiedSatVerdict, SatVerdict, WitnessOraclePort};

#[path = "temporal_exists_cnf.rs"]
mod cnf;

#[cfg(test)]
use cnf::trace_pair_allowed;
pub(crate) use cnf::{decode_assignment, encode_mapping_cnf_inner, validate_shapes};
pub use cnf::{encode_mapping_cnf, encode_trace_cnf, reachable_states};

const MAX_SUBSET_STATES: usize = 200_000;

#[derive(Debug, Clone)]
pub struct WitnessGraph {
    pub node_fps: Vec<u64>,
    pub inits: Vec<usize>,
    pub edges: Vec<Vec<usize>>,
}

#[derive(Debug, Clone)]
pub struct WitnessTables {
    pub domain_len: usize,
    pub init_ok: Vec<Vec<bool>>,
    pub state_ok: Vec<Vec<bool>>,
    pub edge_ok: Vec<Vec<Vec<bool>>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WitnessOutcome {
    MappingVerified(Vec<usize>),
    HistoryVerified,
    Refuted {
        prefix: Vec<usize>,
        failing_step: usize,
    },
}

pub fn verify_mapping(graph: &WitnessGraph, tables: &WitnessTables, mapping: &[usize]) -> bool {
    if validate_shapes(graph, tables).is_err() || mapping.len() != graph.node_fps.len() {
        return false;
    }
    let d = tables.domain_len;
    let reach = cnf::reachable_states(graph);
    for &u in &graph.inits {
        let val = mapping[u];
        if val >= d || !tables.init_ok[u][val] {
            return false;
        }
    }
    for (u, &is_reach) in reach.iter().enumerate() {
        if !is_reach {
            continue;
        }
        let v1 = mapping[u];
        if v1 >= d || !tables.state_ok[u][v1] {
            return false;
        }
        for (edge_idx, &w) in graph.edges[u].iter().enumerate() {
            let v2 = mapping[w];
            if v2 >= d || !tables.edge_ok[u][edge_idx][v1 * d + v2] {
                return false;
            }
        }
    }
    true
}

pub fn verify_trace_witness(
    trace: &[usize],
    graph: &WitnessGraph,
    tables: &WitnessTables,
    seq: &[usize],
) -> bool {
    if validate_shapes(graph, tables).is_err() || trace.len() != seq.len() {
        return false;
    }
    if trace.is_empty() {
        return true;
    }
    if !graph.inits.contains(&trace[0]) {
        return false;
    }
    let d = tables.domain_len;
    for (step, (&u, &val)) in trace.iter().zip(seq.iter()).enumerate() {
        if u >= graph.node_fps.len() || val >= d || !tables.state_ok[u][val] {
            return false;
        }
        if step == 0 && !tables.init_ok[u][val] {
            return false;
        }
        if step + 1 < trace.len() {
            let w = trace[step + 1];
            let next_val = seq[step + 1];
            if !cnf::trace_pair_allowed(tables, graph, u, w, val, next_val) {
                return false;
            }
        }
    }
    true
}

fn confirm_unsat_prefix(
    oracle: &dyn WitnessOraclePort,
    prefix: &[usize],
    graph: &WitnessGraph,
    tables: &WitnessTables,
) -> Result<(), String> {
    let clauses = encode_trace_cnf(prefix, graph, tables)?;
    match oracle.solve_certified(&clauses) {
        CertifiedSatVerdict::Unsat(mut cert) => {
            cert.label = format!("3a_trace_prefix_len_{}", prefix.len());
            crate::engine::record_proof_cert(cert);
            Ok(())
        }
        CertifiedSatVerdict::Sat(model) => {
            if let Some(seq) = decode_assignment(&model, prefix.len(), tables.domain_len) {
                if verify_trace_witness(prefix, graph, tables, &seq) {
                    return Err("stage 2 refutation contradicted by verified SAT trace".to_string());
                }
            }
            Err("stage 2 counterexample UNSAT cross-check returned unexpected SAT".to_string())
        }
        CertifiedSatVerdict::Unknown(msg) => Err(format!(
            "stage 2 counterexample UNSAT cross-check inconclusive: {msg}"
        )),
    }
}

fn reconstruct_prefix(
    parents: &[(usize, Option<usize>)],
    mut idx: usize,
    tail: usize,
) -> Vec<usize> {
    let mut path = vec![tail];
    loop {
        let (node, parent) = parents[idx];
        path.push(node);
        match parent {
            Some(prev) => idx = prev,
            None => break,
        }
    }
    path.reverse();
    path
}

fn sample_concrete_prefix(graph: &WitnessGraph) -> Vec<usize> {
    let mut trace = vec![graph.inits[0]];
    let mut seen = HashSet::new();
    seen.insert(graph.inits[0]);
    for _ in 0..graph.node_fps.len() {
        let cur = *trace.last().expect("non-empty trace");
        let Some(&next) = graph.edges[cur].first() else {
            break;
        };
        trace.push(next);
        if !seen.insert(next) {
            break;
        }
    }
    trace
}

pub fn solve_witness_problem(
    oracle: &dyn WitnessOraclePort,
    graph: &WitnessGraph,
    tables: &WitnessTables,
) -> Result<WitnessOutcome, String> {
    validate_shapes(graph, tables)?;
    if graph.inits.is_empty() {
        return Ok(WitnessOutcome::HistoryVerified);
    }
    let d = tables.domain_len;
    if d == 0 {
        let prefix = vec![graph.inits[0]];
        confirm_unsat_prefix(oracle, &prefix, graph, tables)?;
        return Ok(WitnessOutcome::Refuted {
            prefix,
            failing_step: 0,
        });
    }

    let reach = cnf::reachable_states(graph);
    let (clauses, slot_of) = encode_mapping_cnf_inner(graph, tables, &reach)?;
    let reach_count = slot_of.iter().filter(|s| s.is_some()).count();
    match oracle.solve_certified(&clauses) {
        CertifiedSatVerdict::Sat(model) => {
            let decoded = decode_assignment(&model, reach_count, d)
                .ok_or_else(|| "SAT witness model failed decoding".to_string())?;
            let mut mapping = vec![0usize; graph.node_fps.len()];
            for (u, slot_opt) in slot_of.iter().enumerate() {
                if let Some(slot) = *slot_opt {
                    mapping[u] = decoded[slot];
                }
            }
            if !verify_mapping(graph, tables, &mapping) {
                return Err("SAT witness failed independent verification".to_string());
            }
            return Ok(WitnessOutcome::MappingVerified(mapping));
        }
        CertifiedSatVerdict::Unsat(mut cert) => {
            cert.label = "3a_static_mapping".to_string();
            crate::engine::record_proof_cert(cert);
        }
        CertifiedSatVerdict::Unknown(_) => {}
    }

    let words = d.div_ceil(64);
    let mut visited: HashSet<(usize, Vec<u64>)> = HashSet::new();
    let mut parents: Vec<(usize, Option<usize>)> = Vec::new();
    let mut queue: VecDeque<(usize, Vec<u64>, usize)> = VecDeque::new();

    for &u0 in &graph.inits {
        let mut init_set = vec![0u64; words];
        let mut any = false;
        for val in 0..d {
            if tables.init_ok[u0][val] && tables.state_ok[u0][val] {
                init_set[val / 64] |= 1u64 << (val % 64);
                any = true;
            }
        }
        if !any {
            let prefix = vec![u0];
            confirm_unsat_prefix(oracle, &prefix, graph, tables)?;
            return Ok(WitnessOutcome::Refuted {
                prefix,
                failing_step: 0,
            });
        }
        if visited.insert((u0, init_set.clone())) {
            let pid = parents.len();
            parents.push((u0, None));
            queue.push_back((u0, init_set, pid));
            if visited.len() > MAX_SUBSET_STATES {
                return Err("history subset construction state limit exceeded".to_string());
            }
        }
    }

    while let Some((u, subset, pid)) = queue.pop_front() {
        for (edge_idx, &w) in graph.edges[u].iter().enumerate() {
            let mut next_set = vec![0u64; words];
            let mut any = false;
            let row = &tables.edge_ok[u][edge_idx];
            for d2 in 0..d {
                if !tables.state_ok[w][d2] {
                    continue;
                }
                let mut ok = false;
                for d1 in 0..d {
                    if (subset[d1 / 64] & (1u64 << (d1 % 64))) != 0 && row[d1 * d + d2] {
                        ok = true;
                        break;
                    }
                }
                if ok {
                    next_set[d2 / 64] |= 1u64 << (d2 % 64);
                    any = true;
                }
            }
            if !any {
                let prefix = reconstruct_prefix(&parents, pid, w);
                let failing_step = prefix.len().saturating_sub(1);
                confirm_unsat_prefix(oracle, &prefix, graph, tables)?;
                return Ok(WitnessOutcome::Refuted {
                    prefix,
                    failing_step,
                });
            }
            if visited.insert((w, next_set.clone())) {
                let next_pid = parents.len();
                parents.push((w, Some(pid)));
                queue.push_back((w, next_set, next_pid));
                if visited.len() > MAX_SUBSET_STATES {
                    return Err("history subset construction state limit exceeded".to_string());
                }
            }
        }
    }

    let sample = sample_concrete_prefix(graph);
    let sample_clauses = encode_trace_cnf(&sample, graph, tables)?;
    match oracle.solve(&sample_clauses) {
        SatVerdict::Sat(model) => {
            let seq = decode_assignment(&model, sample.len(), d)
                .ok_or_else(|| "sample history SAT model failed decoding".to_string())?;
            if !verify_trace_witness(&sample, graph, tables, &seq) {
                return Err("sample history witness failed verification".to_string());
            }
            Ok(WitnessOutcome::HistoryVerified)
        }
        other => Err(format!(
            "history witness cross-check failed on reachable prefix: {other:?}"
        )),
    }
}

#[cfg(test)]
#[path = "temporal_exists_tests.rs"]
mod tests;
