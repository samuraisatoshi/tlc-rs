use super::*;
use crate::cdcl_oracle::CdclOracle;
use crate::witness_port::{Clause, Literal, SatVerdict};

struct NextRng(u64);

impl NextRng {
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn next_usize(&mut self, bound: usize) -> usize {
        (self.next_u64() as usize) % bound
    }

    fn next_bool(&mut self, num: usize, den: usize) -> bool {
        self.next_usize(den) < num
    }
}

fn brute_force_has_mapping(graph: &WitnessGraph, tables: &WitnessTables) -> bool {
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

fn brute_force_find_refutation(
    graph: &WitnessGraph,
    tables: &WitnessTables,
    max_depth: usize,
) -> Option<usize> {
    let d = tables.domain_len;
    if graph.inits.is_empty() {
        return None;
    }
    if d == 0 {
        return Some(0);
    }
    fn has_witness_for_trace(
        trace: &[usize],
        step: usize,
        prev: usize,
        graph: &WitnessGraph,
        tables: &WitnessTables,
    ) -> bool {
        let u = trace[step];
        for val in 0..tables.domain_len {
            if !tables.state_ok[u][val] {
                continue;
            }
            if step == 0 {
                if !tables.init_ok[u][val] {
                    continue;
                }
            } else if !trace_pair_allowed(tables, graph, trace[step - 1], u, prev, val) {
                continue;
            }
            if step + 1 == trace.len() || has_witness_for_trace(trace, step + 1, val, graph, tables)
            {
                return true;
            }
        }
        false
    }
    let mut queue = VecDeque::new();
    for &u0 in &graph.inits {
        let trace = vec![u0];
        if !has_witness_for_trace(&trace, 0, 0, graph, tables) {
            return Some(0);
        }
        queue.push_back(trace);
    }
    while let Some(trace) = queue.pop_front() {
        if trace.len() > max_depth {
            continue;
        }
        let last = *trace.last().unwrap();
        for &w in &graph.edges[last] {
            let mut next = trace.clone();
            next.push(w);
            if !has_witness_for_trace(&next, 0, 0, graph, tables) {
                return Some(next.len() - 1);
            }
            if next.len() <= max_depth {
                queue.push_back(next);
            }
        }
    }
    None
}

fn random_instance(
    rng: &mut NextRng,
    n: usize,
    d: usize,
    stutter: bool,
) -> (WitnessGraph, WitnessTables) {
    let node_fps: Vec<u64> = (0..n).map(|i| (i as u64) + 100).collect();
    let init_count = 1 + rng.next_usize(n.min(2));
    let mut inits = Vec::new();
    for i in 0..init_count {
        let u = if i == 0 { 0 } else { rng.next_usize(n) };
        if !inits.contains(&u) {
            inits.push(u);
        }
    }
    let mut edges = vec![Vec::new(); n];
    for (u, out) in edges.iter_mut().enumerate() {
        if stutter {
            out.push(u);
        }
        let deg = rng.next_usize(n + 1);
        for _ in 0..deg {
            let w = rng.next_usize(n);
            if !out.contains(&w) {
                out.push(w);
            }
        }
    }
    let init_ok: Vec<Vec<bool>> = (0..n)
        .map(|_| (0..d).map(|_| rng.next_bool(3, 4)).collect())
        .collect();
    let state_ok: Vec<Vec<bool>> = (0..n)
        .map(|_| (0..d).map(|_| rng.next_bool(4, 5)).collect())
        .collect();
    let edge_ok: Vec<Vec<Vec<bool>>> = (0..n)
        .map(|u| {
            edges[u]
                .iter()
                .map(|_| (0..(d * d)).map(|_| rng.next_bool(3, 5)).collect())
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
fn differential_matches_brute_force_on_240_random_graphs() {
    let mut rng = NextRng(0x5EED_CAFE_1234_5678);
    let mut mapping_ok = 0usize;
    let mut history_ok = 0usize;
    let mut refuted = 0usize;

    for case in 0..240usize {
        let n = 1 + (case % 4);
        let d = 1 + ((case / 4) % 3);
        let stutter = case % 2 == 0;
        let (graph, tables) = random_instance(&mut rng, n, d, stutter);
        let oracle_mapping = brute_force_has_mapping(&graph, &tables);
        let outcome = solve_witness_problem(&CdclOracle, &graph, &tables).unwrap();
        match outcome {
            WitnessOutcome::MappingVerified(mapping) => {
                assert!(
                    oracle_mapping,
                    "case {case} claimed mapping without brute-force"
                );
                assert!(verify_mapping(&graph, &tables, &mapping));
                mapping_ok += 1;
            }
            WitnessOutcome::HistoryVerified => {
                assert!(
                    !oracle_mapping,
                    "case {case} missed existing memoryless mapping"
                );
                assert!(
                    brute_force_find_refutation(&graph, &tables, 5).is_none(),
                    "case {case} missed short refutation"
                );
                history_ok += 1;
            }
            WitnessOutcome::Refuted {
                prefix,
                failing_step,
            } => {
                assert!(
                    !oracle_mapping,
                    "case {case} refuted mapping-refinable graph"
                );
                assert_eq!(failing_step, prefix.len() - 1);
                let clauses = encode_trace_cnf(&prefix, &graph, &tables).unwrap();
                assert_eq!(CdclOracle.solve(&clauses), SatVerdict::Unsat);
                refuted += 1;
            }
        }
    }
    assert!(mapping_ok > 0 && refuted > 0);
    assert_eq!(mapping_ok + history_ok + refuted, 240);
}

#[test]
fn history_only_refinement_and_large_domain_sequential_counter() {
    let graph = WitnessGraph {
        node_fps: vec![1, 2],
        inits: vec![0],
        edges: vec![vec![1], vec![0]],
    };
    let mut edge_01 = vec![false; 16];
    edge_01[1] = true;
    edge_01[2 * 4 + 3] = true;
    let mut edge_10 = vec![false; 16];
    edge_10[4 + 2] = true;
    edge_10[3 * 4] = true;
    let tables = WitnessTables {
        domain_len: 4,
        init_ok: vec![vec![true, false, false, false], vec![false; 4]],
        state_ok: vec![
            vec![true, false, true, false],
            vec![false, true, false, true],
        ],
        edge_ok: vec![vec![edge_01], vec![edge_10]],
    };
    assert!(!brute_force_has_mapping(&graph, &tables));
    assert_eq!(
        solve_witness_problem(&CdclOracle, &graph, &tables).unwrap(),
        WitnessOutcome::HistoryVerified
    );

    let big_d = 18usize;
    let big_graph = WitnessGraph {
        node_fps: vec![10],
        inits: vec![0],
        edges: vec![vec![0]],
    };
    let mut big_edge = vec![false; big_d * big_d];
    big_edge[17 * big_d + 17] = true;
    let mut big_init = vec![false; big_d];
    big_init[17] = true;
    let big_tables = WitnessTables {
        domain_len: big_d,
        init_ok: vec![big_init],
        state_ok: vec![vec![true; big_d]],
        edge_ok: vec![vec![big_edge]],
    };
    match solve_witness_problem(&CdclOracle, &big_graph, &big_tables).unwrap() {
        WitnessOutcome::MappingVerified(mapping) => assert_eq!(mapping, vec![17]),
        other => panic!("expected MappingVerified, got {other:?}"),
    }
}

#[test]
fn tampered_oracle_and_empty_domain_fail_closed() {
    struct BogusSatOracle;
    impl WitnessOraclePort for BogusSatOracle {
        fn solve(&self, _clauses: &[Clause]) -> SatVerdict {
            SatVerdict::Sat(vec![Literal::pos(1)])
        }
    }
    let graph = WitnessGraph {
        node_fps: vec![1],
        inits: vec![0],
        edges: vec![vec![0]],
    };
    let tables = WitnessTables {
        domain_len: 1,
        init_ok: vec![vec![false]],
        state_ok: vec![vec![true]],
        edge_ok: vec![vec![vec![true]]],
    };
    assert!(solve_witness_problem(&BogusSatOracle, &graph, &tables).is_err());

    let empty = WitnessTables {
        domain_len: 0,
        init_ok: vec![Vec::new()],
        state_ok: vec![Vec::new()],
        edge_ok: vec![vec![Vec::new()]],
    };
    assert_eq!(
        solve_witness_problem(&CdclOracle, &graph, &empty).unwrap(),
        WitnessOutcome::Refuted {
            prefix: vec![0],
            failing_step: 0,
        }
    );
}
