//! Nós e grafo do tableau, com links por índices e sem compartilhamento mutável.
//!
//! Derivado de `tlc2/tool/liveness/TBGraphNode.java` e `TBGraph.java`, tag v1.7.4.

use crate::liveness::tb_par::TBPar;

use super::LiveExpr;

#[derive(Debug, Clone)]
pub struct TBGraphNode {
    particle: TBPar,
    nexts: Vec<usize>,
    index: usize,
    state_preds: Vec<LiveExpr>,
    action_preds: Vec<LiveExpr>,
}

impl TBGraphNode {
    pub fn new(particle: TBPar) -> TBGraphNode {
        let mut state_preds = Vec::new();
        let mut action_preds = Vec::new();
        for index in 0..particle.len() {
            let expr = particle.expr_at(index);
            match expr {
                LiveExpr::State(..) | LiveExpr::StateEnabled(..) => state_preds.push(expr.clone()),
                LiveExpr::Action(..) => action_preds.push(expr.clone()),
                LiveExpr::Neg(body)
                    if matches!(
                        body.as_ref(),
                        LiveExpr::State(..) | LiveExpr::StateEnabled(..)
                    ) =>
                {
                    state_preds.push(expr.clone());
                }
                LiveExpr::Neg(body) if matches!(body.as_ref(), LiveExpr::Action(..)) => {
                    action_preds.push(expr.clone());
                }
                _ => {}
            }
        }
        TBGraphNode {
            particle,
            nexts: Vec::new(),
            index: 0,
            state_preds,
            action_preds,
        }
    }

    pub fn get_par(&self) -> &TBPar {
        &self.particle
    }

    pub fn get_index(&self) -> usize {
        self.index
    }

    pub fn set_index(&mut self, index: usize) {
        self.index = index;
    }

    pub fn next_size(&self) -> usize {
        self.nexts.len()
    }

    pub fn next_at(&self, index: usize) -> usize {
        self.nexts[index]
    }

    pub fn has_link(&self, target: usize) -> bool {
        self.nexts.contains(&target)
    }

    pub fn state_preds(&self) -> &[LiveExpr] {
        &self.state_preds
    }

    pub fn action_preds(&self) -> &[LiveExpr] {
        &self.action_preds
    }
}

#[derive(Debug, Clone)]
pub struct TBGraph {
    tf: LiveExpr,
    nodes: Vec<TBGraphNode>,
    init_cnt: usize,
    state_leaves: Vec<LiveExpr>,
    action_leaves: Vec<LiveExpr>,
}

impl TBGraph {
    pub fn new(tf: &LiveExpr) -> TBGraph {
        let initial = TBPar::from_items(vec![tf.clone()]);
        let particles = initial.particle_closure();
        let mut graph = TBGraph {
            tf: tf.clone(),
            nodes: Vec::new(),
            init_cnt: 0,
            state_leaves: Vec::new(),
            action_leaves: Vec::new(),
        };
        for index in 0..particles.len() {
            graph
                .nodes
                .push(TBGraphNode::new(particles.par_at(index).clone()));
        }
        graph.init_cnt = graph.nodes.len();
        let mut index = 0;
        while index < graph.nodes.len() {
            let implied = graph.nodes[index].get_par().implied_successors();
            let successors = implied.particle_closure();
            for successor in 0..successors.len() {
                let particle = successors.par_at(successor);
                let destination = Self::find_or_create(&mut graph.nodes, particle);
                graph.nodes[index].nexts.push(destination);
            }
            index += 1;
        }
        for index in 0..graph.nodes.len() {
            graph.nodes[index].set_index(index);
        }
        graph.state_leaves = graph.collect_state_leaves();
        graph.action_leaves = graph.collect_action_leaves();
        graph
    }

    fn collect_state_leaves(&self) -> Vec<LiveExpr> {
        let mut leaves = Vec::new();
        for node in &self.nodes {
            for predicate in node.state_preds() {
                let leaf = match predicate {
                    LiveExpr::Neg(body) => body.as_ref(),
                    other => other,
                };
                if !leaves.contains(leaf) {
                    leaves.push(leaf.clone());
                }
            }
        }
        leaves
    }

    fn collect_action_leaves(&self) -> Vec<LiveExpr> {
        let mut leaves = Vec::new();
        for node in &self.nodes {
            for predicate in node.action_preds() {
                let leaf = match predicate {
                    LiveExpr::Neg(body) => body.as_ref(),
                    other => other,
                };
                if !leaves.contains(leaf) {
                    leaves.push(leaf.clone());
                }
            }
        }
        leaves
    }

    fn find_or_create(nodes: &mut Vec<TBGraphNode>, particle: &TBPar) -> usize {
        for (index, node) in nodes.iter().enumerate() {
            if particle.equals(node.get_par()) {
                return index;
            }
        }
        nodes.push(TBGraphNode::new(particle.clone()));
        nodes.len() - 1
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn state_leaves(&self) -> &[LiveExpr] {
        &self.state_leaves
    }

    pub fn action_leaves(&self) -> &[LiveExpr] {
        &self.action_leaves
    }

    pub fn has_action_preds(&self) -> bool {
        !self.action_leaves.is_empty()
    }

    pub fn state_leaf_index(&self, leaf: &LiveExpr) -> Option<usize> {
        self.state_leaves
            .iter()
            .position(|candidate| candidate == leaf)
    }

    pub fn get_node(&self, index: usize) -> &TBGraphNode {
        &self.nodes[index]
    }

    pub fn get_init_cnt(&self) -> usize {
        self.init_cnt
    }

    pub fn tf(&self) -> &LiveExpr {
        &self.tf
    }
}

#[cfg(test)]
mod tests {
    use tla_eval::context::Context;
    use tla_sema::graph::Nid;

    use super::*;

    fn state(value: u32) -> LiveExpr {
        LiveExpr::State(Nid(value), Context::empty(), 0, None)
    }

    #[test]
    fn an_alpha_formula_has_one_node_and_a_self_loop() {
        let formula = LiveExpr::All(Box::new(LiveExpr::Conj(vec![state(1), state(2)])));
        let graph = TBGraph::new(&formula);
        assert_eq!(graph.len(), 1);
        assert_eq!(graph.get_init_cnt(), 1);
        assert_eq!(graph.get_node(0).next_size(), 1);
        assert_eq!(graph.get_node(0).next_at(0), 0);
        assert_eq!(graph.get_node(0).get_index(), 0);
    }

    #[test]
    fn a_disjunction_creates_two_initial_nodes() {
        let formula = LiveExpr::Disj(vec![state(1), state(2)]);
        let graph = TBGraph::new(&formula);
        assert_eq!(graph.len(), 3);
        assert_eq!(graph.get_init_cnt(), 2);
        assert_eq!(graph.get_node(0).next_size(), 1);
        assert_eq!(graph.get_node(0).next_at(0), 2);
        assert_eq!(graph.get_node(1).next_at(0), 2);
        assert_eq!(graph.get_node(2).next_at(0), 2);
        for index in 0..graph.len() {
            assert_eq!(graph.get_node(index).get_index(), index);
        }
    }

    #[test]
    fn eventually_adds_the_state_successor_after_the_initial_nodes() {
        let formula = LiveExpr::Even(Box::new(state(1)));
        let graph = TBGraph::new(&formula);
        assert_eq!(graph.len(), 3);
        assert_eq!(graph.get_init_cnt(), 2);
        assert_eq!(graph.get_node(0).next_size(), 1);
        assert_eq!(graph.get_node(0).next_at(0), 2);
        assert_eq!(graph.get_node(1).next_size(), 2);
        assert_eq!(graph.get_node(1).next_at(0), 0);
        assert_eq!(graph.get_node(1).next_at(1), 1);
        assert_eq!(graph.get_node(2).next_at(0), 2);
        for index in 0..graph.len() {
            assert_eq!(graph.get_node(index).get_index(), index);
        }
    }

    #[test]
    fn state_preds_include_positive_and_negated_state_predicates() {
        let particle = TBPar::from_items(vec![
            state(1),
            LiveExpr::Neg(Box::new(state(2))),
            LiveExpr::Bool(true),
        ]);
        let node = TBGraphNode::new(particle);
        assert_eq!(node.state_preds().len(), 2);
        assert!(!node.has_link(0));
    }
}
