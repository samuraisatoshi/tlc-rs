use tla_check::liveness::bt_graph::CheckBits;
use tla_check::liveness::compact_graph::{CompactBehaviorGraph, CompactStep};
use tla_check::liveness::machine_closure::{check_machine_closure, MachineClosureResult};
use tla_check::liveness::machine_closure_diag::{diagnose_machine_closure, CausalClosureKind};
use tla_check::liveness::solution::process_tagged_liveness_with_mode;
use tla_check::liveness::{ActionClassifyMode, LiveExpr, OrderOfSolution};
use tla_eval::context::Context;
use tla_sema::graph::Nid;

fn state_leaf(id: u32) -> LiveExpr {
    LiveExpr::State(Nid(id), Context::empty(), 0, None)
}

fn action_leaf(id: u32) -> LiveExpr {
    LiveExpr::Action(Nid(id), Context::empty(), 0, None)
}

fn tag_parts(raw: Vec<(&str, LiveExpr)>) -> Vec<(String, LiveExpr)> {
    let mut next_tag = 1u32;
    raw.into_iter()
        .map(|(label, mut expr)| {
            expr.tag_expr(&mut next_tag);
            (label.to_string(), expr)
        })
        .collect()
}

fn bits_from_mask(mask: u64) -> CheckBits {
    let mut bits = CheckBits::empty();
    for b in 0..64 {
        if ((mask >> b) & 1) != 0 {
            bits.set(b);
        }
    }
    bits
}

fn eval_state_expr(expr: &LiveExpr, state_mask: u64) -> bool {
    match expr {
        LiveExpr::State(nid, _, _, _) => ((state_mask >> (nid.0 - 1)) & 1) != 0,
        LiveExpr::Neg(inner) => !eval_state_expr(inner, state_mask),
        _ => false,
    }
}

fn eval_action_expr(expr: &LiveExpr, edge_mask: u64) -> bool {
    match expr {
        LiveExpr::Action(nid, _, _, _) => ((edge_mask >> (nid.0 - 10)) & 1) != 0,
        LiveExpr::Neg(inner) => !eval_action_expr(inner, edge_mask),
        _ => false,
    }
}

fn compile_graph(
    solutions: &[OrderOfSolution],
    state_masks: &[u64],
    edges: &[Vec<(usize, u64)>],
    inits: &[usize],
) -> CompactBehaviorGraph {
    let mut graph = CompactBehaviorGraph::from_solutions(solutions, false);
    let node_bits: Vec<Vec<CheckBits>> = state_masks
        .iter()
        .map(|&sm| {
            solutions
                .iter()
                .map(|sol| {
                    let mut b = CheckBits::empty();
                    for (idx, leaf) in sol.state_bin().iter().enumerate() {
                        if eval_state_expr(leaf, sm) {
                            b.set(idx);
                        }
                    }
                    b
                })
                .collect()
        })
        .collect();
    let consistent: Vec<Vec<CheckBits>> = (0..state_masks.len())
        .map(|node| {
            solutions
                .iter()
                .enumerate()
                .map(|(si, sol)| {
                    let mut cb = CheckBits::empty();
                    if let Some(tb) = sol.tableau() {
                        for t in 0..tb.len() {
                            let ok = tb.get_node(t).state_preds().iter().all(|p| match p {
                                LiveExpr::State(..) => {
                                    let bit =
                                        sol.state_bin().iter().position(|c| c == p).expect("pos");
                                    node_bits[node][si].at(bit)
                                }
                                LiveExpr::Neg(body) => {
                                    let bit = sol
                                        .state_bin()
                                        .iter()
                                        .position(|c| c == body.as_ref())
                                        .expect("neg");
                                    !node_bits[node][si].at(bit)
                                }
                                _ => true,
                            });
                            if ok {
                                cb.set(t);
                            }
                        }
                    }
                    cb
                })
                .collect()
        })
        .collect();
    for &init in inits {
        graph.add_init((init + 1) as u64, &node_bits[init]);
    }
    for (u, adj) in edges.iter().enumerate() {
        let mut target_fps = Vec::new();
        let mut actions = vec![Vec::new(); solutions.len()];
        let mut cons = vec![Vec::new(); solutions.len()];
        for &(v, em) in adj {
            target_fps.push((v + 1) as u64);
            for (si, sol) in solutions.iter().enumerate() {
                let mut ab = CheckBits::empty();
                for (idx, leaf) in sol.check_action().iter().enumerate() {
                    if eval_action_expr(leaf, em) {
                        ab.set(idx);
                    }
                }
                actions[si].push(ab);
                cons[si].push(consistent[v][si].clone());
            }
        }
        graph.record_step(CompactStep {
            current_fp: (u + 1) as u64,
            state_bits: &node_bits[u],
            target_fps: &target_fps,
            per_solution_actions: &actions,
            per_solution_consistent: &cons,
            generation: &[],
            has_dup_fp: false,
        });
    }
    graph
}

#[test]
fn diag_identifies_single_unsatisfiable_conjunct_among_three() {
    let parts = tag_parts(vec![
        (
            "OK_A",
            LiveExpr::All(Box::new(LiveExpr::Even(Box::new(state_leaf(1))))),
        ),
        (
            "BAD_B",
            LiveExpr::All(Box::new(LiveExpr::Even(Box::new(state_leaf(2))))),
        ),
        (
            "OK_C",
            LiveExpr::All(Box::new(LiveExpr::Even(Box::new(state_leaf(3))))),
        ),
    ]);
    let conj = LiveExpr::Conj(parts.iter().map(|(_, e)| e.clone()).collect());
    let sols = process_tagged_liveness_with_mode(&conj, ActionClassifyMode::ExtActionTableau)
        .expect("compile");
    let graph = compile_graph(&sols, &[0b101], &[vec![(0, 0)]], &[0]);
    let MachineClosureResult::Violated(v) = check_machine_closure(&sols, &graph) else {
        panic!("expected violation");
    };
    let diag = diagnose_machine_closure(
        &parts,
        ActionClassifyMode::ExtActionTableau,
        &sols,
        &graph,
        &v,
    );
    assert_eq!(diag.kind, CausalClosureKind::IndividualUnsatisfiable);
    assert_eq!(diag.individual_failures, vec!["BAD_B"]);
    assert_eq!(diag.minimal_core, vec!["BAD_B"]);
    assert!(diag.complete);
    assert!(diag.summary_text().contains("BAD_B"));
}

#[test]
fn diag_computes_minimal_conflicting_pair_mus_ignoring_third_closed_conjunct() {
    let parts = tag_parts(vec![
        (
            "ALWAYS_A",
            LiveExpr::Even(Box::new(LiveExpr::All(Box::new(action_leaf(10))))),
        ),
        (
            "ALWAYS_B",
            LiveExpr::Even(Box::new(LiveExpr::All(Box::new(action_leaf(11))))),
        ),
        (
            "IRRELEVANT_C",
            LiveExpr::All(Box::new(LiveExpr::Even(Box::new(action_leaf(12))))),
        ),
    ]);
    let conj = LiveExpr::Conj(parts.iter().map(|(_, e)| e.clone()).collect());
    let sols = process_tagged_liveness_with_mode(&conj, ActionClassifyMode::ExtActionTableau)
        .expect("compile");
    let graph = compile_graph(
        &sols,
        &[0, 0],
        &[vec![(0, 0b101), (1, 0b100)], vec![(1, 0b110)]],
        &[0],
    );
    let MachineClosureResult::Violated(v) = check_machine_closure(&sols, &graph) else {
        panic!("expected violation");
    };
    let diag = diagnose_machine_closure(
        &parts,
        ActionClassifyMode::ExtActionTableau,
        &sols,
        &graph,
        &v,
    );
    assert_eq!(diag.kind, CausalClosureKind::ConflictingAssumptions);
    assert!(diag.individual_failures.is_empty());
    assert_eq!(diag.minimal_core, vec!["ALWAYS_A", "ALWAYS_B"]);
    assert!(diag.complete);
}

#[test]
fn diag_reports_no_outgoing_cycle_on_deadlock() {
    let parts = tag_parts(vec![(
        "FAIR_A",
        LiveExpr::All(Box::new(LiveExpr::Even(Box::new(action_leaf(10))))),
    )]);
    let sols = process_tagged_liveness_with_mode(&parts[0].1, ActionClassifyMode::ExtActionTableau)
        .expect("compile");
    let graph = compile_graph(&sols, &[0, 0], &[vec![(1, 1)], vec![]], &[0]);
    let MachineClosureResult::Violated(v) = check_machine_closure(&sols, &graph) else {
        panic!("expected violation");
    };
    let diag = diagnose_machine_closure(
        &parts,
        ActionClassifyMode::ExtActionTableau,
        &sols,
        &graph,
        &v,
    );
    assert_eq!(diag.kind, CausalClosureKind::NoOutgoingCycle);
    assert!(diag.minimal_core.is_empty());
    assert!(diag.complete);
}

#[test]
fn diag_supports_1c_even_action_in_spec_assumptions() {
    let _ = bits_from_mask(0);

    let parts = tag_parts(vec![
        ("INIT_ACT", LiveExpr::Even(Box::new(action_leaf(10)))),
        (
            "OK_LOOP",
            LiveExpr::All(Box::new(LiveExpr::Even(Box::new(state_leaf(1))))),
        ),
    ]);
    let conj = LiveExpr::Conj(parts.iter().map(|(_, e)| e.clone()).collect());
    let sols = process_tagged_liveness_with_mode(&conj, ActionClassifyMode::ExtActionTableau)
        .expect("compile");
    let graph = compile_graph(&sols, &[1], &[vec![(0, 0)]], &[0]);
    let MachineClosureResult::Violated(v) = check_machine_closure(&sols, &graph) else {
        panic!("expected violation");
    };
    let diag = diagnose_machine_closure(
        &parts,
        ActionClassifyMode::ExtActionTableau,
        &sols,
        &graph,
        &v,
    );
    assert_eq!(diag.kind, CausalClosureKind::IndividualUnsatisfiable);
    assert_eq!(diag.minimal_core, vec!["INIT_ACT"]);
}
