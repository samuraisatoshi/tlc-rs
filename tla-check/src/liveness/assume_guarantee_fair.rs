use std::collections::HashMap;

use super::assume_guarantee::HypProduct;
use super::bt_graph::{CheckBits, CheckMask};
use super::compact_graph::CompactBehaviorGraph;
use super::compact_view::ProductView;
use super::machine_closure_product::ExactTableauProduct;
use super::machine_closure_scc::compute_solution_good_nodes;
use super::solution::OrderOfSolution;

struct HypFairView<'a> {
    hyp: &'a HypProduct,
    mc_graph: &'a CompactBehaviorGraph,
    branch: usize,
    node_hyp: Vec<u32>,
    node_tab: Vec<u32>,
    link_offsets: Vec<usize>,
    link_targets: Vec<u32>,
    link_mc_edges: Vec<u32>,
    init: Vec<u32>,
}

impl ProductView for HypFairView<'_> {
    #[inline]
    fn node_count(&self) -> usize {
        self.node_hyp.len()
    }

    #[inline]
    fn init_nodes(&self) -> &[u32] {
        &self.init
    }

    #[inline]
    fn node_state(&self, node: usize) -> usize {
        self.node_hyp[node] as usize
    }

    #[inline]
    fn node_tableau(&self, node: usize) -> usize {
        self.node_tab[node] as usize
    }

    #[inline]
    fn is_ready(&self, _node: usize, _partial: bool) -> bool {
        true
    }

    #[inline]
    fn state_fp(&self, state: usize) -> u64 {
        state as u64
    }

    #[inline]
    fn state_count(&self) -> usize {
        self.hyp.node_state.len()
    }

    #[inline]
    fn state_has_check(&self, node: usize, check: usize) -> bool {
        let state = self.hyp.node_state[self.node_hyp[node] as usize];
        self.mc_graph.state_checks(self.branch).bit(state, check)
    }

    #[inline]
    fn state_matches_mask(&self, node: usize, mask: &CheckMask) -> bool {
        let state = self.hyp.node_state[self.node_hyp[node] as usize];
        self.mc_graph.state_matches_mask(self.branch, state, mask)
    }

    #[inline]
    fn or_state_checks_into(&self, node: usize, dst: &mut CheckBits) {
        let state = self.hyp.node_state[self.node_hyp[node] as usize];
        self.mc_graph
            .state_checks(self.branch)
            .or_into_bits(state, dst);
    }

    #[inline]
    fn link_count(&self, node: usize) -> usize {
        self.link_offsets[node + 1] - self.link_offsets[node]
    }

    #[inline]
    fn link_target(&self, node: usize, pos: usize) -> usize {
        self.link_targets[self.link_offsets[node] + pos] as usize
    }

    #[inline]
    fn link_passes_mask(&self, node: usize, pos: usize, mask: &CheckMask) -> bool {
        let edge_idx = self.link_mc_edges[self.link_offsets[node] + pos] as usize;
        self.mc_graph
            .action_matches_mask(self.branch, edge_idx, mask)
    }

    #[inline]
    fn link_has_check(&self, node: usize, pos: usize, check: usize) -> bool {
        let edge_idx = self.link_mc_edges[self.link_offsets[node] + pos] as usize;
        self.mc_graph
            .action_checks(self.branch)
            .bit(edge_idx, check)
    }

    #[inline]
    fn or_link_checks_into(&self, node: usize, pos: usize, dst: &mut CheckBits) {
        let edge_idx = self.link_mc_edges[self.link_offsets[node] + pos] as usize;
        self.mc_graph
            .action_checks(self.branch)
            .or_into_bits(edge_idx, dst);
    }
}

pub(super) fn good_nodes_with_mc(
    prod: &HypProduct,
    graph: &CompactBehaviorGraph,
    mc_sols: &[OrderOfSolution],
    mc_graph: &CompactBehaviorGraph,
    always_suffix: bool,
) -> Vec<bool> {
    let count = prod.node_state.len();
    let mut good = vec![false; count];
    if count == 0 || mc_sols.is_empty() {
        return good;
    }
    let fp_to_mc: HashMap<u64, usize> = (0..mc_graph.node_count())
        .map(|m| (mc_graph.node_fp(m), m))
        .collect();
    let state_map: Vec<Option<usize>> = (0..graph.node_count())
        .map(|s| fp_to_mc.get(&graph.node_fp(s)).copied())
        .collect();
    let mut edge_map = vec![None; graph.edge_count()];
    for (s, maybe_ms) in state_map.iter().enumerate().take(graph.node_count()) {
        let Some(ms) = *maybe_ms else { continue };
        let (gs, gl) = graph.edge_range(s);
        let (mc_s, mc_l) = mc_graph.edge_range(ms);
        for off in 0..gl {
            let g_edge = gs + off;
            let dst_fp = graph.node_fp(graph.edge_target(g_edge));
            if off < mc_l && mc_graph.node_fp(mc_graph.edge_target(mc_s + off)) == dst_fp {
                edge_map[g_edge] = Some(mc_s + off);
            } else {
                for m_off in 0..mc_l {
                    if mc_graph.node_fp(mc_graph.edge_target(mc_s + m_off)) == dst_fp {
                        edge_map[g_edge] = Some(mc_s + m_off);
                        break;
                    }
                }
            }
        }
    }
    let mapped_states: Vec<usize> = prod
        .node_state
        .iter()
        .map(|&s| state_map[s].unwrap_or(0))
        .collect();
    let mapped = HypProduct {
        node_state: mapped_states,
        node_target: prod.node_target.clone(),
        node_parent: prod.node_parent.clone(),
        init: prod.init.clone(),
        link_offsets: prod.link_offsets.clone(),
        link_targets: prod.link_targets.clone(),
        link_edges: prod.link_edges.clone(),
    };
    for (sol_idx, mc_sol) in mc_sols.iter().enumerate() {
        let tab_prod = mc_sol.tableau().map(|tb| {
            ExactTableauProduct::build(
                mc_graph,
                sol_idx,
                tb,
                mc_sol.state_bin(),
                mc_sol.check_action(),
            )
        });
        let view = build_fair_view(
            &mapped,
            &prod.node_state,
            &state_map,
            &edge_map,
            mc_graph,
            sol_idx,
            tab_prod.as_ref(),
            always_suffix,
        );
        let sol_good = compute_solution_good_nodes(&view, mc_sol);
        for (vnode, &ok) in sol_good.iter().enumerate() {
            if ok {
                good[view.node_hyp[vnode] as usize] = true;
            }
        }
    }
    good
}

#[allow(clippy::too_many_arguments)]
fn build_fair_view<'a>(
    mapped: &'a HypProduct,
    orig_states: &[usize],
    state_map: &[Option<usize>],
    edge_map: &[Option<usize>],
    mc_graph: &'a CompactBehaviorGraph,
    branch: usize,
    tab_product: Option<&ExactTableauProduct<'_>>,
    always_suffix: bool,
) -> HypFairView<'a> {
    let mut node_hyp = Vec::new();
    let mut node_tab = Vec::new();
    let mut init = Vec::new();
    let mut link_offsets = vec![0usize];
    let mut link_targets = Vec::new();
    let mut link_mc_edges = Vec::new();
    let mut index: HashMap<(u32, u32), u32> = HashMap::new();
    let mut tabs_by_mc: Vec<Vec<u32>> = Vec::new();
    let mut init_tabs_by_mc: Vec<Vec<u32>> = Vec::new();
    let mut tab_node_lookup: HashMap<(usize, u32), usize> = HashMap::new();
    if let Some(tp) = tab_product {
        tabs_by_mc.resize_with(mc_graph.node_count(), Vec::new);
        init_tabs_by_mc.resize_with(mc_graph.node_count(), Vec::new);
        for pnode in 0..tp.node_count() {
            let ms = tp.node_state(pnode);
            let tab = tp.node_tableau(pnode) as u32;
            tab_node_lookup.insert((ms, tab), pnode);
            if !tabs_by_mc[ms].contains(&tab) {
                tabs_by_mc[ms].push(tab);
            }
        }
        for &pinit in tp.init_nodes() {
            let ms = tp.node_state(pinit as usize);
            let tab = tp.node_tableau(pinit as usize) as u32;
            if !init_tabs_by_mc[ms].contains(&tab) {
                init_tabs_by_mc[ms].push(tab);
            }
        }
    }
    for &hinit in &mapped.init {
        let Some(ms) = state_map[orig_states[hinit]] else {
            continue;
        };
        let seed_tabs: &[u32] = match tab_product {
            None => &[0],
            Some(_) if always_suffix => &tabs_by_mc[ms],
            Some(_) => &init_tabs_by_mc[ms],
        };
        for &tab in seed_tabs {
            let key = (hinit as u32, tab);
            if index.contains_key(&key) {
                continue;
            }
            let id = node_hyp.len() as u32;
            node_hyp.push(key.0);
            node_tab.push(key.1);
            index.insert(key, id);
            init.push(id);
        }
    }
    let mut cursor = 0usize;
    while cursor < node_hyp.len() {
        let hnode = node_hyp[cursor] as usize;
        let tab = node_tab[cursor];
        let start = mapped.link_offsets[hnode];
        let end = mapped.link_offsets[hnode + 1];
        for i in start..end {
            let dst_h = mapped.link_targets[i];
            let Some(mc_edge) = edge_map[mapped.link_edges[i]] else {
                continue;
            };
            let next_tabs: Vec<u32> = match tab_product {
                None => vec![0],
                Some(tp) => {
                    let ms = mapped.node_state[hnode];
                    let Some(&pnode) = tab_node_lookup.get(&(ms, tab)) else {
                        continue;
                    };
                    let mut out = Vec::new();
                    for pos in 0..tp.link_count(pnode) {
                        if tp.link_edge(pnode, pos) == mc_edge {
                            out.push(tp.node_tableau(tp.link_target(pnode, pos)) as u32);
                        }
                    }
                    out
                }
            };
            for next_tab in next_tabs {
                let key = (dst_h as u32, next_tab);
                let target = if let Some(&existing) = index.get(&key) {
                    existing
                } else {
                    let id = node_hyp.len() as u32;
                    node_hyp.push(key.0);
                    node_tab.push(key.1);
                    index.insert(key, id);
                    id
                };
                link_targets.push(target);
                link_mc_edges.push(mc_edge as u32);
            }
        }
        link_offsets.push(link_targets.len());
        cursor += 1;
    }
    HypFairView {
        hyp: mapped,
        mc_graph,
        branch,
        node_hyp,
        node_tab,
        link_offsets,
        link_targets,
        link_mc_edges,
        init,
    }
}
