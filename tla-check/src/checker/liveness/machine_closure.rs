use tla_eval::lock::lock;
use tla_eval::state::State;
use tla_eval::tool::ToolInner;
use tla_value::error::VResult;

use crate::liveness::ast_to_live;
use crate::liveness::compact_graph::{CompactBehaviorGraph, CompactStep};
use crate::liveness::machine_closure::MachineClosureResult;
use crate::liveness::machine_closure_diag::check_and_diagnose;
use crate::liveness::pem::ActionClassifyMode;
use crate::liveness::solution::process_tagged_liveness_with_mode;
use crate::liveness::{LiveExpr, OrderOfSolution};

use super::plan::EvalPlan;
use super::scratch::{EvalScratch, PreparedLiveStep};

pub(super) struct MachineClosureTrack {
    graph: CompactBehaviorGraph,
    solutions: Vec<OrderOfSolution>,
    temporal_parts: Vec<(String, LiveExpr)>,
    mode: ActionClassifyMode,
    plan: EvalPlan,
    scratch: EvalScratch,
    multiplier: usize,
}

impl MachineClosureTrack {
    pub(super) fn new(tool: &ToolInner, has_dup_fps: bool) -> VResult<Option<MachineClosureTrack>> {
        let temporals = lock(&tool.spec).temporals.clone();
        if temporals.is_empty() {
            return Ok(None);
        }
        let ext_mode = tool.ext_mode();
        let mode = if ext_mode {
            ActionClassifyMode::ExtActionTableau
        } else {
            ActionClassifyMode::Classic
        };
        let mut temporal_parts = Vec::with_capacity(temporals.len());
        let mut next_tag = 1u32;
        for (action, label) in &temporals {
            let mut expr = ast_to_live::from_action_with_ext(tool, action, ext_mode)?;
            expr.tag_expr(&mut next_tag);
            temporal_parts.push((label.clone(), expr));
        }
        let mut parts: Vec<LiveExpr> = temporal_parts.iter().map(|(_, e)| e.clone()).collect();
        let temporal = if parts.len() == 1 {
            parts.pop().expect("single temporal")
        } else {
            LiveExpr::Conj(parts)
        };
        let solutions = process_tagged_liveness_with_mode(&temporal, mode)?;
        let graph = CompactBehaviorGraph::from_solutions(&solutions, has_dup_fps);
        let plan = EvalPlan::new(&solutions);
        Ok(Some(MachineClosureTrack {
            graph,
            solutions,
            temporal_parts,
            mode,
            plan,
            scratch: EvalScratch::default(),
            multiplier: 1,
        }))
    }

    pub(super) fn plan_unshared_copy(&self) -> EvalPlan {
        self.plan.unshared_copy()
    }

    pub(super) fn solutions(&self) -> &[OrderOfSolution] {
        &self.solutions
    }

    pub(super) fn graph(&self) -> &CompactBehaviorGraph {
        &self.graph
    }

    pub(super) fn temporal_parts(&self) -> &[(String, LiveExpr)] {
        &self.temporal_parts
    }

    pub(super) fn mode(&self) -> ActionClassifyMode {
        self.mode
    }

    pub(super) fn plan(&self) -> &EvalPlan {
        &self.plan
    }

    pub(super) fn add_init_state(
        &mut self,
        tool: &ToolInner,
        state: &State,
        fingerprint: u64,
    ) -> VResult<()> {
        let bits = self.plan.eval_init_bits(tool, state)?;
        self.graph.add_init(fingerprint, &bits);
        Ok(())
    }

    pub(super) fn record_prepared_step(&mut self, step: PreparedLiveStep) {
        self.graph.record_step(CompactStep {
            current_fp: step.current_fp,
            state_bits: &step.state_bits,
            target_fps: &step.target_fps,
            per_solution_actions: &step.per_solution_actions,
            per_solution_consistent: &step.per_solution_consistent,
            generation: &step.generation,
            has_dup_fp: step.has_dup_fp,
        });
    }

    pub(super) fn reset_scratch(&mut self) {
        self.graph.clear();
        self.scratch = EvalScratch::default();
        self.multiplier = 1;
    }

    pub(super) fn is_empty(&self) -> bool {
        self.graph.init_nodes().is_empty()
    }

    pub(super) fn check(&self) -> MachineClosureResult {
        check_and_diagnose(
            &self.solutions,
            &self.graph,
            Some((&self.temporal_parts, self.mode)),
        )
    }

    pub(super) fn fair_reachable_fps(&self) -> std::collections::HashSet<u64> {
        crate::liveness::while_plus::fair_reachable_fps(&self.solutions, &self.graph)
    }
}

type McCheckOutput = (
    MachineClosureResult,
    Option<Vec<std::sync::Arc<tla_eval::state::StateMut>>>,
);

impl super::Liveness {
    pub(crate) fn check_machine_closure(&self, tool: &ToolInner) -> VResult<Option<McCheckOutput>> {
        if !self.report_machine_closure {
            return Ok(None);
        }
        let Some(mc) = self.machine_closure.as_ref() else {
            return Ok(None);
        };
        if let Some(sym) = self.sym_es.as_ref() {
            return sym
                .check_machine_closure(
                    tool,
                    mc.solutions(),
                    mc.plan(),
                    Some((mc.temporal_parts(), mc.mode())),
                )
                .map(Some);
        }
        Ok(Some((mc.check(), None)))
    }

    pub(crate) fn machine_closure_graph_empty(&self) -> bool {
        match self.sym_es.as_ref() {
            Some(sym) => sym.is_empty(),
            None => self
                .machine_closure
                .as_ref()
                .is_none_or(MachineClosureTrack::is_empty),
        }
    }

    pub(super) fn disable_implicit_mc(&mut self, msg: &str) {
        Self::warn_skip_implicit_mc(self.warn_mc, msg);
        self.machine_closure = None;
        self.report_machine_closure = false;
        self.plan.mc_plan = None;
        self.plan.implicit_mc_only = false;
    }

    pub(super) fn warn_skip_implicit_mc(warn_mc: bool, msg: &str) {
        if warn_mc {
            tla_msg::sink::eprintln(&format!(
                "Warning: skipping default machine-closure check (failed to evaluate temporal assumption: {msg})."
            ));
        }
    }

    pub(crate) fn add_init_state(
        &mut self,
        tool: &ToolInner,
        state: &State,
        fingerprint: u64,
    ) -> VResult<()> {
        if let Some(sym) = self.sym_es.as_mut() {
            if let State::Mut(cur) = state {
                sym.add_init_state(tool, cur, fingerprint)?;
            }
            return Ok(());
        }
        if self.has_properties {
            let bits = self.plan.eval_init_bits(tool, state)?;
            self.graph.add_init(fingerprint, &bits);
        }
        let mut mc_err = None;
        if let Some(mc) = self.machine_closure.as_mut() {
            match mc.add_init_state(tool, state, fingerprint) {
                Ok(()) => {}
                Err(err) if self.implicit_mc_only => mc_err = Some(err.message.clone()),
                Err(err) => return Err(err),
            }
        }
        if let Some(msg) = mc_err {
            self.disable_implicit_mc(&msg);
        }
        if let Some(wp) = self.while_plus.as_mut() {
            wp.add_init_state(tool, state, fingerprint)?;
        }
        if let Some(te) = self.temporal_exists.as_mut() {
            te.add_init_state(state, fingerprint);
        }
        Ok(())
    }

    pub(crate) fn finalize_init_activity(&mut self) {
        if self.sym_es.is_some() {
            return;
        }
        self.plan.finalize_init_activity();
    }
}
