use std::collections::{HashSet, VecDeque};

use super::bt_graph::CheckMask;
use super::compact_bits::BitVec;
use super::compact_check::is_counterexample_view;
use super::compact_graph::CompactBehaviorGraph;
use super::compact_product::{build_compact_from_behavior, build_compact_product};
use super::compact_view::{CompactProductView, DirectBehaviorView, ProductView};
use super::pem::PossibleErrorModel;
use super::solution::OrderOfSolution;
use super::tb_graph::TBGraph;
use super::LiveExpr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineClosureViolation {
    pub witness_path: Vec<u64>,
    pub dead_fp: u64,
    pub dead_state: usize,
    pub reachable_count: usize,
    pub fair_reachable_count: usize,
}

pub fn check_machine_closure(
    solutions: &[OrderOfSolution],
    behavior: &CompactBehaviorGraph,
) -> Option<MachineClosureViolation> {
    if behavior.init_nodes().is_empty() {
        return None;
    }
    if solutions.is_empty() {
        let reachable_count = count_reachable(behavior);
        let init = behavior.init_nodes()[0] as usize;
        let init_fp = behavior.node_fp(init);
        return Some(MachineClosureViolation {
            witness_path: vec![init_fp],
            dead_fp: init_fp,
            dead_state: init,
            reachable_count,
            fair_reachable_count: 0,
        });
    }
    assert_eq!(
        behavior.branches_len(),
        solutions.len(),
        "behavior graph branch count must match solutions length"
    );
    let mut fair_reachable = vec![false; behavior.node_count()];
    for (sol_idx, solution) in solutions.iter().enumerate() {
        if let Some(tableau) = solution.tableau() {
            let product = build_compact_product(behavior, sol_idx, tableau, solution.state_bin());
            let view = CompactProductView::new(behavior, sol_idx, &product);
            mark_solution_fair_reachable(behavior, solution, &view, &mut fair_reachable);
        } else if behavior.has_dup_edges() {
            let product = build_compact_from_behavior(behavior, sol_idx);
            let view = CompactProductView::new(behavior, sol_idx, &product);
            mark_solution_fair_reachable(behavior, solution, &view, &mut fair_reachable);
        } else {
            let view = DirectBehaviorView::new(behavior, sol_idx);
            mark_solution_fair_reachable(behavior, solution, &view, &mut fair_reachable);
        }
    }
    find_shortest_dead_witness(behavior, &fair_reachable)
}

fn mark_solution_fair_reachable<V: ProductView>(
    behavior: &CompactBehaviorGraph,
    solution: &OrderOfSolution,
    view: &V,
    fair_reachable: &mut [bool],
) {
    let tableau = solution.tableau();
    let use_subset_tracking = tableau.is_some_and(|tb| !tb.is_empty() && tb.len() <= 64);
    for pem in solution.pems() {
        let good_prod = compute_good_product_nodes(view, pem, tableau, solution.promises());
        if use_subset_tracking {
            mark_tableau_fair_reachable(behavior, view, &good_prod, fair_reachable);
        } else {
            for (node, &is_good) in good_prod.iter().enumerate() {
                if is_good {
                    fair_reachable[view.node_state(node)] = true;
                }
            }
        }
    }
}

fn compute_good_product_nodes<V: ProductView>(
    view: &V,
    pem: &PossibleErrorModel,
    tableau: Option<&TBGraph>,
    promises: &[LiveExpr],
) -> Vec<bool> {
    let count = view.node_count();
    assert!(count < u32::MAX as usize, "compact product node overflow");
    let reachable = compute_reachable_product(view);
    let ea_mask = CheckMask::from_indices(&pem.ea_action);
    let ae_state_mask = CheckMask::from_indices(&pem.ae_state);
    let ae_action_mask = CheckMask::from_indices(&pem.ae_action);
    let has_ae_state = !pem.ae_state.is_empty();
    let has_ae_action = !pem.ae_action.is_empty();

    let mut good_prod = vec![false; count];
    let mut index = vec![u32::MAX; count];
    let mut low = vec![0u32; count];
    let mut on_stack = BitVec::new_zeroed(count);
    let mut component_stack: Vec<u32> = Vec::new();
    let mut component: Vec<usize> = Vec::new();
    let mut members: Option<BitVec> = None;
    let mut frames: Vec<(u32, u32)> = Vec::new();
    let mut discovered = 0u32;

    for root in 0..count {
        if !reachable.get(root) || index[root] != u32::MAX {
            continue;
        }
        index[root] = discovered;
        low[root] = discovered;
        discovered += 1;
        on_stack.set(root);
        component_stack.push(root as u32);
        frames.push((root as u32, 0));

        while let Some(&(node_u32, visited_u32)) = frames.last() {
            let node = node_u32 as usize;
            let visited = visited_u32 as usize;
            let link_len = view.link_count(node);
            if visited < link_len {
                frames.last_mut().expect("dfs frame").1 += 1;
                let pos = link_len - 1 - visited;
                let target = view.link_target(node, pos);
                if !reachable.get(target) || !view.link_passes_mask(node, pos, &ea_mask) {
                    continue;
                }
                let target_index = index[target];
                if target_index == u32::MAX {
                    index[target] = discovered;
                    low[target] = discovered;
                    discovered += 1;
                    on_stack.set(target);
                    component_stack.push(target as u32);
                    frames.push((target as u32, 0));
                } else if on_stack.get(target) {
                    low[node] = low[node].min(target_index);
                }
                continue;
            }
            frames.pop();
            if low[node] == index[node] {
                component.clear();
                loop {
                    let member = component_stack.pop().expect("component stack") as usize;
                    on_stack.clear(member);
                    component.push(member);
                    if member == node {
                        break;
                    }
                }
                if is_counterexample_view(
                    tableau,
                    view,
                    &component,
                    &ea_mask,
                    &ae_state_mask,
                    &ae_action_mask,
                    has_ae_state,
                    has_ae_action,
                    promises,
                    &mut members,
                ) {
                    for &member in &component {
                        good_prod[member] = true;
                    }
                }
            }
            if let Some(&(parent_u32, _)) = frames.last() {
                let parent = parent_u32 as usize;
                low[parent] = low[parent].min(low[node]);
            }
        }
    }

    propagate_backward(view, &reachable, &mut good_prod);
    good_prod
}

fn compute_reachable_product<V: ProductView>(view: &V) -> BitVec {
    let count = view.node_count();
    let mut reachable = BitVec::new_zeroed(count);
    let mut queue = VecDeque::new();
    for &init in view.init_nodes() {
        let idx = init as usize;
        if !reachable.get(idx) {
            reachable.set(idx);
            queue.push_back(idx);
        }
    }
    while let Some(node) = queue.pop_front() {
        for pos in 0..view.link_count(node) {
            let target = view.link_target(node, pos);
            if !reachable.get(target) {
                reachable.set(target);
                queue.push_back(target);
            }
        }
    }
    reachable
}

fn propagate_backward<V: ProductView>(view: &V, reachable: &BitVec, good_prod: &mut [bool]) {
    let count = view.node_count();
    let mut in_deg = vec![0usize; count];
    for node in 0..count {
        if !reachable.get(node) {
            continue;
        }
        for pos in 0..view.link_count(node) {
            let target = view.link_target(node, pos);
            if reachable.get(target) {
                in_deg[target] += 1;
            }
        }
    }
    let mut offsets = vec![0usize; count + 1];
    for node in 0..count {
        offsets[node + 1] = offsets[node] + in_deg[node];
    }
    let mut cursor = offsets[..count].to_vec();
    let mut rev_targets = vec![0u32; offsets[count]];
    for node in 0..count {
        if !reachable.get(node) {
            continue;
        }
        for pos in 0..view.link_count(node) {
            let target = view.link_target(node, pos);
            if reachable.get(target) {
                rev_targets[cursor[target]] = node as u32;
                cursor[target] += 1;
            }
        }
    }
    let mut queue = VecDeque::new();
    for (node, &is_good) in good_prod.iter().enumerate() {
        if is_good && reachable.get(node) {
            queue.push_back(node);
        }
    }
    while let Some(node) = queue.pop_front() {
        for &prev_u32 in &rev_targets[offsets[node]..offsets[node + 1]] {
            let prev = prev_u32 as usize;
            if !good_prod[prev] {
                good_prod[prev] = true;
                queue.push_back(prev);
            }
        }
    }
}

fn mark_tableau_fair_reachable<V: ProductView>(
    behavior: &CompactBehaviorGraph,
    view: &V,
    good_prod: &[bool],
    fair_reachable: &mut [bool],
) {
    let state_count = behavior.node_count();
    let mut state_prod_nodes: Vec<Vec<usize>> = vec![Vec::new(); state_count];
    let mut good_tab_mask = vec![0u64; state_count];
    for (node, &is_good) in good_prod.iter().enumerate().take(view.node_count()) {
        let state = view.node_state(node);
        state_prod_nodes[state].push(node);
        if is_good {
            good_tab_mask[state] |= 1u64 << view.node_tableau(node);
        }
    }
    let mut init_mask = vec![0u64; state_count];
    for &node_u32 in view.init_nodes() {
        let node = node_u32 as usize;
        init_mask[view.node_state(node)] |= 1u64 << view.node_tableau(node);
    }

    let mut has_good_prefix = vec![false; state_count];
    let mut has_dead_prefix = vec![false; state_count];
    let mut visited: HashSet<(usize, u64)> = HashSet::new();
    let mut queue: VecDeque<(usize, u64)> = VecDeque::new();
    let mut seen_init = BitVec::new_zeroed(state_count);

    for &init_u32 in behavior.init_nodes() {
        let state = init_u32 as usize;
        if seen_init.get(state) {
            continue;
        }
        seen_init.set(state);
        let closed = close_same_state(view, &state_prod_nodes[state], state, init_mask[state]);
        if visited.insert((state, closed)) {
            queue.push_back((state, closed));
        }
    }

    let mut next_seen_gen = vec![0u32; state_count];
    let mut gen = 0u32;
    let mut unique_next: Vec<usize> = Vec::new();

    while let Some((state, mask)) = queue.pop_front() {
        if (mask & good_tab_mask[state]) != 0 {
            has_good_prefix[state] = true;
        } else {
            has_dead_prefix[state] = true;
        }
        gen = gen.wrapping_add(1);
        if gen == 0 {
            next_seen_gen.fill(0);
            gen = 1;
        }
        unique_next.clear();
        for &target_u32 in behavior.edge_targets_slice(state) {
            let target = target_u32 as usize;
            if next_seen_gen[target] != gen {
                next_seen_gen[target] = gen;
                unique_next.push(target);
            }
        }
        for &next_state in &unique_next {
            let mut raw_next_mask = 0u64;
            for &node in &state_prod_nodes[state] {
                if ((mask >> view.node_tableau(node)) & 1) == 0 {
                    continue;
                }
                for pos in 0..view.link_count(node) {
                    let target = view.link_target(node, pos);
                    if view.node_state(target) == next_state {
                        raw_next_mask |= 1u64 << view.node_tableau(target);
                    }
                }
            }
            let closed_next = close_same_state(
                view,
                &state_prod_nodes[next_state],
                next_state,
                raw_next_mask,
            );
            if visited.insert((next_state, closed_next)) {
                queue.push_back((next_state, closed_next));
            }
        }
    }

    for state in 0..state_count {
        if has_good_prefix[state] && !has_dead_prefix[state] {
            fair_reachable[state] = true;
        }
    }
}

fn close_same_state<V: ProductView>(
    view: &V,
    state_nodes: &[usize],
    state: usize,
    mut mask: u64,
) -> u64 {
    if mask == 0 {
        return 0;
    }
    loop {
        let prev = mask;
        for &node in state_nodes {
            if ((mask >> view.node_tableau(node)) & 1) == 0 {
                continue;
            }
            for pos in 0..view.link_count(node) {
                let target = view.link_target(node, pos);
                if view.node_state(target) == state {
                    mask |= 1u64 << view.node_tableau(target);
                }
            }
        }
        if mask == prev {
            return mask;
        }
    }
}

fn count_reachable(behavior: &CompactBehaviorGraph) -> usize {
    let count = behavior.node_count();
    let mut seen = BitVec::new_zeroed(count);
    let mut queue = VecDeque::new();
    let mut reachable_count = 0usize;
    for &init_u32 in behavior.init_nodes() {
        let init = init_u32 as usize;
        if !seen.get(init) {
            seen.set(init);
            queue.push_back(init);
            reachable_count += 1;
        }
    }
    while let Some(state) = queue.pop_front() {
        for &target_u32 in behavior.edge_targets_slice(state) {
            let target = target_u32 as usize;
            if !seen.get(target) {
                seen.set(target);
                queue.push_back(target);
                reachable_count += 1;
            }
        }
    }
    reachable_count
}

fn find_shortest_dead_witness(
    behavior: &CompactBehaviorGraph,
    fair_reachable: &[bool],
) -> Option<MachineClosureViolation> {
    let count = behavior.node_count();
    let mut seen = BitVec::new_zeroed(count);
    let mut parent = vec![u32::MAX; count];
    let mut queue = VecDeque::new();
    let mut reachable_count = 0usize;
    let mut fair_reachable_count = 0usize;
    let mut first_dead: Option<usize> = None;

    for &init_u32 in behavior.init_nodes() {
        let init = init_u32 as usize;
        if !seen.get(init) {
            seen.set(init);
            queue.push_back(init);
            reachable_count += 1;
            if fair_reachable[init] {
                fair_reachable_count += 1;
            } else if first_dead.is_none() {
                first_dead = Some(init);
            }
        }
    }
    while let Some(state) = queue.pop_front() {
        for &target_u32 in behavior.edge_targets_slice(state) {
            let target = target_u32 as usize;
            if !seen.get(target) {
                seen.set(target);
                parent[target] = state as u32;
                queue.push_back(target);
                reachable_count += 1;
                if fair_reachable[target] {
                    fair_reachable_count += 1;
                } else if first_dead.is_none() {
                    first_dead = Some(target);
                }
            }
        }
    }
    let dead_state = first_dead?;
    let mut witness_path = Vec::new();
    let mut cur = dead_state;
    loop {
        witness_path.push(behavior.node_fp(cur));
        if parent[cur] == u32::MAX {
            break;
        }
        cur = parent[cur] as usize;
    }
    witness_path.reverse();
    Some(MachineClosureViolation {
        witness_path,
        dead_fp: behavior.node_fp(dead_state),
        dead_state,
        reachable_count,
        fair_reachable_count,
    })
}
