mod bits;
mod index;
mod product;
mod tarjan;
#[cfg(test)]
mod tests;

use std::collections::VecDeque;

use super::be_graph::BEGraph;
use super::pem::PossibleErrorModel;
use super::scc::{strongly_connected_components, Scc};
use super::tb_graph::TBGraph;
use super::LiveExpr;

use self::index::ProductIndex;

pub use self::bits::{CheckBits, CheckMask};
pub use self::product::{from_behavior, is_consistent_with, product};
pub use self::tarjan::is_counterexample;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BtLink {
    pub target: usize,
    pub checks: CheckBits,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BtNode {
    pub state: usize,
    pub tableau: usize,
    pub checks: CheckBits,
    pub links: Vec<BtLink>,
}

#[derive(Debug, Clone)]
pub struct BTGraph {
    nodes: Vec<BtNode>,
    index: ProductIndex,
    init: Vec<usize>,
}

impl BTGraph {
    pub fn node(&self, index: usize) -> &BtNode {
        &self.nodes[index]
    }

    pub fn nodes(&self) -> &[BtNode] {
        &self.nodes
    }

    pub fn init_nodes(&self) -> &[usize] {
        &self.init
    }

    pub fn node_index(&self, state: usize, tableau: usize) -> Option<usize> {
        self.index.get(state, tableau)
    }

    pub fn scc(&self) -> Scc {
        let successors = self
            .nodes
            .iter()
            .map(|node| {
                node.links
                    .iter()
                    .map(|link| link.target)
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        strongly_connected_components(&successors)
    }

    pub fn cycle_through(&self, component: &[usize], start: usize) -> Vec<usize> {
        let mut member = vec![false; self.nodes.len()];
        for &node in component {
            member[node] = true;
        }
        let mut parent = vec![usize::MAX; self.nodes.len()];
        let mut queue = VecDeque::new();
        for link in &self.nodes[start].links {
            if link.target == start {
                return vec![start, start];
            }
            if member[link.target] && parent[link.target] == usize::MAX {
                parent[link.target] = start;
                queue.push_back(link.target);
            }
        }
        while let Some(node) = queue.pop_front() {
            for link in &self.nodes[node].links {
                if !member[link.target] {
                    continue;
                }
                if link.target == start {
                    let mut path = vec![node];
                    let mut current = node;
                    while current != start {
                        current = parent[current];
                        path.push(current);
                    }
                    path.reverse();
                    path.push(start);
                    return path;
                }
                if parent[link.target] == usize::MAX {
                    parent[link.target] = node;
                    queue.push_back(link.target);
                }
            }
        }
        vec![start, start]
    }

    pub fn cycle_covering(
        &self,
        component: &[usize],
        start: usize,
        pem: &PossibleErrorModel,
        promises: &[LiveExpr],
        tableau: Option<&TBGraph>,
        behavior: &BEGraph,
    ) -> Vec<usize> {
        let mut member = vec![false; self.nodes.len()];
        for &node in component {
            member[node] = true;
        }
        let ea_mask = CheckMask::from_indices(&pem.ea_action);
        let passes = |link: &BtLink| ea_mask.passes(&link.checks);
        let mut required_nodes: Vec<usize> = Vec::new();
        for &check in &pem.ae_state {
            if let Some(&node) = component.iter().find(|&&node| {
                behavior
                    .node(self.nodes[node].state)
                    .checks()
                    .get(check)
                    .copied()
                    .unwrap_or(false)
            }) {
                required_nodes.push(node);
            }
        }
        if let Some(tableau) = tableau {
            for promise in promises {
                if let Some(&node) = component.iter().find(|&&node| {
                    tableau
                        .get_node(self.nodes[node].tableau)
                        .get_par()
                        .is_fulfilling(promise)
                }) {
                    required_nodes.push(node);
                }
            }
        }
        let mut required_edges: Vec<(usize, usize)> = Vec::new();
        for &check in &pem.ae_action {
            if let Some((source, target)) = component.iter().find_map(|&node| {
                self.nodes[node]
                    .links
                    .iter()
                    .find(|link| member[link.target] && passes(link) && link.checks.at(check))
                    .map(|link| (node, link.target))
            }) {
                required_edges.push((source, target));
            }
        }
        let mut path = vec![start];
        let mut current = start;
        for target in required_nodes {
            let hop = self.path_within(&member, current, target, &passes);
            extend_path(&mut path, &mut current, hop);
        }
        for (source, target) in required_edges {
            let hop = self.path_within(&member, current, source, &passes);
            extend_path(&mut path, &mut current, hop);
            path.push(target);
            current = target;
        }
        let hop = self.path_within(&member, current, start, &passes);
        extend_path(&mut path, &mut current, hop);
        if path.len() == 1 {
            return self.cycle_through(component, start);
        }
        path
    }

    pub fn prefix_to(&self, start: usize, behavior: &BEGraph) -> Vec<u64> {
        let fingerprint = |node: usize| behavior.node(self.nodes[node].state).fp;
        if self.init.contains(&start) {
            return vec![fingerprint(start)];
        }
        let mut parent = vec![usize::MAX; self.nodes.len()];
        let mut seen = vec![false; self.nodes.len()];
        let mut queue: VecDeque<usize> = VecDeque::new();
        for &initial in &self.init {
            if seen[initial] || self.nodes[initial].links.is_empty() {
                continue;
            }
            seen[initial] = true;
            queue.push_back(initial);
        }
        while let Some(node) = queue.pop_front() {
            for link in &self.nodes[node].links {
                let target = link.target;
                if target == start {
                    let mut path = vec![target];
                    let mut current = node;
                    loop {
                        path.push(current);
                        if parent[current] == usize::MAX {
                            break;
                        }
                        current = parent[current];
                    }
                    path.reverse();
                    return path.iter().map(|&n| fingerprint(n)).collect();
                }
                if !seen[target] {
                    seen[target] = true;
                    parent[target] = node;
                    queue.push_back(target);
                }
            }
        }
        vec![fingerprint(start)]
    }

    fn path_within(
        &self,
        member: &[bool],
        from: usize,
        to: usize,
        passes: &dyn Fn(&BtLink) -> bool,
    ) -> Option<Vec<usize>> {
        if from == to {
            return Some(Vec::new());
        }
        let mut parent = vec![usize::MAX; self.nodes.len()];
        let mut queue = VecDeque::new();
        parent[from] = from;
        queue.push_back(from);
        while let Some(node) = queue.pop_front() {
            for link in &self.nodes[node].links {
                if !member[link.target] || !passes(link) || parent[link.target] != usize::MAX {
                    continue;
                }
                parent[link.target] = node;
                if link.target == to {
                    let mut path = vec![to];
                    let mut current = to;
                    while current != from {
                        current = parent[current];
                        path.push(current);
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push_back(link.target);
            }
        }
        None
    }
}

fn extend_path(path: &mut Vec<usize>, current: &mut usize, next: Option<Vec<usize>>) {
    if let Some(next) = next {
        if let Some(&last) = next.last() {
            path.extend(next.iter().skip(1).copied());
            *current = last;
        }
    }
}
