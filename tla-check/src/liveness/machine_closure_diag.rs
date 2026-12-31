use std::collections::HashMap;

use super::bt_graph::{CheckBits, CheckMask};
use super::compact_bits::BitVec;
use super::compact_graph::{CompactBehaviorGraph, CompactStep};
use super::compact_view::{DirectBehaviorView, ProductView};
use super::machine_closure::{
    check_machine_closure, MachineClosureResult, MachineClosureViolation,
};
use super::machine_closure_product::ExactTableauProduct;
use super::machine_closure_scc::compute_solution_good_nodes;
use super::pem::ActionClassifyMode;
use super::solution::{process_tagged_liveness_with_mode, OrderOfSolution};
use super::tb_graph::TBGraph;
use super::LiveExpr;

const MAX_DIAG_PARTS: usize = 32;
const MAX_LABEL_CHARS: usize = 60;
const MAX_SUMMARY_LABELS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CausalClosureKind {
    NoOutgoingCycle,
    SyntacticContradiction,
    IndividualUnsatisfiable,
    ConflictingAssumptions,
    Indeterminate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CausalClosureDiagnosis {
    pub kind: CausalClosureKind,
    pub individual_failures: Vec<String>,
    pub minimal_core: Vec<String>,
    pub complete: bool,
}

impl CausalClosureDiagnosis {
    pub fn summary_text(&self) -> String {
        let kind_str = match self.kind {
            CausalClosureKind::NoOutgoingCycle => "no_outgoing_cycle",
            CausalClosureKind::SyntacticContradiction => "syntactic_contradiction",
            CausalClosureKind::IndividualUnsatisfiable => "individual_unsatisfiable",
            CausalClosureKind::ConflictingAssumptions => "conflicting_assumptions",
            CausalClosureKind::Indeterminate => "indeterminate",
        };
        if self.minimal_core.is_empty() {
            return kind_str.to_string();
        }
        let labels: Vec<String> = self
            .minimal_core
            .iter()
            .take(MAX_SUMMARY_LABELS)
            .map(|s| sanitize_label(s))
            .collect();
        let joined = labels.join(", ");
        if self.minimal_core.len() > MAX_SUMMARY_LABELS {
            format!(
                "{kind_str} [{joined}, +{} more]",
                self.minimal_core.len() - MAX_SUMMARY_LABELS
            )
        } else {
            format!("{kind_str} [{joined}]")
        }
    }
}

fn empty_diag(kind: CausalClosureKind, complete: bool) -> CausalClosureDiagnosis {
    CausalClosureDiagnosis {
        kind,
        individual_failures: Vec::new(),
        minimal_core: Vec::new(),
        complete,
    }
}

fn sanitize_label(raw: &str) -> String {
    let mut out = String::new();
    let mut last_space = false;
    for ch in raw.chars() {
        let mapped = if ch.is_control() { ' ' } else { ch };
        if mapped == ' ' {
            if !out.is_empty() && !last_space {
                out.push(' ');
                last_space = true;
            }
        } else {
            out.push(mapped);
            last_space = false;
        }
        if out.chars().count() >= MAX_LABEL_CHARS {
            break;
        }
    }
    let trimmed = out.trim();
    if trimmed.is_empty() {
        "<unnamed>".to_string()
    } else {
        trimmed.to_string()
    }
}

pub(crate) fn check_and_diagnose(
    solutions: &[OrderOfSolution],
    behavior: &CompactBehaviorGraph,
    diag_ctx: Option<(&[(String, LiveExpr)], ActionClassifyMode)>,
) -> MachineClosureResult {
    let mut res = check_machine_closure(solutions, behavior);
    if let (MachineClosureResult::Violated(ref mut violation), Some((parts, mode))) =
        (&mut res, diag_ctx)
    {
        violation.diagnosis = Some(diagnose_machine_closure(
            parts, mode, solutions, behavior, violation,
        ));
    }
    res
}

pub fn diagnose_machine_closure(
    parts: &[(String, LiveExpr)],
    mode: ActionClassifyMode,
    full_solutions: &[OrderOfSolution],
    behavior: &CompactBehaviorGraph,
    violation: &MachineClosureViolation,
) -> CausalClosureDiagnosis {
    if !has_reachable_cycle(behavior, violation.dead_state) {
        return empty_diag(CausalClosureKind::NoOutgoingCycle, true);
    }
    if parts.is_empty() || parts.len() > MAX_DIAG_PARTS {
        return empty_diag(CausalClosureKind::Indeterminate, false);
    }
    let Some(witness) = reconstruct_witness_states(behavior, &violation.witness_path) else {
        return empty_diag(CausalClosureKind::Indeterminate, false);
    };
    let mut complete = true;
    let mut individual_failures = Vec::new();
    let mut first_syntactic = false;
    for (idx, (label, _)) in parts.iter().enumerate() {
        match subset_sat(&[idx], parts, mode, full_solutions, behavior, &witness) {
            Some((false, syntactic)) => {
                if individual_failures.is_empty() {
                    first_syntactic = syntactic;
                }
                individual_failures.push(label.clone());
            }
            Some((true, _)) => {}
            None => complete = false,
        }
    }
    if !individual_failures.is_empty() {
        let kind = if first_syntactic {
            CausalClosureKind::SyntacticContradiction
        } else {
            CausalClosureKind::IndividualUnsatisfiable
        };
        let core = vec![individual_failures[0].clone()];
        return CausalClosureDiagnosis {
            kind,
            individual_failures,
            minimal_core: core,
            complete,
        };
    }
    if parts.len() < 2 || !complete {
        return empty_diag(CausalClosureKind::Indeterminate, false);
    }
    let all_idx: Vec<usize> = (0..parts.len()).collect();
    if !matches!(
        subset_sat(&all_idx, parts, mode, full_solutions, behavior, &witness),
        Some((false, _))
    ) {
        return empty_diag(CausalClosureKind::Indeterminate, false);
    }
    let mut core = all_idx;
    for candidate in 0..parts.len() {
        if core.len() <= 1 {
            break;
        }
        let trial: Vec<usize> = core.iter().copied().filter(|&x| x != candidate).collect();
        match subset_sat(&trial, parts, mode, full_solutions, behavior, &witness) {
            Some((false, _)) => core = trial,
            Some((true, _)) => {}
            None => complete = false,
        }
    }
    CausalClosureDiagnosis {
        kind: CausalClosureKind::ConflictingAssumptions,
        individual_failures,
        minimal_core: core.into_iter().map(|i| parts[i].0.clone()).collect(),
        complete,
    }
}

fn has_reachable_cycle(behavior: &CompactBehaviorGraph, start: usize) -> bool {
    let count = behavior.node_count();
    if start >= count {
        return false;
    }
    let mut index = vec![u32::MAX; count];
    let mut low = vec![0u32; count];
    let mut on_stack = BitVec::new_zeroed(count);
    let mut stack: Vec<u32> = Vec::new();
    let mut frames: Vec<(u32, u32)> = Vec::new();
    let mut discovered = 0u32;
    index[start] = discovered;
    low[start] = discovered;
    discovered += 1;
    on_stack.set(start);
    stack.push(start as u32);
    frames.push((start as u32, 0));
    while let Some(&(node_u32, visited_u32)) = frames.last() {
        let node = node_u32 as usize;
        let visited = visited_u32 as usize;
        let (edge_start, edge_len) = behavior.edge_range(node);
        if visited < edge_len {
            frames.last_mut().expect("frame").1 += 1;
            let target = behavior.edge_target(edge_start + visited);
            if target == node {
                return true;
            }
            if index[target] == u32::MAX {
                index[target] = discovered;
                low[target] = discovered;
                discovered += 1;
                on_stack.set(target);
                stack.push(target as u32);
                frames.push((target as u32, 0));
            } else if on_stack.get(target) {
                low[node] = low[node].min(index[target]);
            }
            continue;
        }
        frames.pop();
        if low[node] == index[node] {
            let mut size = 0usize;
            loop {
                let member = stack.pop().expect("stack") as usize;
                on_stack.clear(member);
                size += 1;
                if member == node {
                    break;
                }
            }
            if size >= 2 {
                return true;
            }
        }
        if let Some(&(parent_u32, _)) = frames.last() {
            let parent = parent_u32 as usize;
            low[parent] = low[parent].min(low[node]);
        }
    }
    false
}

fn reconstruct_witness_states(behavior: &CompactBehaviorGraph, path: &[u64]) -> Option<Vec<usize>> {
    let first_fp = *path.first()?;
    let mut cur = behavior
        .init_nodes()
        .iter()
        .copied()
        .map(|n| n as usize)
        .find(|&n| behavior.node_fp(n) == first_fp)?;
    let mut states = Vec::with_capacity(path.len());
    states.push(cur);
    for &fp in &path[1..] {
        cur = behavior
            .edge_targets_slice(cur)
            .iter()
            .copied()
            .map(|n| n as usize)
            .find(|&n| behavior.node_fp(n) == fp)?;
        states.push(cur);
    }
    Some(states)
}

fn map_leaf(
    leaf: &LiveExpr,
    solutions: &[OrderOfSolution],
    is_action: bool,
) -> Option<(usize, usize)> {
    solutions.iter().enumerate().find_map(|(sol_idx, sol)| {
        let bin = if is_action {
            sol.check_action()
        } else {
            sol.state_bin()
        };
        bin.iter().position(|c| c == leaf).map(|b| (sol_idx, b))
    })
}

fn compile_state_masks(tableau: &TBGraph, state_bin: &[LiveExpr]) -> Vec<(CheckMask, CheckMask)> {
    (0..tableau.len())
        .map(|idx| {
            let (mut pos, mut neg) = (Vec::new(), Vec::new());
            for pred in tableau.get_node(idx).state_preds() {
                match pred {
                    LiveExpr::State(..) | LiveExpr::StateEnabled(..) => {
                        if let Some(bit) = state_bin.iter().position(|c| c == pred) {
                            pos.push(bit);
                        }
                    }
                    LiveExpr::Neg(body) => {
                        if let Some(bit) = state_bin.iter().position(|c| c == body.as_ref()) {
                            neg.push(bit);
                        }
                    }
                    _ => {}
                }
            }
            (CheckMask::from_indices(&pos), CheckMask::from_indices(&neg))
        })
        .collect()
}

fn build_projected(
    sub_sols: &[OrderOfSolution],
    state_maps: &[Vec<(usize, usize)>],
    action_maps: &[Vec<(usize, usize)>],
    behavior: &CompactBehaviorGraph,
) -> CompactBehaviorGraph {
    let count = behavior.node_count();
    let state_bits: Vec<Vec<CheckBits>> = (0..count)
        .map(|node| {
            state_maps
                .iter()
                .map(|smap| {
                    let mut bits = CheckBits::empty();
                    for (dst, &(src_sol, src_bit)) in smap.iter().enumerate() {
                        if behavior.state_checks(src_sol).bit(node, src_bit) {
                            bits.set(dst);
                        }
                    }
                    bits
                })
                .collect()
        })
        .collect();
    let masks: Vec<Option<Vec<(CheckMask, CheckMask)>>> = sub_sols
        .iter()
        .map(|s| s.tableau().map(|t| compile_state_masks(t, s.state_bin())))
        .collect();
    let consistent: Vec<Vec<CheckBits>> = (0..count)
        .map(|node| {
            masks
                .iter()
                .enumerate()
                .map(|(sol_idx, maybe)| {
                    let mut cbits = CheckBits::empty();
                    if let Some(ms) = maybe {
                        let sbits = &state_bits[node][sol_idx];
                        for (tidx, (pos, neg)) in ms.iter().enumerate() {
                            if pos.passes(sbits) && neg.passes_none(sbits) {
                                cbits.set(tidx);
                            }
                        }
                    }
                    cbits
                })
                .collect()
        })
        .collect();
    let mut proj = CompactBehaviorGraph::from_solutions(sub_sols, false);
    for &init_u32 in behavior.init_nodes() {
        let orig = init_u32 as usize;
        proj.add_init(behavior.node_fp(orig), &state_bits[orig]);
    }
    for (orig, sbits) in state_bits.into_iter().enumerate().take(count) {
        let (edge_start, edge_len) = behavior.edge_range(orig);
        let mut target_fps = Vec::with_capacity(edge_len);
        let mut actions = vec![Vec::with_capacity(edge_len); sub_sols.len()];
        let mut cons = vec![Vec::with_capacity(edge_len); sub_sols.len()];
        for offset in 0..edge_len {
            let edge_idx = edge_start + offset;
            let target = behavior.edge_target(edge_idx);
            target_fps.push(behavior.node_fp(target));
            for (sol_idx, amap) in action_maps.iter().enumerate() {
                let mut abits = CheckBits::empty();
                for (dst, &(src_sol, src_bit)) in amap.iter().enumerate() {
                    if behavior.action_checks(src_sol).bit(edge_idx, src_bit) {
                        abits.set(dst);
                    }
                }
                actions[sol_idx].push(abits);
                cons[sol_idx].push(consistent[target][sol_idx].clone());
            }
        }
        proj.record_step(CompactStep {
            current_fp: behavior.node_fp(orig),
            state_bits: &sbits,
            target_fps: &target_fps,
            per_solution_actions: &actions,
            per_solution_consistent: &cons,
            generation: &[],
            has_dup_fp: false,
        });
    }
    proj
}

fn subset_sat(
    indices: &[usize],
    parts: &[(String, LiveExpr)],
    mode: ActionClassifyMode,
    full_solutions: &[OrderOfSolution],
    behavior: &CompactBehaviorGraph,
    witness_states: &[usize],
) -> Option<(bool, bool)> {
    let mut items: Vec<LiveExpr> = indices.iter().map(|&i| parts[i].1.clone()).collect();
    let conj = if items.len() == 1 {
        items.pop().expect("single")
    } else {
        LiveExpr::Conj(items)
    };
    let sub_sols = process_tagged_liveness_with_mode(&conj, mode).ok()?;
    if sub_sols.is_empty() {
        return Some((false, true));
    }
    if behavior.per_edge_tableau() && sub_sols.iter().any(OrderOfSolution::has_tableau) {
        return None;
    }
    let mut state_maps = Vec::with_capacity(sub_sols.len());
    let mut action_maps = Vec::with_capacity(sub_sols.len());
    for sub in &sub_sols {
        let smap = sub
            .state_bin()
            .iter()
            .map(|l| map_leaf(l, full_solutions, false))
            .collect::<Option<Vec<_>>>()?;
        let amap = sub
            .check_action()
            .iter()
            .map(|l| map_leaf(l, full_solutions, true))
            .collect::<Option<Vec<_>>>()?;
        state_maps.push(smap);
        action_maps.push(amap);
    }
    let proj = build_projected(&sub_sols, &state_maps, &action_maps, behavior);
    let fp_to_proj: HashMap<u64, usize> = (0..proj.node_count())
        .map(|idx| (proj.node_fp(idx), idx))
        .collect();
    let proj_witness: Vec<usize> = witness_states
        .iter()
        .map(|&orig| fp_to_proj.get(&behavior.node_fp(orig)).copied())
        .collect::<Option<Vec<_>>>()?;
    let proj_dead = *proj_witness.last()?;
    for (sol_idx, sub) in sub_sols.iter().enumerate() {
        if let Some(tableau) = sub.tableau() {
            let product = ExactTableauProduct::build(
                &proj,
                sol_idx,
                tableau,
                sub.state_bin(),
                sub.check_action(),
            );
            let good_prod = compute_solution_good_nodes(&product, sub);
            let mut active: Vec<usize> = product
                .init_nodes()
                .iter()
                .copied()
                .map(|n| n as usize)
                .filter(|&n| product.node_state(n) == proj_witness[0])
                .collect();
            for &next_state in &proj_witness[1..] {
                let mut next_active = Vec::new();
                for &prod_node in &active {
                    for pos in 0..product.link_count(prod_node) {
                        let target = product.link_target(prod_node, pos);
                        if product.node_state(target) == next_state
                            && !next_active.contains(&target)
                        {
                            next_active.push(target);
                        }
                    }
                }
                active = next_active;
                if active.is_empty() {
                    break;
                }
            }
            if active.iter().any(|&node| good_prod[node]) {
                return Some((true, false));
            }
        } else {
            let view = DirectBehaviorView::new(&proj, sol_idx);
            if compute_solution_good_nodes(&view, sub)[proj_dead] {
                return Some((true, false));
            }
        }
    }
    Some((false, false))
}
