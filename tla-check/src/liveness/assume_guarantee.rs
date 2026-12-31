use std::collections::{HashMap, VecDeque};

use super::assume_guarantee_fair::good_nodes_with_mc;
use super::compact_bits::BitVec;
use super::compact_graph::CompactBehaviorGraph;
use super::live_check::Counterexample;
use super::solution::OrderOfSolution;
use super::while_plus::{
    build_counterexample, check_while_plus_graph, compute_visited_from, CompiledSafetyProp,
    SafetyProp, WhilePlusObligation,
};

pub struct ComponentContract<'a> {
    pub name: &'a str,
    pub graph: &'a CompactBehaviorGraph,
    pub env: &'a SafetyProp,
    pub guarantee: &'a SafetyProp,
}

pub struct DischargeSpec<'a> {
    pub interface_graph: &'a CompactBehaviorGraph,
    pub global_env: &'a SafetyProp,
    pub global_guarantee: &'a SafetyProp,
    pub liveness_depends_on: &'a [(usize, usize)],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModularVerdict {
    Proved {
        components_checked: usize,
        total_local_states: usize,
    },
    CircularLivenessRejected {
        cycle: Vec<usize>,
    },
    ComponentFailed {
        index: usize,
        name: String,
        counterexample: Counterexample,
    },
    DischargeFailed {
        target: String,
        counterexample: Counterexample,
    },
    FormulaRejected {
        target: String,
    },
}

pub(super) struct HypProduct {
    pub(super) node_state: Vec<usize>,
    pub(super) node_target: Vec<u64>,
    pub(super) node_parent: Vec<Option<usize>>,
    pub(super) init: Vec<usize>,
    pub(super) link_offsets: Vec<usize>,
    pub(super) link_targets: Vec<usize>,
    pub(super) link_edges: Vec<usize>,
}

fn build_hyp_product(
    ob: &WhilePlusObligation,
    hyp: &CompiledSafetyProp,
    graph: &CompactBehaviorGraph,
    guarded_inits: &[u32],
) -> HypProduct {
    let state_bits = graph.state_checks(ob.branch);
    let action_bits = graph.action_checks(ob.branch);
    let mut seeds = Vec::new();
    if ob.always_suffix {
        let reach = compute_visited_from(graph, guarded_inits);
        for (state, &ok) in reach.iter().enumerate() {
            if ok && ob.suffix_guards.iter().all(|&g| state_bits.bit(state, g)) {
                seeds.push(state);
            }
        }
    } else {
        for &init in guarded_inits {
            seeds.push(init as usize);
        }
    }
    let mut node_state = Vec::new();
    let mut node_hyp = Vec::new();
    let mut node_target = Vec::new();
    let mut node_parent = Vec::new();
    let mut init = Vec::new();
    let mut link_offsets = vec![0usize];
    let mut link_targets = Vec::new();
    let mut link_edges = Vec::new();
    let mut index: HashMap<(usize, u64, u64), usize> = HashMap::new();
    for seed in seeds {
        let hmask = hyp.eval_init(|a| state_bits.bit(seed, a));
        if !hyp.root_ok(hmask) {
            continue;
        }
        let tmask = ob.prop.eval_init(|a| state_bits.bit(seed, a));
        let key = (seed, hmask, tmask);
        if let Some(&existing) = index.get(&key) {
            if !init.contains(&existing) {
                init.push(existing);
            }
            continue;
        }
        let id = node_state.len();
        node_state.push(seed);
        node_hyp.push(hmask);
        node_target.push(tmask);
        node_parent.push(None);
        index.insert(key, id);
        init.push(id);
    }
    let mut cursor = 0usize;
    while cursor < node_state.len() {
        let node = cursor;
        cursor += 1;
        let state = node_state[node];
        let hmask = node_hyp[node];
        let tmask = node_target[node];
        let (edge_start, edge_len) = graph.edge_range(state);
        for offset in 0..edge_len {
            let edge_idx = edge_start + offset;
            let target = graph.edge_target(edge_idx);
            let next_h = hyp.eval_step(
                hmask,
                |a| state_bits.bit(target, a),
                |a| action_bits.bit(edge_idx, a),
            );
            if !hyp.root_ok(next_h) {
                continue;
            }
            let next_t = ob.prop.eval_step(
                tmask,
                |a| state_bits.bit(target, a),
                |a| action_bits.bit(edge_idx, a),
            );
            let key = (target, next_h, next_t);
            let dst = if let Some(&existing) = index.get(&key) {
                existing
            } else {
                let id = node_state.len();
                node_state.push(target);
                node_hyp.push(next_h);
                node_target.push(next_t);
                node_parent.push(Some(node));
                index.insert(key, id);
                id
            };
            link_targets.push(dst);
            link_edges.push(edge_idx);
        }
        link_offsets.push(link_targets.len());
    }
    HypProduct {
        node_state,
        node_target,
        node_parent,
        init,
        link_offsets,
        link_targets,
        link_edges,
    }
}

fn good_nodes_infinite(prod: &HypProduct, fair_mask: Option<&[bool]>) -> Vec<bool> {
    let count = prod.node_state.len();
    let mut good = vec![false; count];
    if count == 0 {
        return good;
    }
    let mut index = vec![u32::MAX; count];
    let mut low = vec![0u32; count];
    let mut on_stack = BitVec::new_zeroed(count);
    let mut stack = Vec::new();
    let mut comp = Vec::new();
    let mut frames: Vec<(usize, usize)> = Vec::new();
    let mut discovered = 0u32;
    for root in 0..count {
        if index[root] != u32::MAX || fair_mask.is_some_and(|fm| !fm[prod.node_state[root]]) {
            continue;
        }
        index[root] = discovered;
        low[root] = discovered;
        discovered += 1;
        on_stack.set(root);
        stack.push(root);
        frames.push((root, 0));
        while let Some(&(node, visited)) = frames.last() {
            let start = prod.link_offsets[node];
            let len = prod.link_offsets[node + 1] - start;
            if visited < len {
                frames.last_mut().expect("frame").1 += 1;
                let target = prod.link_targets[start + visited];
                if fair_mask.is_some_and(|fm| !fm[prod.node_state[target]]) {
                    continue;
                }
                if index[target] == u32::MAX {
                    index[target] = discovered;
                    low[target] = discovered;
                    discovered += 1;
                    on_stack.set(target);
                    stack.push(target);
                    frames.push((target, 0));
                } else if on_stack.get(target) {
                    low[node] = low[node].min(index[target]);
                }
                continue;
            }
            frames.pop();
            if low[node] == index[node] {
                comp.clear();
                loop {
                    let m = stack.pop().expect("stack");
                    on_stack.clear(m);
                    comp.push(m);
                    if m == node {
                        break;
                    }
                }
                let non_trivial = comp.len() >= 2
                    || (prod.link_offsets[node]..prod.link_offsets[node + 1])
                        .any(|i| prod.link_targets[i] == node);
                if non_trivial {
                    for &m in &comp {
                        good[m] = true;
                    }
                }
            }
            if let Some(&(parent, _)) = frames.last() {
                low[parent] = low[parent].min(low[node]);
            }
        }
    }
    propagate_back(prod, &mut good, fair_mask);
    good
}

fn propagate_back(prod: &HypProduct, good: &mut [bool], fair_mask: Option<&[bool]>) {
    let count = prod.node_state.len();
    let mut rev = vec![Vec::new(); count];
    for src in 0..count {
        if fair_mask.is_some_and(|fm| !fm[prod.node_state[src]]) {
            continue;
        }
        for &dst in &prod.link_targets[prod.link_offsets[src]..prod.link_offsets[src + 1]] {
            rev[dst].push(src);
        }
    }
    let mut queue = VecDeque::new();
    for (node, &ok) in good.iter().enumerate() {
        if ok {
            queue.push_back(node);
        }
    }
    while let Some(node) = queue.pop_front() {
        for &prev in &rev[node] {
            if !good[prev] {
                good[prev] = true;
                queue.push_back(prev);
            }
        }
    }
}

pub(super) fn check_hypothesis_obligation(
    ob: &WhilePlusObligation,
    graph: &CompactBehaviorGraph,
    fair_reachable: Option<&[bool]>,
    mc_ctx: Option<(&[OrderOfSolution], &CompactBehaviorGraph)>,
    parents_ref: &[Option<u32>],
    guarded_inits: &[u32],
) -> Option<Counterexample> {
    let hyp = ob.hypothesis.as_ref()?;
    let prod = build_hyp_product(ob, hyp, graph, guarded_inits);
    let good = match mc_ctx {
        Some((mc_sols, mc_graph)) => {
            good_nodes_with_mc(&prod, graph, mc_sols, mc_graph, ob.always_suffix)
        }
        None => good_nodes_infinite(&prod, fair_reachable),
    };
    let bad =
        (0..prod.node_state.len()).find(|&n| !ob.prop.root_ok(prod.node_target[n]) && good[n])?;
    let entries: Vec<(usize, Option<usize>)> = prod
        .node_state
        .iter()
        .copied()
        .zip(prod.node_parent.iter().copied())
        .collect();
    Some(build_counterexample(
        ob.branch,
        prod.node_state[bad],
        &entries,
        bad,
        ob.always_suffix,
        parents_ref,
        graph,
    ))
}

fn find_cycle(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let mut adj = vec![Vec::new(); n];
    for &(from, to) in edges {
        if from < n && to < n {
            adj[from].push(to);
        }
    }
    let mut color = vec![0u8; n];
    let mut stack = Vec::new();
    for start in 0..n {
        if color[start] != 0 {
            continue;
        }
        if let Some(cycle) = dfs_cycle(start, &adj, &mut color, &mut stack) {
            return Some(cycle);
        }
    }
    None
}

fn dfs_cycle(
    node: usize,
    adj: &[Vec<usize>],
    color: &mut [u8],
    stack: &mut Vec<usize>,
) -> Option<Vec<usize>> {
    color[node] = 1;
    stack.push(node);
    for &next in &adj[node] {
        if color[next] == 1 {
            let pos = stack.iter().position(|&x| x == next).unwrap_or(0);
            let mut cycle = stack[pos..].to_vec();
            cycle.push(next);
            return Some(cycle);
        }
        if color[next] == 0 {
            if let Some(cycle) = dfs_cycle(next, adj, color, stack) {
                return Some(cycle);
            }
        }
    }
    stack.pop();
    color[node] = 2;
    None
}

pub fn verify_modular_assume_guarantee(
    components: &[ComponentContract<'_>],
    discharge: &DischargeSpec<'_>,
) -> ModularVerdict {
    if let Some(cycle) = find_cycle(components.len(), discharge.liveness_depends_on) {
        return ModularVerdict::CircularLivenessRejected { cycle };
    }
    let mut total_local_states = 0usize;
    for (idx, comp) in components.iter().enumerate() {
        total_local_states += comp.graph.node_count();
        let prop =
            SafetyProp::WhilePlus(Box::new(comp.env.clone()), Box::new(comp.guarantee.clone()));
        let Some(compiled) = CompiledSafetyProp::compile(&prop) else {
            return ModularVerdict::FormulaRejected {
                target: comp.name.to_string(),
            };
        };
        let ob = WhilePlusObligation {
            branch: 0,
            prop: compiled,
            hypothesis: None,
            init_guards: Vec::new(),
            suffix_guards: Vec::new(),
            always_suffix: false,
        };
        if let Some(cex) = check_while_plus_graph(&[ob], comp.graph, None) {
            return ModularVerdict::ComponentFailed {
                index: idx,
                name: comp.name.to_string(),
                counterexample: cex,
            };
        }
    }
    let mut hyp_items = vec![discharge.global_env.clone()];
    for comp in components {
        hyp_items.push(comp.guarantee.clone());
    }
    let Some(hyp_compiled) = CompiledSafetyProp::compile(&SafetyProp::Conj(hyp_items)) else {
        return ModularVerdict::FormulaRejected {
            target: "discharge_hypothesis".to_string(),
        };
    };
    let inits = discharge.interface_graph.init_nodes();
    let parents = vec![None; discharge.interface_graph.node_count()];
    for comp in components {
        let Some(target) = CompiledSafetyProp::compile(comp.env) else {
            return ModularVerdict::FormulaRejected {
                target: comp.name.to_string(),
            };
        };
        let ob = WhilePlusObligation {
            branch: 0,
            prop: target,
            hypothesis: Some(hyp_compiled.clone()),
            init_guards: Vec::new(),
            suffix_guards: Vec::new(),
            always_suffix: false,
        };
        if let Some(cex) =
            check_hypothesis_obligation(&ob, discharge.interface_graph, None, None, &parents, inits)
        {
            return ModularVerdict::DischargeFailed {
                target: comp.name.to_string(),
                counterexample: cex,
            };
        }
    }
    let Some(target) = CompiledSafetyProp::compile(discharge.global_guarantee) else {
        return ModularVerdict::FormulaRejected {
            target: "global_guarantee".to_string(),
        };
    };
    let ob = WhilePlusObligation {
        branch: 0,
        prop: target,
        hypothesis: Some(hyp_compiled),
        init_guards: Vec::new(),
        suffix_guards: Vec::new(),
        always_suffix: false,
    };
    if let Some(cex) =
        check_hypothesis_obligation(&ob, discharge.interface_graph, None, None, &parents, inits)
    {
        return ModularVerdict::DischargeFailed {
            target: "global_guarantee".to_string(),
            counterexample: cex,
        };
    }
    ModularVerdict::Proved {
        components_checked: components.len(),
        total_local_states,
    }
}
