use std::collections::HashMap;

use crate::liveness::be_graph::BEGraph;
use crate::liveness::tb_graph::{TBGraph, TBGraphNode};
use crate::liveness::LiveExpr;

use super::bits::{CheckBits, CheckMask};
use super::index::ProductIndex;
use super::{BTGraph, BtLink, BtNode};

struct TableauMasks {
    positive: CheckMask,
    negative: CheckMask,
}

impl TableauMasks {
    fn compile(tableau: &TBGraph, state_bin: &[LiveExpr]) -> Vec<TableauMasks> {
        let mut out = Vec::with_capacity(tableau.len());
        for index in 0..tableau.len() {
            let mut pos = Vec::new();
            let mut neg = Vec::new();
            for predicate in tableau.get_node(index).state_preds() {
                match predicate {
                    LiveExpr::State(..) | LiveExpr::StateEnabled(..) => {
                        pos.push(bin_index(state_bin, predicate));
                    }
                    LiveExpr::Neg(body) => {
                        neg.push(bin_index(state_bin, body));
                    }
                    _ => unreachable!(),
                }
            }
            out.push(TableauMasks {
                positive: CheckMask::from_indices(&pos),
                negative: CheckMask::from_indices(&neg),
            });
        }
        out
    }

    #[inline]
    fn matches(&self, bits: &CheckBits) -> bool {
        self.positive.passes(bits) && self.negative.passes_none(bits)
    }
}

fn bin_index(state_bin: &[LiveExpr], leaf: &LiveExpr) -> usize {
    state_bin
        .iter()
        .position(|candidate| candidate == leaf)
        .expect("predicado fora do bin de estado da solução")
}

struct ProductBuilder<'a> {
    behavior: &'a BEGraph,
    tableau: &'a TBGraph,
    state_checks: Vec<CheckBits>,
    tableau_masks: Vec<TableauMasks>,
    behavior_index: HashMap<(u64, i32), usize>,
    nodes: Vec<BtNode>,
    index: ProductIndex,
    private: Vec<bool>,
    epoch: Vec<usize>,
    by_state: Vec<Vec<usize>>,
    pending: Vec<usize>,
    init: Vec<usize>,
}

impl<'a> ProductBuilder<'a> {
    fn new(behavior: &'a BEGraph, tableau: &'a TBGraph, state_bin: &'a [LiveExpr]) -> Self {
        let state_count = behavior.nodes().len();
        let mut behavior_index = HashMap::with_capacity(state_count);
        let mut state_checks = Vec::with_capacity(state_count);
        for (idx, node) in behavior.nodes().iter().enumerate() {
            behavior_index.insert((node.fp, node.tidx), idx);
            state_checks.push(CheckBits::from_bools(node.checks()));
        }
        let tableau_masks = TableauMasks::compile(tableau, state_bin);
        ProductBuilder {
            behavior,
            tableau,
            state_checks,
            tableau_masks,
            behavior_index,
            nodes: Vec::new(),
            index: ProductIndex::new(state_count, tableau.len()),
            private: Vec::new(),
            epoch: Vec::new(),
            by_state: vec![Vec::new(); state_count],
            pending: Vec::new(),
            init: Vec::new(),
        }
    }

    fn record(&mut self, state: usize, tableau_index: usize, epoch: usize, init: bool) -> usize {
        if let Some(existing) = self.index.get(state, tableau_index) {
            return existing;
        }
        let index = self.nodes.len();
        self.nodes.push(BtNode {
            state,
            tableau: tableau_index,
            checks: self.state_checks[state].clone(),
            links: Vec::new(),
        });
        self.index.insert(state, tableau_index, index);
        self.by_state[state].push(index);
        let is_private = !init && state <= epoch;
        self.private.push(is_private);
        self.epoch.push(epoch);
        if init {
            self.init.push(index);
        }
        if is_private {
            self.pending.push(index);
        }
        index
    }

    #[inline]
    fn behaviour_state(&self, fp: u64, tidx: i32) -> usize {
        *self
            .behavior_index
            .get(&(fp, tidx))
            .expect("link do comportamento aponta para um nó inexistente")
    }

    fn fill_private(&mut self, index: usize) {
        let behavior = self.behavior;
        let tableau = self.tableau;
        let state = self.nodes[index].state;
        let tableau_index = self.nodes[index].tableau;
        let epoch = self.epoch[index];
        let tableau_node = tableau.get_node(tableau_index);
        let next_count = tableau_node.next_size();
        let state_node = behavior.node(state);
        let state_fp = state_node.fp;
        let self_checks = state_node
            .successors()
            .iter()
            .rev()
            .find(|successor| successor.fp == state_fp)
            .map(|successor| CheckBits::from_bools(successor.checks()))
            .unwrap_or_default();
        let mut links: Vec<BtLink> = Vec::new();
        for next_pos in 0..next_count {
            let next = tableau_node.next_at(next_pos);
            if !self.tableau_masks[next].matches(&self.state_checks[state]) {
                continue;
            }
            let target = self.record(state, next, epoch, false);
            if !links.iter().any(|link| link.target == target) {
                links.push(BtLink {
                    target,
                    checks: self_checks.clone(),
                });
            }
        }
        let successors = state_node.successors();
        for &position in state_node.generation_order() {
            let successor = &successors[position];
            let next_state = self.behaviour_state(successor.fp, successor.tidx);
            let mut edge_bits: Option<CheckBits> = None;
            for next_pos in 0..next_count {
                let next = tableau_node.next_at(next_pos);
                if !successor.consistent(next) {
                    continue;
                }
                let target = self.record(next_state, next, epoch, false);
                if !links.iter().any(|link| link.target == target) {
                    let checks = edge_bits
                        .get_or_insert_with(|| CheckBits::from_bools(successor.checks()))
                        .clone();
                    links.push(BtLink { target, checks });
                }
            }
        }
        self.nodes[index].links = links;
    }

    fn expand(&mut self, state: usize, epoch: usize) {
        let behavior = self.behavior;
        let tableau = self.tableau;
        let existing_len = self.by_state[state].len();
        let successors = behavior.node(state).successors();
        for pos in 0..existing_len {
            let index = self.by_state[state][pos];
            let tableau_index = self.nodes[index].tableau;
            let tableau_node = tableau.get_node(tableau_index);
            let next_count = tableau_node.next_size();
            for successor in successors {
                let next_state = self.behaviour_state(successor.fp, successor.tidx);
                for next in 0..next_count {
                    let next_tableau = tableau_node.next_at(next);
                    if successor.consistent(next_tableau) {
                        self.record(next_state, next_tableau, epoch, false);
                    }
                }
            }
        }
        while let Some(index) = self.pending.pop() {
            self.fill_private(index);
        }
    }

    fn finish(mut self) -> BTGraph {
        for index in 0..self.nodes.len() {
            let state = self.nodes[index].state;
            self.nodes[index].checks = self.state_checks[state].clone();
            if self.private[index] {
                continue;
            }
            self.nodes[index].links = self.public_links(index);
        }
        BTGraph {
            nodes: self.nodes,
            index: self.index,
            init: self.init,
        }
    }

    fn public_links(&self, index: usize) -> Vec<BtLink> {
        let state = self.nodes[index].state;
        let tableau_index = self.nodes[index].tableau;
        let tableau_node = self.tableau.get_node(tableau_index);
        let next_count = tableau_node.next_size();
        let mut links: Vec<BtLink> = Vec::new();
        for successor in self.behavior.node(state).successors() {
            let next_state = self.behaviour_state(successor.fp, successor.tidx);
            let mut edge_bits: Option<CheckBits> = None;
            for next in 0..next_count {
                let next_tableau = tableau_node.next_at(next);
                if !successor.consistent(next_tableau) {
                    continue;
                }
                let Some(target) = self.index.get(next_state, next_tableau) else {
                    continue;
                };
                if next_state < state && links.iter().any(|link| link.target == target) {
                    continue;
                }
                let checks = edge_bits
                    .get_or_insert_with(|| CheckBits::from_bools(successor.checks()))
                    .clone();
                links.push(BtLink { target, checks });
            }
        }
        links
    }
}

pub fn product(behavior: &BEGraph, tableau: &TBGraph, state_bin: &[LiveExpr]) -> BTGraph {
    let mut builder = ProductBuilder::new(behavior, tableau, state_bin);
    for initial in 0..behavior.init_size() {
        let state = behavior.init_node(initial);
        for tableau_index in 0..tableau.get_init_cnt() {
            if builder.tableau_masks[tableau_index].matches(&builder.state_checks[state]) {
                builder.record(state, tableau_index, 0, true);
            }
        }
    }
    for state in 0..behavior.nodes().len() {
        builder.expand(state, state);
    }
    builder.finish()
}

pub fn from_behavior(behavior: &BEGraph) -> BTGraph {
    let state_count = behavior.nodes().len();
    let mut index = HashMap::with_capacity(state_count);
    for (state, node) in behavior.nodes().iter().enumerate() {
        index.insert((node.fp, node.tidx), state);
    }
    let mut nodes: Vec<BtNode> = behavior
        .nodes()
        .iter()
        .enumerate()
        .map(|(state, node)| BtNode {
            state,
            tableau: 0,
            checks: CheckBits::from_bools(node.checks()),
            links: Vec::new(),
        })
        .collect();
    for (state, node) in nodes.iter_mut().enumerate() {
        for successor in behavior.node(state).successors() {
            let target = index
                .get(&(successor.fp, successor.tidx))
                .copied()
                .expect("link do comportamento aponta para um nó inexistente");
            if target < state && node.links.iter().any(|link| link.target == target) {
                continue;
            }
            node.links.push(BtLink {
                target,
                checks: CheckBits::from_bools(successor.checks()),
            });
        }
    }
    BTGraph {
        nodes,
        index: ProductIndex::identity(state_count),
        init: (0..behavior.init_size())
            .map(|initial| behavior.init_node(initial))
            .collect(),
    }
}

pub fn is_consistent_with(checks: &[bool], node: &TBGraphNode, state_bin: &[LiveExpr]) -> bool {
    node.state_preds().iter().all(|predicate| match predicate {
        LiveExpr::State(..) | LiveExpr::StateEnabled(..) => {
            let idx = bin_index(state_bin, predicate);
            checks.get(idx).copied().unwrap_or(false)
        }
        LiveExpr::Neg(body) => {
            let idx = bin_index(state_bin, body);
            !checks.get(idx).copied().unwrap_or(false)
        }
        _ => unreachable!("predicado de estado com forma inesperada"),
    })
}
