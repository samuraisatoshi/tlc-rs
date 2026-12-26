use std::collections::VecDeque;

use crate::witness_port::{Clause, Literal};

use super::{WitnessGraph, WitnessTables};

const MAX_SAT_VARS: usize = 500_000;

pub(super) fn validate_shapes(graph: &WitnessGraph, tables: &WitnessTables) -> Result<(), String> {
    let n = graph.node_fps.len();
    let d = tables.domain_len;
    if graph.edges.len() != n
        || tables.init_ok.len() != n
        || tables.state_ok.len() != n
        || tables.edge_ok.len() != n
    {
        return Err("witness graph and table node counts do not match".to_string());
    }
    for &u in &graph.inits {
        if u >= n {
            return Err("witness init index out of bounds".to_string());
        }
    }
    let pair_len = d
        .checked_mul(d)
        .ok_or_else(|| "witness domain size overflow".to_string())?;
    for u in 0..n {
        if tables.init_ok[u].len() != d || tables.state_ok[u].len() != d {
            return Err("witness state table width mismatch".to_string());
        }
        if tables.edge_ok[u].len() != graph.edges[u].len() {
            return Err("witness edge table length mismatch".to_string());
        }
        for (edge_idx, &w) in graph.edges[u].iter().enumerate() {
            if w >= n {
                return Err("witness edge target out of bounds".to_string());
            }
            if graph.edges[u][..edge_idx].contains(&w) {
                return Err("witness graph contains duplicate parallel edge".to_string());
            }
            if tables.edge_ok[u][edge_idx].len() != pair_len {
                return Err("witness edge table width mismatch".to_string());
            }
        }
    }
    Ok(())
}

pub fn reachable_states(graph: &WitnessGraph) -> Vec<bool> {
    let mut reach = vec![false; graph.node_fps.len()];
    let mut queue = VecDeque::new();
    for &init in &graph.inits {
        if !reach[init] {
            reach[init] = true;
            queue.push_back(init);
        }
    }
    while let Some(u) = queue.pop_front() {
        for &w in &graph.edges[u] {
            if !reach[w] {
                reach[w] = true;
                queue.push_back(w);
            }
        }
    }
    reach
}

fn push_exactly_one(
    base_var: usize,
    domain_len: usize,
    next_var: &mut usize,
    clauses: &mut Vec<Clause>,
) -> Result<(), String> {
    let mut alo = Vec::with_capacity(domain_len);
    for d in 0..domain_len {
        let v = base_var + d;
        if v > u32::MAX as usize {
            return Err("SAT variable index exceeds u32::MAX".to_string());
        }
        alo.push(Literal::pos(v as u32));
    }
    clauses.push(Clause(alo));
    if domain_len <= 1 {
        return Ok(());
    }
    if domain_len <= 16 {
        for i in 0..domain_len {
            for j in (i + 1)..domain_len {
                clauses.push(Clause(vec![
                    Literal::neg((base_var + i) as u32),
                    Literal::neg((base_var + j) as u32),
                ]));
            }
        }
        return Ok(());
    }
    let aux_count = domain_len - 1;
    let aux_base = *next_var;
    *next_var = next_var
        .checked_add(aux_count)
        .ok_or_else(|| "SAT variable count overflow".to_string())?;
    if *next_var - 1 > MAX_SAT_VARS || *next_var - 1 > u32::MAX as usize {
        return Err("SAT variable budget exceeded".to_string());
    }
    clauses.push(Clause(vec![
        Literal::neg(base_var as u32),
        Literal::pos(aux_base as u32),
    ]));
    for i in 1..domain_len {
        let x_i = (base_var + i) as u32;
        let s_prev = (aux_base + i - 1) as u32;
        clauses.push(Clause(vec![Literal::neg(x_i), Literal::neg(s_prev)]));
        if i + 1 < domain_len {
            let s_i = (aux_base + i) as u32;
            clauses.push(Clause(vec![Literal::neg(x_i), Literal::pos(s_i)]));
            clauses.push(Clause(vec![Literal::neg(s_prev), Literal::pos(s_i)]));
        }
    }
    Ok(())
}

pub fn encode_mapping_cnf(
    graph: &WitnessGraph,
    tables: &WitnessTables,
) -> Result<Vec<Clause>, String> {
    validate_shapes(graph, tables)?;
    let reach = reachable_states(graph);
    let (clauses, _) = encode_mapping_cnf_inner(graph, tables, &reach)?;
    Ok(clauses)
}

pub(super) fn encode_mapping_cnf_inner(
    graph: &WitnessGraph,
    tables: &WitnessTables,
    reach: &[bool],
) -> Result<(Vec<Clause>, Vec<Option<usize>>), String> {
    let n = graph.node_fps.len();
    let d = tables.domain_len;
    let mut slot_of = vec![None; n];
    let mut reach_count = 0usize;
    for (u, &is_reach) in reach.iter().enumerate() {
        if is_reach {
            slot_of[u] = Some(reach_count);
            reach_count += 1;
        }
    }
    if reach_count == 0 || d == 0 {
        return Ok((Vec::new(), slot_of));
    }
    let primary_vars = reach_count
        .checked_mul(d)
        .ok_or_else(|| "SAT variable count overflow".to_string())?;
    if primary_vars > MAX_SAT_VARS || primary_vars > u32::MAX as usize {
        return Err("SAT variable budget exceeded".to_string());
    }
    let mut next_var = primary_vars + 1;
    let mut clauses = Vec::new();
    for slot in 0..reach_count {
        let base = slot * d + 1;
        push_exactly_one(base, d, &mut next_var, &mut clauses)?;
    }
    for &u in &graph.inits {
        let Some(slot) = slot_of[u] else {
            continue;
        };
        let base = slot * d + 1;
        for (val, &ok) in tables.init_ok[u].iter().enumerate().take(d) {
            if !ok {
                clauses.push(Clause(vec![Literal::neg((base + val) as u32)]));
            }
        }
    }
    for (u, slot_opt) in slot_of.iter().enumerate() {
        let Some(slot) = *slot_opt else {
            continue;
        };
        let base = slot * d + 1;
        for (val, &ok) in tables.state_ok[u].iter().enumerate().take(d) {
            if !ok {
                clauses.push(Clause(vec![Literal::neg((base + val) as u32)]));
            }
        }
        for (edge_idx, &w) in graph.edges[u].iter().enumerate() {
            let Some(w_slot) = slot_of[w] else {
                continue;
            };
            let w_base = w_slot * d + 1;
            let row = &tables.edge_ok[u][edge_idx];
            for d1 in 0..d {
                for d2 in 0..d {
                    if !row[d1 * d + d2] {
                        clauses.push(Clause(vec![
                            Literal::neg((base + d1) as u32),
                            Literal::neg((w_base + d2) as u32),
                        ]));
                    }
                }
            }
        }
    }
    Ok((clauses, slot_of))
}

pub(super) fn decode_assignment(
    model: &[Literal],
    slot_count: usize,
    domain_len: usize,
) -> Option<Vec<usize>> {
    let mut out = vec![None; slot_count];
    for lit in model {
        if !lit.positive || lit.var == 0 {
            continue;
        }
        let idx = (lit.var - 1) as usize;
        if idx >= slot_count * domain_len {
            continue;
        }
        let slot = idx / domain_len;
        let val = idx % domain_len;
        if out[slot].is_some() {
            return None;
        }
        out[slot] = Some(val);
    }
    out.into_iter().collect()
}

pub(super) fn trace_pair_allowed(
    tables: &WitnessTables,
    graph: &WitnessGraph,
    u: usize,
    w: usize,
    d1: usize,
    d2: usize,
) -> bool {
    let d = tables.domain_len;
    graph.edges[u]
        .iter()
        .enumerate()
        .any(|(edge_idx, &target)| target == w && tables.edge_ok[u][edge_idx][d1 * d + d2])
}

pub fn encode_trace_cnf(
    trace: &[usize],
    graph: &WitnessGraph,
    tables: &WitnessTables,
) -> Result<Vec<Clause>, String> {
    validate_shapes(graph, tables)?;
    if trace.is_empty() {
        return Ok(Vec::new());
    }
    let d = tables.domain_len;
    if d == 0 {
        return Ok(vec![Clause(Vec::new())]);
    }
    let primary_vars = trace
        .len()
        .checked_mul(d)
        .ok_or_else(|| "trace SAT variable overflow".to_string())?;
    if primary_vars > MAX_SAT_VARS || primary_vars > u32::MAX as usize {
        return Err("trace SAT variable budget exceeded".to_string());
    }
    let mut next_var = primary_vars + 1;
    let mut clauses = Vec::new();
    for (step, &u) in trace.iter().enumerate() {
        if u >= graph.node_fps.len() {
            return Err("trace node index out of bounds".to_string());
        }
        let base = step * d + 1;
        push_exactly_one(base, d, &mut next_var, &mut clauses)?;
        for val in 0..d {
            let ok = if step == 0 {
                tables.init_ok[u][val] && tables.state_ok[u][val]
            } else {
                tables.state_ok[u][val]
            };
            if !ok {
                clauses.push(Clause(vec![Literal::neg((base + val) as u32)]));
            }
        }
        if step + 1 < trace.len() {
            let w = trace[step + 1];
            let w_base = (step + 1) * d + 1;
            for d1 in 0..d {
                for d2 in 0..d {
                    if !trace_pair_allowed(tables, graph, u, w, d1, d2) {
                        clauses.push(Clause(vec![
                            Literal::neg((base + d1) as u32),
                            Literal::neg((w_base + d2) as u32),
                        ]));
                    }
                }
            }
        }
    }
    Ok(clauses)
}
