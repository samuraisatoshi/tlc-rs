use std::collections::HashSet;

use crate::witness_port::{CertifiedSatVerdict, Clause, Literal, WitnessOraclePort};

use super::temporal_exists::{
    decode_assignment, encode_mapping_cnf_inner, reachable_states, solve_witness_problem,
    validate_shapes, verify_mapping, WitnessGraph, WitnessOutcome, WitnessTables,
};

#[path = "te_liveness_fair.rs"]
mod fair;
#[path = "te_liveness_lasso.rs"]
mod lasso;
#[path = "te_liveness_scc.rs"]
mod scc;
#[path = "te_liveness_transducer.rs"]
mod transducer;

pub use lasso::lasso_has_liveness_witness;
pub use scc::{check_mapping_liveness, check_mapping_liveness_with_fair};

const MAX_CEGIS_ROUNDS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeLiveKind {
    Eventually,
    AlwaysEventually,
    EventuallyAlways,
    LeadsTo,
    WeakFair,
    StrongFair,
}

#[derive(Debug, Clone)]
pub struct TeLiveTable {
    pub kind: TeLiveKind,
    pub is_action: bool,
    pub state_p: Vec<Vec<bool>>,
    pub state_q: Vec<Vec<bool>>,
    pub edge_p: Vec<Vec<Vec<bool>>>,
}

#[derive(Debug, Clone, Default)]
pub struct TeLivenessTables {
    pub obligations: Vec<TeLiveTable>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViolatingLasso {
    pub stem: Vec<usize>,
    pub stem_edges: Vec<usize>,
    pub cycle: Vec<usize>,
    pub cycle_edges: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LivenessWitnessOutcome {
    MappingVerified(Vec<usize>),
    HistoryVerified,
    Refuted { lasso: ViolatingLasso },
}

impl ViolatingLasso {
    pub fn flat_trace(&self) -> Vec<usize> {
        let mut out = self.stem.clone();
        if self.cycle.len() > 1 {
            out.extend_from_slice(&self.cycle[1..]);
        }
        out
    }
}

pub fn solve_liveness_witness_problem(
    oracle: &dyn WitnessOraclePort,
    graph: &WitnessGraph,
    tables: &WitnessTables,
    live: &TeLivenessTables,
) -> Result<LivenessWitnessOutcome, String> {
    solve_liveness_witness_problem_with_fair(oracle, graph, tables, live, &[])
}

pub fn solve_liveness_witness_problem_with_fair(
    oracle: &dyn WitnessOraclePort,
    graph: &WitnessGraph,
    tables: &WitnessTables,
    live: &TeLivenessTables,
    spec_fair: &[TeLiveTable],
) -> Result<LivenessWitnessOutcome, String> {
    validate_shapes(graph, tables)?;
    if graph.inits.is_empty() {
        return Ok(LivenessWitnessOutcome::HistoryVerified);
    }
    match solve_witness_problem(oracle, graph, tables)? {
        WitnessOutcome::Refuted { prefix, .. } => {
            let mut stem_edges = Vec::with_capacity(prefix.len().saturating_sub(1));
            for w in prefix.windows(2) {
                let ei = graph.edges[w[0]]
                    .iter()
                    .position(|&t| t == w[1])
                    .unwrap_or(0);
                stem_edges.push(ei);
            }
            let last = *prefix.last().unwrap_or(&0);
            let cyc_ei = graph.edges[last]
                .iter()
                .position(|&t| t == last)
                .unwrap_or(0);
            return Ok(LivenessWitnessOutcome::Refuted {
                lasso: ViolatingLasso {
                    stem: prefix,
                    stem_edges,
                    cycle: vec![last],
                    cycle_edges: vec![cyc_ei],
                },
            });
        }
        WitnessOutcome::MappingVerified(mapping) => {
            if live.obligations.is_empty() {
                return Ok(LivenessWitnessOutcome::MappingVerified(mapping));
            }
            match check_mapping_liveness_with_fair(graph, tables, live, spec_fair, &mapping) {
                None => return Ok(LivenessWitnessOutcome::MappingVerified(mapping)),
                Some(lasso) => {
                    if !lasso_has_liveness_witness(&lasso, graph, tables, live)? {
                        return Ok(LivenessWitnessOutcome::Refuted { lasso });
                    }
                }
            }
        }
        WitnessOutcome::HistoryVerified => {
            if live.obligations.is_empty() {
                return Ok(LivenessWitnessOutcome::HistoryVerified);
            }
        }
    }
    let d = tables.domain_len;
    if d == 0 {
        return Ok(LivenessWitnessOutcome::Refuted {
            lasso: ViolatingLasso {
                stem: vec![graph.inits[0]],
                stem_edges: Vec::new(),
                cycle: vec![graph.inits[0]],
                cycle_edges: vec![0],
            },
        });
    }
    let reach = reachable_states(graph);
    let (mut clauses, slot_of) = encode_mapping_cnf_inner(graph, tables, &reach)?;
    let reach_count = slot_of.iter().filter(|s| s.is_some()).count();

    for round in 0..MAX_CEGIS_ROUNDS {
        match oracle.solve_certified(&clauses) {
            CertifiedSatVerdict::Sat(model) => {
                let decoded = decode_assignment(&model, reach_count, d)
                    .ok_or_else(|| "CEGIS SAT model failed decoding".to_string())?;
                let mut mapping = vec![0usize; graph.node_fps.len()];
                for (u, slot_opt) in slot_of.iter().enumerate() {
                    if let Some(slot) = *slot_opt {
                        mapping[u] = decoded[slot];
                    }
                }
                if !verify_mapping(graph, tables, &mapping) {
                    return Err("CEGIS candidate failed safety verification".to_string());
                }
                match check_mapping_liveness_with_fair(graph, tables, live, spec_fair, &mapping) {
                    None => return Ok(LivenessWitnessOutcome::MappingVerified(mapping)),
                    Some(lasso) => {
                        if !lasso_has_liveness_witness(&lasso, graph, tables, live)? {
                            return Ok(LivenessWitnessOutcome::Refuted { lasso });
                        }
                        let mut seen = HashSet::new();
                        let mut block = Vec::new();
                        for &u in lasso.stem.iter().chain(lasso.cycle.iter()) {
                            if seen.insert(u) {
                                if let Some(slot) = slot_of[u] {
                                    let var = (slot * d + mapping[u] + 1) as u32;
                                    block.push(Literal::neg(var));
                                }
                            }
                        }
                        if block.is_empty() {
                            return Err("CEGIS blocking clause was empty".to_string());
                        }
                        clauses.push(Clause(block));
                    }
                }
            }
            CertifiedSatVerdict::Unsat(mut cert) => {
                cert.label = format!("3a_liveness_cegis_round_{round}");
                crate::engine::record_proof_cert(cert);
                break;
            }
            CertifiedSatVerdict::Unknown(msg) => {
                return Err(format!("CEGIS solver inconclusive: {msg}"));
            }
        }
    }

    transducer::solve_transducer_cegis(oracle, graph, tables, live, spec_fair, MAX_CEGIS_ROUNDS)
}

#[cfg(test)]
#[path = "te_liveness_tests.rs"]
mod tests;
