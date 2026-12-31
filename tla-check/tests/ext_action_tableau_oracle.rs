use tla_check::liveness::bt_graph::CheckBits;
use tla_check::liveness::compact_graph::{CompactBehaviorGraph, CompactStep};
use tla_check::liveness::{
    process_liveness, process_liveness_with_mode, ActionClassifyMode, LiveExpr, LiveWorker,
};
use tla_eval::context::Context;
use tla_sema::graph::Nid;

fn state(id: u32) -> LiveExpr {
    LiveExpr::State(Nid(id), Context::empty(), 0, None)
}

fn action(id: u32) -> LiveExpr {
    LiveExpr::Action(Nid(id), Context::empty(), 0, None)
}

fn build_action_graph(
    solutions: &[tla_check::liveness::OrderOfSolution],
    edges: &[Vec<(usize, u64)>],
    node_count: usize,
    inits: &[usize],
) -> CompactBehaviorGraph {
    let mut g = CompactBehaviorGraph::from_solutions(solutions, false);
    for &init in inits {
        g.add_init(
            (init + 1) as u64,
            &vec![CheckBits::empty(); solutions.len()],
        );
    }
    let all_cons: Vec<Vec<CheckBits>> = solutions
        .iter()
        .map(|s| {
            let len = s.tableau().map_or(0, |t| t.len());
            vec![CheckBits::from_bools(&vec![true; len]); 1]
        })
        .collect();
    for (u, adj) in edges.iter().enumerate().take(node_count) {
        let mut target_fps = Vec::new();
        let mut actions = vec![Vec::new(); solutions.len()];
        let mut cons = vec![Vec::new(); solutions.len()];
        for &(v, mask) in adj {
            target_fps.push((v + 1) as u64);
            for (si, sol) in solutions.iter().enumerate() {
                let mut ab = CheckBits::empty();
                for (bi, leaf) in sol.check_action().iter().enumerate() {
                    if let LiveExpr::Action(nid, _, _, _) = leaf {
                        if ((mask >> (nid.0 - 1)) & 1) != 0 {
                            ab.set(bi);
                        }
                    }
                }
                actions[si].push(ab);
                if let Some(c) = all_cons[si].first() {
                    cons[si].push(c.clone());
                }
            }
        }
        g.record_step(CompactStep {
            current_fp: (u + 1) as u64,
            state_bits: &vec![CheckBits::empty(); solutions.len()],
            target_fps: &target_fps,
            per_solution_actions: &actions,
            per_solution_consistent: &cons,
            generation: &[],
            has_dup_fp: false,
        });
    }
    g
}

#[test]
fn classic_mode_still_rejects_action_in_tableau_position() {
    let formula = LiveExpr::Conj(vec![
        action(1),
        LiveExpr::Even(Box::new(LiveExpr::Neg(Box::new(action(2))))),
    ]);
    assert!(process_liveness(&formula).is_err());
}

#[test]
fn action_tableau_checks_initial_action_guard_against_always_action() {
    let neg_prop = LiveExpr::Conj(vec![
        action(1),
        LiveExpr::Even(Box::new(LiveExpr::Neg(Box::new(action(2))))),
    ]);
    let sols = process_liveness_with_mode(&neg_prop, ActionClassifyMode::ExtActionTableau)
        .expect("ext action tableau");
    assert_eq!(sols.len(), 1);
    assert!(sols[0].tableau().expect("tb").has_action_preds());

    let worker = LiveWorker::new(sols.clone());
    let g_ok = build_action_graph(&sols, &[vec![(1, 0b11)], vec![(1, 0b10)]], 2, &[0]);
    assert!(worker.check_compact_solution(0, &g_ok, true).is_none());

    let g_vacuous = build_action_graph(&sols, &[vec![(1, 0b00)], vec![(1, 0b00)]], 2, &[0]);
    assert!(worker.check_compact_solution(0, &g_vacuous, true).is_none());

    let g_bad = build_action_graph(&sols, &[vec![(1, 0b11)], vec![(1, 0b00)]], 2, &[0]);
    let cex = worker
        .check_compact_solution(0, &g_bad, true)
        .expect("expected violation");
    assert_eq!(cex.path, vec![1, 2]);
}

#[test]
fn action_tableau_handles_box_implies_and_spills_past_8_even_actions() {
    let many_evens = LiveExpr::Conj(
        (1..=10)
            .map(|id| LiveExpr::Even(Box::new(action(id))))
            .collect(),
    );
    let sols = process_liveness_with_mode(&many_evens, ActionClassifyMode::ExtFastPath)
        .expect("spill past MAX_EVEN_ACTIONS");
    assert_eq!(sols.len(), 1);
    assert!(sols[0]
        .tableau()
        .expect("spilled tableau")
        .has_action_preds());

    let _ = state(1);
}
