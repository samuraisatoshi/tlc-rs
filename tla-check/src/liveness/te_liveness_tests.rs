use crate::cdcl_oracle::CdclOracle;

use super::super::temporal_exists::{WitnessGraph, WitnessTables};
use super::{
    check_mapping_liveness, lasso_has_liveness_witness, solve_liveness_witness_problem,
    LivenessWitnessOutcome, TeLiveKind, TeLiveTable, TeLivenessTables, ViolatingLasso,
};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn bool(&mut self) -> bool {
        (self.next() & 1) == 1
    }

    fn range(&mut self, n: usize) -> usize {
        (self.next() as usize) % n
    }
}

fn brute_lasso_exists(
    lasso: &ViolatingLasso,
    tables: &WitnessTables,
    live: &TeLivenessTables,
) -> bool {
    let d = tables.domain_len;
    if d == 0 {
        return false;
    }
    let stem_len = lasso.stem.len();
    let cyc_len = lasso.cycle.len();
    let max_total = stem_len + cyc_len * (d + 1);
    let mut seq = Vec::with_capacity(max_total);

    fn dfs_stem(
        pos: usize,
        lasso: &ViolatingLasso,
        tables: &WitnessTables,
        live: &TeLivenessTables,
        seq: &mut Vec<usize>,
    ) -> bool {
        let d = tables.domain_len;
        let u = lasso.stem[pos];
        for val in 0..d {
            if !tables.state_ok[u][val] {
                continue;
            }
            if pos == 0 && !tables.init_ok[u][val] {
                continue;
            }
            if pos > 0 {
                let prev_u = lasso.stem[pos - 1];
                let ei = lasso.stem_edges[pos - 1];
                let prev_v = seq[pos - 1];
                if !tables.edge_ok[prev_u][ei][prev_v * d + val] {
                    continue;
                }
            }
            seq.push(val);
            let ok = if pos + 1 < lasso.stem.len() {
                dfs_stem(pos + 1, lasso, tables, live, seq)
            } else {
                dfs_cycle(0, lasso, tables, live, seq, seq.len() - 1)
            };
            seq.pop();
            if ok {
                return true;
            }
        }
        false
    }

    fn check_periodic_run(
        lasso: &ViolatingLasso,
        tables: &WitnessTables,
        live: &TeLivenessTables,
        seq: &[usize],
        cyc_start: usize,
    ) -> bool {
        let d = tables.domain_len;
        let stem_len = lasso.stem.len();
        let cyc_len = lasso.cycle.len();
        let node_at = |i: usize| {
            if i < stem_len {
                lasso.stem[i]
            } else {
                lasso.cycle[(i - stem_len + 1) % cyc_len]
            }
        };
        let edge_at = |i: usize| {
            if i + 1 < stem_len {
                lasso.stem_edges[i]
            } else {
                lasso.cycle_edges[(i + 1 - stem_len) % cyc_len]
            }
        };
        let end = seq.len();
        for ob in &live.obligations {
            match ob.kind {
                TeLiveKind::Eventually => {
                    let hit = if !ob.is_action {
                        (0..end).any(|i| ob.state_p[node_at(i)][seq[i]])
                    } else {
                        (0..end).any(|i| {
                            let next_i = if i + 1 < end { i + 1 } else { cyc_start };
                            ob.edge_p[node_at(i)][edge_at(i)][seq[i] * d + seq[next_i]]
                        })
                    };
                    if !hit {
                        return false;
                    }
                }
                TeLiveKind::AlwaysEventually => {
                    let hit = if !ob.is_action {
                        (cyc_start..end).any(|i| ob.state_p[node_at(i)][seq[i]])
                    } else {
                        (cyc_start..end).any(|i| {
                            let next_i = if i + 1 < end { i + 1 } else { cyc_start };
                            ob.edge_p[node_at(i)][edge_at(i)][seq[i] * d + seq[next_i]]
                        })
                    };
                    if !hit {
                        return false;
                    }
                }
                TeLiveKind::EventuallyAlways => {
                    let all_ok = if !ob.is_action {
                        (cyc_start..end).all(|i| ob.state_p[node_at(i)][seq[i]])
                    } else {
                        (cyc_start..end).all(|i| {
                            let next_i = if i + 1 < end { i + 1 } else { cyc_start };
                            ob.edge_p[node_at(i)][edge_at(i)][seq[i] * d + seq[next_i]]
                        })
                    };
                    if !all_ok {
                        return false;
                    }
                }
                TeLiveKind::LeadsTo => {
                    let stem_pending = (0..cyc_start).fold(false, |pend, i| {
                        let u = node_at(i);
                        if ob.state_q[u][seq[i]] {
                            false
                        } else if ob.state_p[u][seq[i]] {
                            true
                        } else {
                            pend
                        }
                    });
                    let cyc_has_q = (cyc_start..end).any(|i| ob.state_q[node_at(i)][seq[i]]);
                    let cyc_has_p = (cyc_start..end).any(|i| ob.state_p[node_at(i)][seq[i]]);
                    if (stem_pending || cyc_has_p) && !cyc_has_q {
                        return false;
                    }
                }
                TeLiveKind::WeakFair => {
                    let all_en = (cyc_start..end).all(|i| ob.state_p[node_at(i)][seq[i]]);
                    let any_tk = (cyc_start..end).any(|i| {
                        let next_i = if i + 1 < end { i + 1 } else { cyc_start };
                        ob.edge_p[node_at(i)][edge_at(i)][seq[i] * d + seq[next_i]]
                    });
                    if all_en && !any_tk {
                        return false;
                    }
                }
                TeLiveKind::StrongFair => {
                    let any_en = (cyc_start..end).any(|i| ob.state_p[node_at(i)][seq[i]]);
                    let any_tk = (cyc_start..end).any(|i| {
                        let next_i = if i + 1 < end { i + 1 } else { cyc_start };
                        ob.edge_p[node_at(i)][edge_at(i)][seq[i] * d + seq[next_i]]
                    });
                    if any_en && !any_tk {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn dfs_cycle(
        cstep: usize,
        lasso: &ViolatingLasso,
        tables: &WitnessTables,
        live: &TeLivenessTables,
        seq: &mut Vec<usize>,
        cyc_base: usize,
    ) -> bool {
        let d = tables.domain_len;
        let cyc_len = lasso.cycle.len();
        let pos = cstep % cyc_len;
        let cur_u = lasso.cycle[pos];
        let ei = lasso.cycle_edges[pos];
        let next_pos = (pos + 1) % cyc_len;
        let next_u = lasso.cycle[next_pos];
        let prev_v = *seq.last().expect("non-empty seq");
        for val in 0..d {
            if !tables.state_ok[next_u][val] || !tables.edge_ok[cur_u][ei][prev_v * d + val] {
                continue;
            }
            if next_pos == 0 {
                for start in (cyc_base..seq.len()).step_by(cyc_len) {
                    if seq[start] == val && check_periodic_run(lasso, tables, live, seq, start) {
                        return true;
                    }
                }
            }
            if seq.len() >= cyc_base + cyc_len * d * 2 {
                continue;
            }
            seq.push(val);
            let ok = dfs_cycle(cstep + 1, lasso, tables, live, seq, cyc_base);
            seq.pop();
            if ok {
                return true;
            }
        }
        false
    }

    dfs_stem(0, lasso, tables, live, &mut seq)
}

#[test]
fn randomized_lasso_witness_matches_bruteforce_all_six_kinds() {
    let mut rng = Rng(0x4E4E_2026_1234_5678);
    let kinds = [
        TeLiveKind::Eventually,
        TeLiveKind::AlwaysEventually,
        TeLiveKind::EventuallyAlways,
        TeLiveKind::LeadsTo,
        TeLiveKind::WeakFair,
        TeLiveKind::StrongFair,
    ];
    for case in 0..160 {
        let kind = kinds[case % kinds.len()];
        let is_action = matches!(
            kind,
            TeLiveKind::Eventually | TeLiveKind::AlwaysEventually | TeLiveKind::EventuallyAlways
        ) && rng.bool();
        let n = 2 + rng.range(2);
        let d = 2;
        let edges: Vec<Vec<usize>> = (0..n).map(|u| vec![(u + 1) % n]).collect();
        let graph = WitnessGraph {
            node_fps: (0..n).map(|i| i as u64).collect(),
            inits: vec![0],
            edges: edges.clone(),
        };
        let init_ok = vec![(0..d).map(|_| rng.bool()).collect(); n];
        let state_ok = (0..n)
            .map(|_| (0..d).map(|_| rng.bool()).collect())
            .collect();
        let edge_ok = (0..n)
            .map(|_| vec![(0..d * d).map(|_| rng.bool()).collect()])
            .collect();
        let tables = WitnessTables {
            domain_len: d,
            init_ok,
            state_ok,
            edge_ok,
        };
        let state_p = (0..n)
            .map(|_| (0..d).map(|_| rng.bool()).collect())
            .collect();
        let state_q = (0..n)
            .map(|_| (0..d).map(|_| rng.bool()).collect())
            .collect();
        let edge_p = (0..n)
            .map(|_| vec![(0..d * d).map(|_| rng.bool()).collect()])
            .collect();
        let live = TeLivenessTables {
            obligations: vec![TeLiveTable {
                kind,
                is_action,
                state_p,
                state_q,
                edge_p,
            }],
        };
        let lasso = ViolatingLasso {
            stem: vec![0],
            stem_edges: Vec::new(),
            cycle: (0..n).collect(),
            cycle_edges: vec![0; n],
        };
        let got = lasso_has_liveness_witness(&lasso, &graph, &tables, &live).expect("check");
        let want = brute_lasso_exists(&lasso, &tables, &live);
        assert_eq!(
            got, want,
            "mismatch on case {case} kind={kind:?} is_action={is_action}"
        );
    }
}

#[test]
fn cegis_verifies_history_dependent_toggling_liveness() {
    let graph = WitnessGraph {
        node_fps: vec![0],
        inits: vec![0],
        edges: vec![vec![0]],
    };
    let tables = WitnessTables {
        domain_len: 2,
        init_ok: vec![vec![true, false]],
        state_ok: vec![vec![true, true]],
        edge_ok: vec![vec![vec![false, true, true, false]]],
    };
    let live = TeLivenessTables {
        obligations: vec![TeLiveTable {
            kind: TeLiveKind::AlwaysEventually,
            is_action: false,
            state_p: vec![vec![false, true]],
            state_q: Vec::new(),
            edge_p: Vec::new(),
        }],
    };
    let outcome =
        solve_liveness_witness_problem(&CdclOracle, &graph, &tables, &live).expect("solve");
    assert_eq!(outcome, LivenessWitnessOutcome::HistoryVerified);

    let bad_live = TeLivenessTables {
        obligations: vec![TeLiveTable {
            kind: TeLiveKind::EventuallyAlways,
            is_action: false,
            state_p: vec![vec![false, true]],
            state_q: Vec::new(),
            edge_p: Vec::new(),
        }],
    };
    let refuted =
        solve_liveness_witness_problem(&CdclOracle, &graph, &tables, &bad_live).expect("solve");
    assert!(matches!(refuted, LivenessWitnessOutcome::Refuted { .. }));
}

#[test]
fn static_mapping_synthesizes_always_eventually_and_leads_to() {
    let graph = WitnessGraph {
        node_fps: vec![0, 1],
        inits: vec![0],
        edges: vec![vec![0, 1], vec![0]],
    };
    let tables = WitnessTables {
        domain_len: 2,
        init_ok: vec![vec![true, true], vec![true, true]],
        state_ok: vec![vec![true, true], vec![true, true]],
        edge_ok: vec![
            vec![vec![true, false, false, true], vec![true, true, true, true]],
            vec![vec![true, true, true, true]],
        ],
    };
    let live = TeLivenessTables {
        obligations: vec![TeLiveTable {
            kind: TeLiveKind::LeadsTo,
            is_action: false,
            state_p: vec![vec![true, false], vec![false, false]],
            state_q: vec![vec![false, true], vec![false, true]],
            edge_p: Vec::new(),
        }],
    };
    let outcome =
        solve_liveness_witness_problem(&CdclOracle, &graph, &tables, &live).expect("solve");
    assert_eq!(outcome, LivenessWitnessOutcome::MappingVerified(vec![1, 1]));
    let mapping = match outcome {
        LivenessWitnessOutcome::MappingVerified(m) => m,
        _ => unreachable!(),
    };
    assert!(check_mapping_liveness(&graph, &tables, &live, &mapping).is_none());
}

#[test]
fn safety_violation_with_liveness_returns_refuted_not_err() {
    let graph = WitnessGraph {
        node_fps: vec![0, 1],
        inits: vec![0],
        edges: vec![vec![0, 1], vec![1]],
    };
    let tables = WitnessTables {
        domain_len: 2,
        init_ok: vec![vec![true, false], vec![true, true]],
        state_ok: vec![vec![true, true], vec![false, false]],
        edge_ok: vec![
            vec![vec![true, false, false, true], vec![true, true, true, true]],
            vec![vec![true, true, true, true]],
        ],
    };
    let live = TeLivenessTables {
        obligations: vec![TeLiveTable {
            kind: TeLiveKind::AlwaysEventually,
            is_action: false,
            state_p: vec![vec![true, true], vec![true, true]],
            state_q: Vec::new(),
            edge_p: Vec::new(),
        }],
    };
    let outcome =
        solve_liveness_witness_problem(&CdclOracle, &graph, &tables, &live).expect("solve");
    assert!(matches!(outcome, LivenessWitnessOutcome::Refuted { .. }));
}
