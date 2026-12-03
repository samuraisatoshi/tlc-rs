//! Componentes fortemente conexas por Tarjan iterativo, preservando a ordem da DFS.

const UNVISITED: usize = usize::MAX;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scc {
    component_of: Vec<usize>,
    components: Vec<Vec<usize>>,
    trivial: Vec<bool>,
}

impl Scc {
    pub fn component_count(&self) -> usize {
        self.components.len()
    }

    pub fn component_of(&self, node: usize) -> usize {
        self.component_of[node]
    }

    pub fn components(&self) -> &[Vec<usize>] {
        &self.components
    }

    pub fn is_trivial(&self, component: usize) -> bool {
        self.trivial[component]
    }
}

#[derive(Debug)]
struct Frame {
    node: usize,
    next_edge: usize,
}

/// A pilha explícita de frames evita recursão proporcional ao tamanho do grafo.
pub fn strongly_connected_components(successors: &[Vec<usize>]) -> Scc {
    let node_count = successors.len();
    let mut indices = vec![UNVISITED; node_count];
    let mut lowlinks = vec![0; node_count];
    let mut component_of = vec![UNVISITED; node_count];
    let mut components = Vec::new();
    let mut tarjan_stack = Vec::new();
    let mut on_stack = vec![false; node_count];
    let mut frames = Vec::new();
    let mut next_index = 0;

    for root in 0..node_count {
        if indices[root] != UNVISITED {
            continue;
        }
        indices[root] = next_index;
        lowlinks[root] = next_index;
        next_index += 1;
        tarjan_stack.push(root);
        on_stack[root] = true;
        frames.push(Frame {
            node: root,
            next_edge: 0,
        });

        while !frames.is_empty() {
            let frame_index = frames.len() - 1;
            let node = frames[frame_index].node;
            if frames[frame_index].next_edge < successors[node].len() {
                let edge = frames[frame_index].next_edge;
                frames[frame_index].next_edge += 1;
                let successor = successors[node][edge];
                assert!(successor < node_count, "sucessor fora do grafo");
                if indices[successor] == UNVISITED {
                    indices[successor] = next_index;
                    lowlinks[successor] = next_index;
                    next_index += 1;
                    tarjan_stack.push(successor);
                    on_stack[successor] = true;
                    frames.push(Frame {
                        node: successor,
                        next_edge: 0,
                    });
                } else if on_stack[successor] {
                    lowlinks[node] = lowlinks[node].min(indices[successor]);
                }
                continue;
            }

            let completed_lowlink = lowlinks[node];
            frames.pop();
            if let Some(parent) = frames.last() {
                let parent_node = parent.node;
                lowlinks[parent_node] = lowlinks[parent_node].min(completed_lowlink);
            }
            if completed_lowlink == indices[node] {
                let component_index = components.len();
                let mut component = Vec::new();
                loop {
                    let member = tarjan_stack.pop().expect("raiz sem nó na pilha de Tarjan");
                    on_stack[member] = false;
                    component_of[member] = component_index;
                    component.push(member);
                    if member == node {
                        break;
                    }
                }
                components.push(component);
            }
        }
    }

    let trivial = components
        .iter()
        .map(|component| component.len() == 1 && !successors[component[0]].contains(&component[0]))
        .collect();
    Scc {
        component_of,
        components,
        trivial,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_component_consistency(scc: &Scc) {
        for (component, nodes) in scc.components().iter().enumerate() {
            for &node in nodes {
                assert_eq!(scc.component_of(node), component);
            }
        }
    }

    #[test]
    fn a_chain_has_only_trivial_components_in_completion_order() {
        let graph = vec![vec![1], vec![2], vec![]];
        let scc = strongly_connected_components(&graph);
        assert_eq!(scc.component_count(), 3);
        assert_eq!(scc.components(), &[vec![2], vec![1], vec![0]]);
        for component in 0..scc.component_count() {
            assert!(scc.is_trivial(component));
        }
        assert_component_consistency(&scc);
    }

    #[test]
    fn a_two_cycle_is_one_non_trivial_component() {
        let graph = vec![vec![1], vec![0]];
        let scc = strongly_connected_components(&graph);
        assert_eq!(scc.component_count(), 1);
        assert_eq!(scc.components(), &[vec![1, 0]]);
        assert!(!scc.is_trivial(0));
        assert_component_consistency(&scc);
    }

    #[test]
    fn disjoint_cycles_are_emitted_in_root_order() {
        let graph = vec![vec![1], vec![0], vec![3], vec![2]];
        let scc = strongly_connected_components(&graph);
        assert_eq!(scc.components(), &[vec![1, 0], vec![3, 2]]);
        assert!(!scc.is_trivial(0) && !scc.is_trivial(1));
        assert_component_consistency(&scc);
    }

    #[test]
    fn a_tail_entering_a_cycle_is_a_separate_component() {
        let graph = vec![vec![1], vec![2], vec![1]];
        let scc = strongly_connected_components(&graph);
        assert_eq!(scc.components(), &[vec![2, 1], vec![0]]);
        assert!(!scc.is_trivial(0));
        assert!(scc.is_trivial(1));
        assert_component_consistency(&scc);
    }

    #[test]
    fn a_self_loop_makes_a_singleton_non_trivial() {
        let graph = vec![vec![0]];
        let scc = strongly_connected_components(&graph);
        assert_eq!(scc.components(), &[vec![0]]);
        assert!(!scc.is_trivial(0));
        assert_component_consistency(&scc);
    }

    #[test]
    fn an_empty_graph_has_no_components() {
        let graph: Vec<Vec<usize>> = Vec::new();
        let scc = strongly_connected_components(&graph);
        assert_eq!(scc.component_count(), 0);
        assert!(scc.components().is_empty());
    }
}
