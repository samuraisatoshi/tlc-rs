use tla_eval::state::State;
use tla_eval::tool::ToolInner;
use tla_value::error::VResult;

use crate::liveness::bt_graph::CheckBits;
use crate::liveness::tb_graph::TBGraph;
use crate::liveness::LiveExpr;

use super::atoms::TableauPlan;
use super::plan::EvalPlan;

impl EvalPlan {
    pub(super) fn compile_tableau(
        &mut self,
        tableau: &TBGraph,
        state_bin: &[LiveExpr],
    ) -> TableauPlan {
        let mut leaf_ids = Vec::with_capacity(tableau.state_leaves().len());
        for leaf in tableau.state_leaves() {
            if let LiveExpr::State(nid, con, _, sub) | LiveExpr::StateEnabled(nid, con, _, sub) =
                leaf
            {
                leaf_ids.push(self.intern_state_atom(leaf, *nid, con, *sub));
            }
        }
        let mut nodes = Vec::with_capacity(tableau.len());
        for index in 0..tableau.len() {
            let mut preds: Vec<(u32, usize, bool, usize)> = Vec::new();
            for predicate in tableau.get_node(index).state_preds() {
                match predicate {
                    LiveExpr::State(nid, con, tag, sub)
                    | LiveExpr::StateEnabled(nid, con, tag, sub) => {
                        let id = self.intern_state_atom(predicate, *nid, con, *sub);
                        let local = leaf_ids.iter().position(|&cand| cand == id).unwrap();
                        let bin_idx = state_bin.iter().position(|c| c == predicate).unwrap();
                        preds.push((*tag, local, true, bin_idx));
                    }
                    LiveExpr::Neg(body) => match body.as_ref() {
                        LiveExpr::State(nid, con, tag, sub)
                        | LiveExpr::StateEnabled(nid, con, tag, sub) => {
                            let id = self.intern_state_atom(body, *nid, con, *sub);
                            let local = leaf_ids.iter().position(|&cand| cand == id).unwrap();
                            let bin_idx =
                                state_bin.iter().position(|c| c == body.as_ref()).unwrap();
                            preds.push((*tag, local, false, bin_idx));
                        }
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            preds.sort_by_key(|&(tag, _, _, _)| tag);
            nodes.push(
                preds
                    .into_iter()
                    .map(|(_, local, expected, bin_idx)| (local, expected, bin_idx))
                    .collect(),
            );
        }
        TableauPlan {
            leaf_ids,
            init_cnt: tableau.get_init_cnt(),
            nodes,
        }
    }

    pub(crate) fn eval_init_bits(
        &mut self,
        tool: &ToolInner,
        state: &State,
    ) -> VResult<Vec<CheckBits>> {
        let memoize = !tla_eval::coverage::enabled();
        let mut s0_memo = vec![None; self.state_atoms.len()];
        let mut out = Vec::with_capacity(self.solutions.len());
        for sol_idx in 0..self.solutions.len() {
            let mut bits = CheckBits::empty();
            let check_len = self.solutions[sol_idx].check_state_len;
            for idx in 0..check_len {
                let item = self.solutions[sol_idx].state_bin[idx].clone();
                if self.eval_compiled_state(tool, &item, state, &mut s0_memo, memoize)? {
                    bits.set(idx);
                }
            }
            if let Some(tab) = self.solutions[sol_idx].tableau.clone() {
                let mut any_match = false;
                for preds in tab.nodes.iter().take(tab.init_cnt) {
                    let mut holds = true;
                    for &(local_idx, expected, bin_idx) in preds {
                        let atom_id = tab.leaf_ids[local_idx];
                        let val =
                            self.eval_state_atom(tool, atom_id, state, &mut s0_memo, memoize)?;
                        if val {
                            bits.set(bin_idx);
                        }
                        if val != expected {
                            holds = false;
                            break;
                        }
                    }
                    if holds {
                        any_match = true;
                    }
                }
                if any_match {
                    self.solutions[sol_idx].init_matched = true;
                }
            }
            out.push(bits);
        }
        Ok(out)
    }

    pub(crate) fn finalize_init_activity(&mut self) {
        if self.track_sym_es {
            return;
        }
        for solution in &mut self.solutions {
            if solution.tableau.is_some() {
                solution.active = solution.init_matched;
            }
        }
        if let Some(mc) = self.mc_plan.as_mut() {
            mc.finalize_init_activity();
        }
        if let Some(wp) = self.wp_plan.as_mut() {
            wp.finalize_init_activity();
        }
    }

    pub(super) fn eval_state_bins_bits(
        &self,
        tool: &ToolInner,
        state: &State,
        memo: &mut [Option<bool>],
        memoize: bool,
    ) -> VResult<Vec<CheckBits>> {
        let mut out = Vec::with_capacity(self.solutions.len());
        for solution in &self.solutions {
            if !solution.active {
                out.push(CheckBits::empty());
                continue;
            }
            let mut bits = CheckBits::empty();
            for (idx, item) in solution
                .state_bin
                .iter()
                .take(solution.check_state_len)
                .enumerate()
            {
                if self.eval_compiled_state(tool, item, state, memo, memoize)? {
                    bits.set(idx);
                }
            }
            if let Some(tab) = &solution.tableau {
                for preds in &tab.nodes {
                    for &(local_idx, expected, bin_idx) in preds {
                        let atom_id = tab.leaf_ids[local_idx];
                        let val = self.eval_state_atom(tool, atom_id, state, memo, memoize)?;
                        if val {
                            bits.set(bin_idx);
                        }
                        if val != expected {
                            break;
                        }
                    }
                }
            }
            out.push(bits);
        }
        Ok(out)
    }

    pub(super) fn eval_tableau_bits(
        &self,
        tool: &ToolInner,
        tableau: &TableauPlan,
        next: &State,
        memo: &mut [Option<bool>],
        _leaf_vals: &mut Vec<bool>,
        memoize: bool,
    ) -> VResult<CheckBits> {
        let mut consistent = CheckBits::empty();
        for (node_idx, preds) in tableau.nodes.iter().enumerate() {
            let mut holds = true;
            for &(local_idx, expected, _) in preds {
                let atom_id = tableau.leaf_ids[local_idx];
                if self.eval_state_atom(tool, atom_id, next, memo, memoize)? != expected {
                    holds = false;
                    break;
                }
            }
            if holds {
                consistent.set(node_idx);
            }
        }
        Ok(consistent)
    }
}
