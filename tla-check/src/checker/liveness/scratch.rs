use std::sync::Arc;

use tla_eval::state::{State, StateMut};
use tla_eval::tool::ToolInner;
use tla_value::error::VResult;
use tla_value::Value;

use crate::liveness::bt_graph::CheckBits;

use super::atoms::{ActionAtom, StateAtom, SubscriptAtom};
use super::order::successor_order;
use super::plan::{EdgeEvalCtx, EvalPlan};

pub(crate) type CompactEdge = (u64, CheckBits, CheckBits);

pub(crate) struct PreparedLiveStep {
    pub(crate) current_fp: u64,
    pub(crate) state_bits: Vec<CheckBits>,
    pub(crate) per_solution: Vec<Vec<CompactEdge>>,
    pub(crate) generation: Box<[u32]>,
}

#[derive(Default)]
pub(crate) struct EvalScratch {
    s0_memo: Vec<Option<bool>>,
    s0_subs: Vec<Option<Value>>,
    slot_edge_memo: Vec<Option<bool>>,
    slot_sub_changed: Vec<Option<bool>>,
    slot_next_state: Vec<Option<bool>>,
    leaf_vals: Vec<bool>,
    next_states: Vec<(State, u64)>,
}

impl EvalPlan {
    pub(crate) fn unshared_copy(&self) -> EvalPlan {
        EvalPlan {
            state_atoms: self
                .state_atoms
                .iter()
                .map(StateAtom::unshared_copy)
                .collect(),
            subscripts: self
                .subscripts
                .iter()
                .map(SubscriptAtom::unshared_copy)
                .collect(),
            action_atoms: self
                .action_atoms
                .iter()
                .map(ActionAtom::unshared_copy)
                .collect(),
            solutions: self.solutions.clone(),
        }
    }

    pub(crate) fn prepare_step(
        &self,
        tool: &ToolInner,
        current: &State,
        current_fp: u64,
        successors: &[(Arc<StateMut>, u64)],
        multiplier: &mut usize,
        scratch: &mut EvalScratch,
    ) -> VResult<PreparedLiveStep> {
        let (ordered, generation) = successor_order(successors, multiplier)?;
        let memoize = !tla_eval::coverage::enabled();
        let state_atoms_len = self.state_atoms.len();
        let subscripts_len = self.subscripts.len();
        let action_atoms_len = self.action_atoms.len();
        let slots_len = ordered.len();

        scratch.s0_memo.clear();
        scratch.s0_memo.resize(state_atoms_len, None);
        let state_bits = self.eval_state_bins_bits(tool, current, &mut scratch.s0_memo, memoize)?;

        scratch.s0_subs.clear();
        scratch.s0_subs.resize(subscripts_len, None);
        scratch.slot_edge_memo.clear();
        scratch
            .slot_edge_memo
            .resize(slots_len * action_atoms_len, None);
        scratch.slot_sub_changed.clear();
        scratch
            .slot_sub_changed
            .resize(slots_len * subscripts_len, None);
        scratch.slot_next_state.clear();
        scratch
            .slot_next_state
            .resize(slots_len * state_atoms_len, None);

        scratch.next_states.clear();
        scratch.next_states.reserve(slots_len);
        for &slot in &ordered {
            let (succ, fp) = &successors[slot];
            scratch
                .next_states
                .push((State::Mut(Arc::clone(succ)), *fp));
        }

        let mut per_solution = Vec::with_capacity(self.solutions.len());
        for solution in &self.solutions {
            let mut links = Vec::with_capacity(slots_len);
            for (pos, (next, fingerprint)) in scratch.next_states.iter().enumerate() {
                let edge_start = pos * action_atoms_len;
                let sub_start = pos * subscripts_len;
                let mut ctx = EdgeEvalCtx {
                    s0_memo: &mut scratch.s0_memo,
                    s0_subs: &mut scratch.s0_subs,
                    edge_memo: &mut scratch.slot_edge_memo
                        [edge_start..edge_start + action_atoms_len],
                    edge_sub_changed: &mut scratch.slot_sub_changed
                        [sub_start..sub_start + subscripts_len],
                    memoize,
                };
                let mut checks = CheckBits::empty();
                for (act_idx, action_expr) in solution.actions.iter().enumerate() {
                    if self.eval_compiled_action(tool, action_expr, current, next, &mut ctx)? {
                        checks.set(act_idx);
                    }
                }
                let consistent = match &solution.tableau {
                    Some(tab) => {
                        let ns_start = pos * state_atoms_len;
                        self.eval_tableau_bits(
                            tool,
                            tab,
                            next,
                            &mut scratch.slot_next_state[ns_start..ns_start + state_atoms_len],
                            &mut scratch.leaf_vals,
                            memoize,
                        )?
                    }
                    None => CheckBits::empty(),
                };
                links.push((*fingerprint, checks, consistent));
            }
            per_solution.push(links);
        }
        scratch.next_states.clear();
        Ok(PreparedLiveStep {
            current_fp,
            state_bits,
            per_solution,
            generation,
        })
    }
}
