#[path = "ext_machine_closure/oracle.rs"]
mod oracle;

use oracle::{action_expr, assert_matches_oracle, mk_edge, mk_graph, state_expr, OracleGraph};
use tla_check::liveness::machine_closure::check_machine_closure;
use tla_check::liveness::solution::process_liveness;
use tla_check::liveness::LiveExpr;

#[test]
fn empty_init_and_empty_solutions_behave_as_specified() {
    let formula = LiveExpr::All(Box::new(LiveExpr::Even(Box::new(action_expr(0)))));
    let solutions = process_liveness(&formula).unwrap();
    let empty = mk_graph(&[], &[], &[], vec![]);
    assert_matches_oracle(&empty, &solutions, "empty_init");

    let two = mk_graph(&[10, 20], &[0], &[&[], &[]], vec![mk_edge(0, 1, &[])]);
    let got = check_machine_closure(&[], &two.to_compact(&[])).unwrap();
    assert_eq!(got.witness_path, vec![10]);
    assert_eq!(got.dead_fp, 10);
    assert_eq!(got.dead_state, 0);
    assert_eq!(got.reachable_count, 2);
    assert_eq!(got.fair_reachable_count, 0);
}

#[test]
fn machine_closed_wf_and_sf_with_ea_action_pass() {
    let wf_sol = process_liveness(&LiveExpr::All(Box::new(LiveExpr::Even(Box::new(
        action_expr(0),
    )))))
    .unwrap();
    let wf_graph = mk_graph(
        &[1, 2, 3],
        &[0],
        &[&[], &[], &[]],
        vec![
            mk_edge(0, 1, &[false]),
            mk_edge(1, 2, &[true]),
            mk_edge(2, 1, &[false]),
            mk_edge(2, 2, &[false]),
        ],
    );
    assert_matches_oracle(&wf_graph, &wf_sol, "machine_closed_wf");

    let ea_ae = LiveExpr::Conj(vec![
        LiveExpr::Even(Box::new(LiveExpr::All(Box::new(action_expr(0))))),
        LiveExpr::All(Box::new(LiveExpr::Even(Box::new(action_expr(1))))),
    ]);
    let ea_ae_sol = process_liveness(&ea_ae).unwrap();
    let ea_ae_graph = mk_graph(
        &[10, 20, 30, 40],
        &[0],
        &[&[], &[], &[], &[]],
        vec![
            mk_edge(0, 1, &[false, false]),
            mk_edge(1, 2, &[true, false]),
            mk_edge(2, 3, &[true, true]),
            mk_edge(3, 2, &[true, false]),
        ],
    );
    assert_matches_oracle(&ea_ae_graph, &ea_ae_sol, "machine_closed_ea_ae");
}

#[test]
fn contradictory_fairness_deadlock_and_shortest_witness_fail() {
    let formula = LiveExpr::Conj(vec![
        LiveExpr::All(Box::new(LiveExpr::Even(Box::new(action_expr(0))))),
        LiveExpr::All(Box::new(LiveExpr::Even(Box::new(action_expr(1))))),
    ]);
    let solutions = process_liveness(&formula).unwrap();
    let graph = mk_graph(
        &[100, 101, 102, 103, 104],
        &[0],
        &[&[], &[], &[], &[], &[]],
        vec![
            mk_edge(0, 1, &[true, false]),
            mk_edge(1, 1, &[true, true]),
            mk_edge(0, 2, &[true, false]),
            mk_edge(2, 3, &[true, false]),
            mk_edge(3, 4, &[true, false]),
            mk_edge(4, 4, &[true, false]),
        ],
    );
    assert_matches_oracle(&graph, &solutions, "contradictory_shortest");

    let deadlock = mk_graph(
        &[1, 2],
        &[0],
        &[&[], &[]],
        vec![mk_edge(0, 0, &[true, true]), mk_edge(0, 1, &[true, true])],
    );
    assert_matches_oracle(&deadlock, &solutions, "deadlock_blocked");
}

#[test]
fn tableau_eventually_p_cases_match_oracle() {
    let solutions = process_liveness(&LiveExpr::Even(Box::new(state_expr(0)))).unwrap();
    let non_mc = mk_graph(
        &[1, 2, 3],
        &[0],
        &[&[false], &[false], &[true]],
        vec![
            mk_edge(0, 1, &[]),
            mk_edge(1, 1, &[]),
            mk_edge(0, 2, &[]),
            mk_edge(2, 2, &[]),
        ],
    );
    assert_matches_oracle(&non_mc, &solutions, "tableau_non_mc");

    let shared_dead = mk_graph(
        &[10, 20, 30, 40],
        &[0],
        &[&[false], &[true], &[false], &[true]],
        vec![
            mk_edge(0, 1, &[]),
            mk_edge(1, 2, &[]),
            mk_edge(0, 2, &[]),
            mk_edge(2, 2, &[]),
            mk_edge(0, 3, &[]),
            mk_edge(3, 3, &[]),
        ],
    );
    assert_matches_oracle(&shared_dead, &solutions, "tableau_shared_dead_prefix");

    let closed = mk_graph(
        &[7, 8],
        &[0],
        &[&[false], &[true]],
        vec![mk_edge(0, 1, &[]), mk_edge(1, 0, &[]), mk_edge(1, 1, &[])],
    );
    assert_matches_oracle(&closed, &solutions, "tableau_closed");
}

#[test]
fn disjunction_tableau_and_dup_edges_match_oracle() {
    let disj = LiveExpr::Disj(vec![
        LiveExpr::Even(Box::new(state_expr(0))),
        LiveExpr::All(Box::new(LiveExpr::Even(Box::new(action_expr(0))))),
    ]);
    let solutions = process_liveness(&disj).unwrap();
    let graph = mk_graph(
        &[1, 2, 3],
        &[0],
        &[&[false], &[false], &[true]],
        vec![
            mk_edge(0, 1, &[false]),
            mk_edge(1, 1, &[true]),
            mk_edge(0, 2, &[false]),
            mk_edge(2, 2, &[true]),
        ],
    );
    assert_matches_oracle(&graph, &solutions, "disj_tableau_free_saves");

    let wf_sol = process_liveness(&LiveExpr::All(Box::new(LiveExpr::Even(Box::new(
        action_expr(0),
    )))))
    .unwrap();
    let dup = mk_graph(
        &[11, 22],
        &[0],
        &[&[], &[]],
        vec![
            mk_edge(0, 1, &[false]),
            mk_edge(0, 1, &[true]),
            mk_edge(1, 0, &[false]),
        ],
    );
    assert!(check_machine_closure(&wf_sol, &dup.to_compact(&wf_sol)).is_none());
    assert_matches_oracle(&dup, &wf_sol, "dup_edges");
}

#[test]
fn exhaustive_generated_graph_sweep_matches_oracle() {
    let formulas = [
        LiveExpr::All(Box::new(LiveExpr::Even(Box::new(action_expr(0))))),
        LiveExpr::Conj(vec![
            LiveExpr::Even(Box::new(LiveExpr::All(Box::new(action_expr(0))))),
            LiveExpr::All(Box::new(LiveExpr::Even(Box::new(action_expr(1))))),
        ]),
        LiveExpr::Conj(vec![
            LiveExpr::All(Box::new(LiveExpr::Even(Box::new(state_expr(0))))),
            LiveExpr::All(Box::new(LiveExpr::Even(Box::new(state_expr(1))))),
        ]),
        LiveExpr::Even(Box::new(state_expr(0))),
    ];
    let mut seed: u64 = 0x5EED_CAFE_1234_5678;
    let mut next_bit = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for (f_idx, formula) in formulas.iter().enumerate() {
        let solutions = process_liveness(formula).unwrap();
        for trial in 0..16usize {
            let nodes = 3 + ((next_bit() as usize) % 3);
            let state_labels: Vec<Vec<bool>> = (0..nodes)
                .map(|_| vec![(next_bit() & 1) != 0, (next_bit() & 1) != 0])
                .collect();
            let mut edges = Vec::new();
            for from in 0..nodes {
                for to in 0..nodes {
                    if (next_bit() % 10) < 4 {
                        edges.push(mk_edge(
                            from,
                            to,
                            &[(next_bit() & 1) != 0, (next_bit() & 1) != 0],
                        ));
                    }
                }
            }
            let graph = OracleGraph {
                nodes,
                fps: (0..nodes).map(|i| 1000 + i as u64).collect(),
                inits: vec![0],
                state_labels,
                edges,
            };
            assert_matches_oracle(&graph, &solutions, &format!("sweep_f{f_idx}_t{trial}"));
        }
    }
}
