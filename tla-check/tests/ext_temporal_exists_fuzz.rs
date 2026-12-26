use std::collections::{HashSet, VecDeque};

use tla_check::cdcl_oracle::CdclOracle;
use tla_check::liveness::temporal_exists::{
    reachable_states, solve_witness_problem, verify_mapping, WitnessGraph, WitnessOutcome,
    WitnessTables,
};
use tla_check::witness_port::{Clause, Literal, SatVerdict, WitnessOraclePort};

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn gen_range(&mut self, bound: usize) -> usize {
        (self.next_u64() as usize) % bound
    }

    fn chance(&mut self, num: usize, den: usize) -> bool {
        self.gen_range(den) < num
    }
}

fn edge_allowed(
    graph: &WitnessGraph,
    tables: &WitnessTables,
    src: usize,
    dst: usize,
    v1: usize,
    v2: usize,
) -> bool {
    let Some(pos) = graph.edges[src].iter().position(|&w| w == dst) else {
        return false;
    };
    let d = tables.domain_len;
    v1 < d && v2 < d && tables.edge_ok[src][pos][v1 * d + v2]
}

fn brute_has_mapping(graph: &WitnessGraph, tables: &WitnessTables) -> bool {
    let n = graph.node_fps.len();
    let d = tables.domain_len;
    if graph.inits.is_empty() {
        return true;
    }
    if d == 0 {
        return false;
    }
    let reach = reachable_states(graph);
    let mut assign = vec![0usize; n];
    fn dfs(
        u: usize,
        reach: &[bool],
        graph: &WitnessGraph,
        tables: &WitnessTables,
        assign: &mut [usize],
    ) -> bool {
        if u == reach.len() {
            return verify_mapping(graph, tables, assign);
        }
        if !reach[u] {
            return dfs(u + 1, reach, graph, tables, assign);
        }
        for val in 0..tables.domain_len {
            if !tables.state_ok[u][val] {
                continue;
            }
            if graph.inits.contains(&u) && !tables.init_ok[u][val] {
                continue;
            }
            assign[u] = val;
            if dfs(u + 1, reach, graph, tables, assign) {
                return true;
            }
        }
        false
    }
    dfs(0, &reach, graph, tables, &mut assign)
}

fn trace_has_witness_dp(graph: &WitnessGraph, tables: &WitnessTables, trace: &[usize]) -> bool {
    let d = tables.domain_len;
    if trace.is_empty() || d == 0 {
        return false;
    }
    let u0 = trace[0];
    let mut cur: Vec<bool> = (0..d)
        .map(|val| tables.state_ok[u0][val] && tables.init_ok[u0][val])
        .collect();
    if !cur.iter().any(|&ok| ok) {
        return false;
    }
    for pair in trace.windows(2) {
        let src = pair[0];
        let dst = pair[1];
        let Some(pos) = graph.edges[src].iter().position(|&w| w == dst) else {
            return false;
        };
        let mut next = vec![false; d];
        for (v1, &ok) in cur.iter().enumerate() {
            if !ok {
                continue;
            }
            for (v2, slot) in next.iter_mut().enumerate() {
                if tables.state_ok[dst][v2] && tables.edge_ok[src][pos][v1 * d + v2] {
                    *slot = true;
                }
            }
        }
        if !next.iter().any(|&ok| ok) {
            return false;
        }
        cur = next;
    }
    true
}

fn trace_is_valid_path(graph: &WitnessGraph, trace: &[usize]) -> bool {
    if trace.is_empty() || !graph.inits.contains(&trace[0]) {
        return false;
    }
    for pair in trace.windows(2) {
        if !graph.edges[pair[0]].contains(&pair[1]) {
            return false;
        }
    }
    true
}

fn brute_find_short_refutation(
    graph: &WitnessGraph,
    tables: &WitnessTables,
    max_depth: usize,
) -> Option<usize> {
    if graph.inits.is_empty() {
        return None;
    }
    if tables.domain_len == 0 {
        return Some(0);
    }
    let mut queue = VecDeque::new();
    let mut seen = HashSet::new();
    for &u0 in &graph.inits {
        let tr = vec![u0];
        if !trace_has_witness_dp(graph, tables, &tr) {
            return Some(0);
        }
        if seen.insert(tr.clone()) {
            queue.push_back(tr);
        }
    }
    while let Some(trace) = queue.pop_front() {
        if trace.len() > max_depth {
            continue;
        }
        let last = *trace.last().unwrap();
        for &w in &graph.edges[last] {
            let mut next = trace.clone();
            next.push(w);
            if !trace_has_witness_dp(graph, tables, &next) {
                return Some(next.len() - 1);
            }
            if next.len() <= max_depth && queue.len() < 4000 && seen.insert(next.clone()) {
                queue.push_back(next);
            }
        }
    }
    None
}

fn random_graph(
    rng: &mut SplitMix64,
    n: usize,
    d: usize,
    stutter: bool,
) -> (WitnessGraph, WitnessTables) {
    let node_fps: Vec<u64> = (0..n).map(|i| 1000 + i as u64).collect();
    let init_count = rng.gen_range(n.min(3) + 1);
    let mut inits = Vec::new();
    for _ in 0..init_count {
        let u = rng.gen_range(n);
        if !inits.contains(&u) {
            inits.push(u);
        }
    }
    let mut edges = vec![Vec::new(); n];
    for (u, out) in edges.iter_mut().enumerate() {
        if stutter {
            out.push(u);
        }
        let deg = rng.gen_range(n + 1);
        for _ in 0..deg {
            let w = rng.gen_range(n);
            if !out.contains(&w) {
                out.push(w);
            }
        }
    }
    let init_num = 1 + rng.gen_range(4);
    let state_num = 1 + rng.gen_range(5);
    let edge_num = 1 + rng.gen_range(5);
    let init_ok: Vec<Vec<bool>> = (0..n)
        .map(|_| (0..d).map(|_| rng.chance(init_num, 4)).collect())
        .collect();
    let state_ok: Vec<Vec<bool>> = (0..n)
        .map(|_| (0..d).map(|_| rng.chance(state_num, 5)).collect())
        .collect();
    let edge_ok: Vec<Vec<Vec<bool>>> = (0..n)
        .map(|u| {
            edges[u]
                .iter()
                .map(|_| (0..(d * d)).map(|_| rng.chance(edge_num, 5)).collect())
                .collect()
        })
        .collect();
    (
        WitnessGraph {
            node_fps,
            inits,
            edges,
        },
        WitnessTables {
            domain_len: d,
            init_ok,
            state_ok,
            edge_ok,
        },
    )
}

#[test]
fn fuzz_witness_solver_matches_brute_force_1000_graphs() {
    let mut rng = SplitMix64(0x3A_F022_2026_1225);
    let mut mapping_ok = 0usize;
    let mut history_ok = 0usize;
    let mut refuted_ok = 0usize;

    for idx in 0..1000usize {
        let n = 1 + rng.gen_range(5);
        let d = rng.gen_range(4);
        let stutter = rng.chance(1, 2);
        let (graph, tables) = random_graph(&mut rng, n, d, stutter);
        let outcome = solve_witness_problem(&CdclOracle, &graph, &tables)
            .unwrap_or_else(|err| panic!("graph {idx} solver error: {err}"));
        let bf_mapping = brute_has_mapping(&graph, &tables);

        match outcome {
            WitnessOutcome::MappingVerified(mapping) => {
                mapping_ok += 1;
                assert!(
                    verify_mapping(&graph, &tables, &mapping),
                    "graph {idx}: invalid verified mapping"
                );
                assert!(
                    bf_mapping,
                    "graph {idx}: solver found mapping where brute force did not"
                );
            }
            WitnessOutcome::HistoryVerified => {
                history_ok += 1;
                assert!(
                    graph.inits.is_empty() || !bf_mapping,
                    "graph {idx}: solver fell back to history even though mapping exists"
                );
                let refut = brute_find_short_refutation(&graph, &tables, (n * 2).min(6));
                assert!(
                    refut.is_none(),
                    "graph {idx}: history verified despite short refutation at {refut:?}"
                );
            }
            WitnessOutcome::Refuted {
                prefix,
                failing_step,
            } => {
                refuted_ok += 1;
                assert!(
                    !bf_mapping,
                    "graph {idx}: solver refuted graph with valid mapping"
                );
                if tables.domain_len == 0 {
                    assert_eq!(failing_step, 0, "graph {idx}: empty domain failing step");
                    assert!(
                        prefix.len() == 1 && graph.inits.contains(&prefix[0]),
                        "graph {idx}: empty domain prefix invalid"
                    );
                } else {
                    assert!(
                        trace_is_valid_path(&graph, &prefix),
                        "graph {idx}: refuted prefix is not a valid path"
                    );
                    assert_eq!(
                        failing_step + 1,
                        prefix.len(),
                        "graph {idx}: failing step mismatch"
                    );
                    assert!(
                        !trace_has_witness_dp(&graph, &tables, &prefix),
                        "graph {idx}: refuted prefix actually has a witness"
                    );
                }
            }
        }
        for u in 0..n {
            for &w in &graph.edges[u] {
                if d > 0 {
                    let _ = edge_allowed(&graph, &tables, u, w, 0, 0);
                }
            }
        }
    }

    assert!(mapping_ok > 0 && history_ok > 0 && refuted_ok > 0);
}

#[test]
fn fuzz_large_domain_sinz_sequential_counter() {
    let mut rng = SplitMix64(0x51A2_C0FF_EE00_0001);
    let mut verified_count = 0usize;
    let mut refuted_count = 0usize;

    for idx in 0..100usize {
        let n = 2 + rng.gen_range(3);
        let d = 17 + rng.gen_range(8);
        let (graph, tables) = random_graph(&mut rng, n, d, true);
        let outcome = solve_witness_problem(&CdclOracle, &graph, &tables)
            .unwrap_or_else(|err| panic!("sinz graph {idx} error: {err}"));

        match outcome {
            WitnessOutcome::MappingVerified(mapping) => {
                verified_count += 1;
                assert!(
                    verify_mapping(&graph, &tables, &mapping),
                    "sinz graph {idx}: invalid mapping"
                );
            }
            WitnessOutcome::HistoryVerified => {
                assert!(
                    brute_find_short_refutation(&graph, &tables, 3).is_none(),
                    "sinz graph {idx}: history verified with depth<=3 refutation"
                );
            }
            WitnessOutcome::Refuted {
                prefix,
                failing_step,
            } => {
                refuted_count += 1;
                assert!(trace_is_valid_path(&graph, &prefix));
                assert_eq!(failing_step + 1, prefix.len());
                assert!(!trace_has_witness_dp(&graph, &tables, &prefix));
            }
        }
    }

    assert!(verified_count + refuted_count > 0);
}

fn eval_cnf(clauses: &[Clause], assignment: u32) -> bool {
    clauses.iter().all(|clause| {
        clause.0.iter().any(|lit| {
            let bit = (assignment >> (lit.var - 1)) & 1 == 1;
            bit == lit.positive
        })
    })
}

fn eval_model(clauses: &[Clause], model: &[Literal]) -> bool {
    let mut vals = std::collections::HashMap::new();
    for lit in model {
        vals.insert(lit.var, lit.positive);
    }
    clauses.iter().all(|clause| {
        clause
            .0
            .iter()
            .any(|lit| vals.get(&lit.var).copied().unwrap_or(false) == lit.positive)
    })
}

#[test]
fn fuzz_cdcl_oracle_500_random_cnfs() {
    let mut rng = SplitMix64(0xCDCF_5A70_2026_0500);
    let mut sat_count = 0usize;
    let mut unsat_count = 0usize;

    for idx in 0..500usize {
        let num_vars = 1 + rng.gen_range(9);
        let num_clauses = rng.gen_range(num_vars * 6 + 1);
        let mut clauses = Vec::with_capacity(num_clauses);
        for _ in 0..num_clauses {
            let width = 1 + rng.gen_range(3);
            let mut lits = Vec::with_capacity(width);
            for _ in 0..width {
                let var = (1 + rng.gen_range(num_vars)) as u32;
                let positive = rng.chance(1, 2);
                lits.push(Literal { var, positive });
            }
            clauses.push(Clause(lits));
        }

        let mut bf_sat = false;
        let limit = 1u32 << num_vars;
        for mask in 0..limit {
            if eval_cnf(&clauses, mask) {
                bf_sat = true;
                break;
            }
        }

        match CdclOracle.solve(&clauses) {
            SatVerdict::Sat(model) => {
                sat_count += 1;
                assert!(bf_sat, "cnf {idx}: CDCL returned SAT for UNSAT formula");
                assert!(
                    eval_model(&clauses, &model),
                    "cnf {idx}: returned model fails clause evaluation"
                );
            }
            SatVerdict::Unsat => {
                unsat_count += 1;
                assert!(!bf_sat, "cnf {idx}: CDCL returned UNSAT for SAT formula");
            }
            SatVerdict::Unknown(reason) => {
                panic!("cnf {idx}: unexpected Unknown({reason})");
            }
        }
    }

    assert!(sat_count > 0 && unsat_count > 0);
}
