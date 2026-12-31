use tla_check::liveness::bt_graph::CheckBits;
use tla_check::liveness::compact_graph::{CompactBehaviorGraph, CompactStep};
use tla_check::liveness::solution::OrderOfSolution;
use tla_check::liveness::while_plus::{
    check_while_plus_graph_with_mc, CompiledSafetyProp, SafetyProp, WhilePlusObligation,
};
use tla_check::liveness::{
    process_liveness_with_mode, verify_modular_assume_guarantee, ActionClassifyMode,
    ComponentContract, DischargeSpec, LiveExpr, ModularVerdict,
};
use tla_eval::context::Context;
use tla_sema::graph::Nid;

fn state_atom(id: u32) -> LiveExpr {
    LiveExpr::State(Nid(id), Context::empty(), id, None)
}

fn build_graph(state_preds: &[u8], adj: &[Vec<usize>], inits: &[usize]) -> CompactBehaviorGraph {
    let sol = OrderOfSolution::from_bins(
        vec![state_atom(1), state_atom(2), state_atom(3), state_atom(4)],
        Vec::new(),
    );
    let mut g = CompactBehaviorGraph::from_solutions(&[sol], false);
    for &init in inits {
        let mut bits = CheckBits::empty();
        for bit in 0..4 {
            if ((state_preds[init] >> bit) & 1) != 0 {
                bits.set(bit);
            }
        }
        g.add_init((init + 1) as u64, &[bits]);
    }
    for (s, nexts) in adj.iter().enumerate() {
        let mut bits = CheckBits::empty();
        for bit in 0..4 {
            if ((state_preds[s] >> bit) & 1) != 0 {
                bits.set(bit);
            }
        }
        let target_fps: Vec<u64> = nexts.iter().map(|&t| (t + 1) as u64).collect();
        let actions: Vec<CheckBits> = vec![CheckBits::empty(); nexts.len()];
        g.record_step(CompactStep {
            current_fp: (s + 1) as u64,
            state_bits: &[bits],
            target_fps: &target_fps,
            per_solution_actions: &[actions],
            per_solution_consistent: &[Vec::new()],
            generation: &[],
            has_dup_fp: false,
        });
    }
    g
}

fn oracle_prefix(prop: &SafetyProp, states: &[usize], preds: &[u8]) -> bool {
    if states.is_empty() {
        return true;
    }
    match prop {
        SafetyProp::True => true,
        SafetyProp::False => false,
        SafetyProp::Init(a) => ((preds[states[0]] >> a) & 1) != 0,
        SafetyProp::InitNot(a) => ((preds[states[0]] >> a) & 1) == 0,
        SafetyProp::AlwaysState(a) => states.iter().all(|&s| ((preds[s] >> a) & 1) != 0),
        SafetyProp::AlwaysStateNot(a) => states.iter().all(|&s| ((preds[s] >> a) & 1) == 0),
        SafetyProp::AlwaysAction(_) | SafetyProp::AlwaysActionNot(_) => true,
        SafetyProp::Conj(xs) => xs.iter().all(|x| oracle_prefix(x, states, preds)),
        SafetyProp::Disj(xs) => xs.iter().any(|x| oracle_prefix(x, states, preds)),
        SafetyProp::WhilePlus(e, s) => (0..states.len()).all(|n| {
            !oracle_prefix(e, &states[..n], preds) || oracle_prefix(s, &states[..=n], preds)
        }),
    }
}

fn oracle_monolithic_holds(
    preds: &[u8],
    adj: &[Vec<usize>],
    inits: &[usize],
    global_env: &SafetyProp,
    global_guarantee: &SafetyProp,
    depth: usize,
) -> bool {
    fn dfs(
        cur: usize,
        path: &mut Vec<usize>,
        preds: &[u8],
        adj: &[Vec<usize>],
        env: &SafetyProp,
        gua: &SafetyProp,
        depth: usize,
    ) -> bool {
        if oracle_prefix(env, path, preds) && !oracle_prefix(gua, path, preds) {
            return false;
        }
        if path.len() >= depth {
            return true;
        }
        for &nxt in &adj[cur] {
            path.push(nxt);
            if !dfs(nxt, path, preds, adj, env, gua, depth) {
                return false;
            }
            path.pop();
        }
        true
    }
    for &init in inits {
        let mut path = vec![init];
        if !dfs(
            init,
            &mut path,
            preds,
            adj,
            global_env,
            global_guarantee,
            depth,
        ) {
            return false;
        }
    }
    true
}

fn next_rng(s: &mut u64) -> u64 {
    *s = s
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *s
}

#[test]
fn circular_safety_ag_matches_monolithic_product_oracle() {
    let preds1 = vec![0b0111, 0b0111, 0b0010, 0b0000];
    let preds2 = vec![0b0111, 0b0111, 0b0001, 0b0000];
    let adj = vec![vec![1], vec![0, 2], vec![3], vec![3]];
    let g_comp1 = build_graph(&preds1, &adj, &[0]);
    let g_comp2 = build_graph(&preds2, &adj, &[0]);
    let g_iface = build_graph(&[0b0111, 0b0111], &[vec![1], vec![0]], &[0]);

    let e1 = SafetyProp::AlwaysState(0);
    let g1 = SafetyProp::AlwaysState(1);
    let e2 = SafetyProp::AlwaysState(1);
    let g2 = SafetyProp::AlwaysState(0);
    let safe = SafetyProp::AlwaysState(2);

    let verdict = verify_modular_assume_guarantee(
        &[
            ComponentContract {
                name: "C1",
                graph: &g_comp1,
                env: &e1,
                guarantee: &g1,
            },
            ComponentContract {
                name: "C2",
                graph: &g_comp2,
                env: &e2,
                guarantee: &g2,
            },
        ],
        &DischargeSpec {
            interface_graph: &g_iface,
            global_env: &SafetyProp::True,
            global_guarantee: &safe,
            liveness_depends_on: &[(0, 1)],
        },
    );
    assert!(matches!(
        verdict,
        ModularVerdict::Proved {
            components_checked: 2,
            ..
        }
    ));
    assert!(oracle_monolithic_holds(
        &[0b0111, 0b0111],
        &[vec![1], vec![0]],
        &[0],
        &SafetyProp::True,
        &safe,
        6
    ));
}

#[test]
fn circular_liveness_dependency_is_rejected() {
    let g = build_graph(&[0b11], &[vec![0]], &[0]);
    let verdict = verify_modular_assume_guarantee(
        &[
            ComponentContract {
                name: "C1",
                graph: &g,
                env: &SafetyProp::AlwaysState(0),
                guarantee: &SafetyProp::AlwaysState(1),
            },
            ComponentContract {
                name: "C2",
                graph: &g,
                env: &SafetyProp::AlwaysState(1),
                guarantee: &SafetyProp::AlwaysState(0),
            },
        ],
        &DischargeSpec {
            interface_graph: &g,
            global_env: &SafetyProp::True,
            global_guarantee: &SafetyProp::AlwaysState(0),
            liveness_depends_on: &[(0, 1), (1, 0)],
        },
    );
    assert!(matches!(
        verdict,
        ModularVerdict::CircularLivenessRejected { .. }
    ));
}

#[test]
fn randomized_ag_pairs_are_sound_against_monolithic_oracle() {
    let mut rng = 0x5EED_4B2A_u64;
    let e1 = SafetyProp::AlwaysState(0);
    let g1 = SafetyProp::AlwaysState(1);
    let e2 = SafetyProp::AlwaysState(1);
    let g2 = SafetyProp::AlwaysState(0);
    let safe = SafetyProp::AlwaysState(2);

    for _case in 0..45 {
        let n = 2 + (next_rng(&mut rng) % 3) as usize;
        let preds: Vec<u8> = (0..n).map(|_| (next_rng(&mut rng) & 0x7) as u8).collect();
        let adj: Vec<Vec<usize>> = (0..n)
            .map(|_| {
                let deg = 1 + (next_rng(&mut rng) % 2) as usize;
                (0..deg)
                    .map(|_| (next_rng(&mut rng) as usize) % n)
                    .collect()
            })
            .collect();
        let g = build_graph(&preds, &adj, &[0]);
        let verdict = verify_modular_assume_guarantee(
            &[
                ComponentContract {
                    name: "C1",
                    graph: &g,
                    env: &e1,
                    guarantee: &g1,
                },
                ComponentContract {
                    name: "C2",
                    graph: &g,
                    env: &e2,
                    guarantee: &g2,
                },
            ],
            &DischargeSpec {
                interface_graph: &g,
                global_env: &SafetyProp::True,
                global_guarantee: &safe,
                liveness_depends_on: &[],
            },
        );
        if matches!(verdict, ModularVerdict::Proved { .. }) {
            assert!(oracle_monolithic_holds(
                &preds,
                &adj,
                &[0],
                &SafetyProp::True,
                &safe,
                6
            ));
        }
    }
}

#[test]
fn hypothesis_obligation_checks_with_and_without_mc_fairness() {
    let preds = vec![0b011, 0b011, 0b001];
    let adj = vec![vec![1], vec![0, 2], vec![2]];
    let g = build_graph(&preds, &adj, &[0]);
    let hyp = CompiledSafetyProp::compile(&SafetyProp::AlwaysState(1)).expect("hyp");
    let target = CompiledSafetyProp::compile(&SafetyProp::AlwaysState(0)).expect("tgt");
    let ob = WhilePlusObligation {
        branch: 0,
        prop: target,
        hypothesis: Some(hyp),
        init_guards: vec![],
        suffix_guards: vec![],
        always_suffix: false,
    };
    assert!(check_while_plus_graph_with_mc(std::slice::from_ref(&ob), &g, None, None).is_none());

    let bad_preds = vec![0b011, 0b010];
    let bad_adj = vec![vec![1], vec![1]];
    let bad_g = build_graph(&bad_preds, &bad_adj, &[0]);
    assert!(
        check_while_plus_graph_with_mc(std::slice::from_ref(&ob), &bad_g, None, None).is_some()
    );

    let mc_expr = LiveExpr::All(Box::new(LiveExpr::Even(Box::new(state_atom(1)))));
    let mc_sols = process_liveness_with_mode(&mc_expr, ActionClassifyMode::ExtActionTableau)
        .expect("mc sols");
    let mut mc_g = CompactBehaviorGraph::from_solutions(&mc_sols, false);
    let mut b0 = CheckBits::empty();
    b0.set(0);
    mc_g.add_init(1, &[b0]);
    for (s, nexts) in bad_adj.iter().enumerate() {
        let mut b = CheckBits::empty();
        if (bad_preds[s] & 1) != 0 {
            b.set(0);
        }
        let tfps: Vec<u64> = nexts.iter().map(|&t| (t + 1) as u64).collect();
        let acts: Vec<CheckBits> = vec![CheckBits::empty(); nexts.len()];
        mc_g.record_step(CompactStep {
            current_fp: (s + 1) as u64,
            state_bits: &[b],
            target_fps: &tfps,
            per_solution_actions: &[acts],
            per_solution_consistent: &[Vec::new()],
            generation: &[],
            has_dup_fp: false,
        });
    }
    assert!(check_while_plus_graph_with_mc(&[ob], &bad_g, None, Some((&mc_sols, &mc_g))).is_none());
}
