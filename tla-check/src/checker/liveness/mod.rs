mod atoms;
mod late;
mod late_slots;
mod machine_closure;
mod order;
mod parse;
mod periodic;
mod plan;
mod plan_tableau;
mod representatives;
mod scratch;
mod static_closure;
mod te_ast;
mod te_domain;
mod te_extract;
mod te_live_eval;
mod te_track;
mod te_view;
pub(crate) use self::te_view::is_view_lossless;
mod while_plus_closure;
mod while_plus_safety;
mod while_plus_track;
use self::late::ConcreteLateStates;
use self::machine_closure::MachineClosureTrack;
use self::parse::parse_liveness;
pub(crate) use self::plan::EvalPlan;
pub(crate) use self::scratch::{EvalScratch, PreparedLiveStep};
pub(crate) use self::te_track::TemporalExistsTrack;
use self::while_plus_track::WhilePlusTrack;
use crate::liveness::compact_graph::{CompactBehaviorGraph, CompactStep};
use crate::liveness::solution::process_liveness_with_ext;
use crate::liveness::sym_emerson_sistla::SymEmersonSistlaTrack;
use crate::liveness::{Counterexample, LiveWorker};
use crate::report;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tla_eval::lock::lock;
use tla_eval::state::{State, StateMut};
use tla_eval::tool::ToolInner;
use tla_msg::{ec, sink};
use tla_value::error::VResult;

pub(crate) struct Liveness {
    graph: CompactBehaviorGraph,
    worker: LiveWorker,
    plan: EvalPlan,
    scratch: EvalScratch,
    has_properties: bool,
    machine_closure: Option<MachineClosureTrack>,
    report_machine_closure: bool,
    implicit_mc_only: bool,
    warn_mc: bool,
    while_plus: Option<WhilePlusTrack>,
    temporal_exists: Option<TemporalExistsTrack>,
    sym_es: Option<SymEmersonSistlaTrack>,
    nodes_at_last_check: usize,
    next_periodic: Option<Instant>,
    spent: Duration,
    multiplier: usize,
}

impl Liveness {
    pub(crate) fn new(tool: &ToolInner) -> VResult<Option<Liveness>> {
        Self::new_with_machine_closure(tool, false, false, false)
    }

    pub(crate) fn new_with_machine_closure(
        tool: &ToolInner,
        check_machine_closure: bool,
        implicit_mc: bool,
        warn_mc: bool,
    ) -> VResult<Option<Liveness>> {
        let temporal = parse_liveness(tool)?;
        let temporal_exists = TemporalExistsTrack::new(tool)?;
        let has_temporals = check_machine_closure && !lock(&tool.spec).temporals.is_empty();
        if temporal.is_none() && !has_temporals && temporal_exists.is_none() {
            return Ok(None);
        }
        let sym_perms = tool
            .ext_mode()
            .then(|| tool.symmetry_perms())
            .flatten()
            .filter(|p| !p.is_empty());
        let sym_es_active = sym_perms.is_some();
        let (has_dup_fps, has_view) = {
            let config = &lock(&tool.spec).config;
            let has_symmetry = !config.symmetry.is_empty();
            if has_symmetry && !sym_es_active {
                sink::print_warning(ec::TLC_FEATURE_UNSUPPORTED_LIVENESS_SYMMETRY, &[]);
            }
            if !config.constraints.is_empty() || !config.action_constraints.is_empty() {
                sink::print_warning(ec::TLC_FEATURE_LIVENESS_CONSTRAINTS, &[]);
            }
            let view = !config.view.is_empty();
            (has_symmetry || view, view)
        };
        let while_plus = WhilePlusTrack::new(tool, has_dup_fps)?;
        let has_properties = temporal.is_some();
        let implicit_mc_only =
            !has_properties && implicit_mc && while_plus.is_none() && temporal_exists.is_none();
        let statically_closed = has_temporals
            && implicit_mc
            && !has_view
            && while_plus.is_none()
            && temporal_exists.is_none()
            && static_closure::is_statically_machine_closed(tool);
        let need_fair_track = (has_temporals && !statically_closed)
            || ((while_plus.is_some() || temporal_exists.is_some())
                && !lock(&tool.spec).temporals.is_empty());
        let machine_closure = if need_fair_track {
            match MachineClosureTrack::new(tool, has_dup_fps) {
                Ok(track) => track,
                Err(err) if implicit_mc_only => {
                    Self::warn_skip_implicit_mc(warn_mc, &err.message);
                    return Ok(None);
                }
                Err(err) => return Err(err),
            }
        } else {
            None
        };
        let solutions = match &temporal {
            Some(expr) => {
                let sols = process_liveness_with_ext(expr, tool.ext_mode())?;
                if !sols.is_empty() {
                    report::implied_branches(sols.len());
                }
                sols
            }
            None => Vec::new(),
        };
        if !has_properties
            && machine_closure.is_none()
            && while_plus.is_none()
            && temporal_exists.is_none()
        {
            return Ok(None);
        }
        let sym_es = sym_perms.as_deref().map(SymEmersonSistlaTrack::new);
        let graph = CompactBehaviorGraph::from_solutions(&solutions, has_dup_fps);
        let mut plan = EvalPlan::new(&solutions);
        plan.track_sym_es = sym_es.is_some();
        plan.track_te = temporal_exists.is_some() && sym_es.is_none();
        plan.implicit_mc_only = implicit_mc_only;
        if !plan.track_sym_es {
            if let Some(mc) = &machine_closure {
                plan.attach_machine_closure(mc.plan_unshared_copy());
            }
            if let Some(wp) = &while_plus {
                plan.attach_while_plus(wp.plan_unshared_copy());
            }
        }
        Ok(Some(Liveness {
            graph,
            worker: LiveWorker::new(solutions),
            plan,
            scratch: EvalScratch::default(),
            has_properties,
            machine_closure,
            report_machine_closure: has_temporals && !statically_closed,
            implicit_mc_only,
            warn_mc,
            while_plus,
            temporal_exists,
            sym_es,
            nodes_at_last_check: 0,
            next_periodic: None,
            spent: Duration::ZERO,
            multiplier: 1,
        }))
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.has_properties
            && self.worker.is_empty()
            && self.while_plus.is_none()
            && self.temporal_exists.is_none()
    }

    pub(crate) fn has_properties(&self) -> bool {
        self.has_properties || self.temporal_exists.is_some()
    }

    pub(crate) fn has_machine_closure(&self) -> bool {
        self.report_machine_closure && self.machine_closure.is_some()
    }

    pub(crate) fn node_count(&self) -> usize {
        self.graph.node_count() * self.worker.solutions().len()
    }

    pub(crate) fn solutions_len(&self) -> usize {
        self.worker.solutions().len()
    }

    pub(crate) fn plan_unshared_copy(&self) -> EvalPlan {
        self.plan.unshared_copy()
    }

    pub(crate) fn tracks_all_init_states(&self) -> bool {
        self.sym_es.is_some()
    }

    pub(crate) fn add_sym_init_state(
        &mut self,
        tool: &ToolInner,
        state: &Arc<StateMut>,
        fingerprint: u64,
    ) -> VResult<()> {
        if let Some(sym) = self.sym_es.as_mut() {
            sym.add_init_state(tool, state, fingerprint)?;
        }
        Ok(())
    }

    pub(crate) fn add_next_state(
        &mut self,
        tool: &ToolInner,
        current: &State,
        current_fp: u64,
        successors: &[(Arc<StateMut>, u64)],
    ) -> VResult<()> {
        let step = self.plan.prepare_step(
            tool,
            current,
            current_fp,
            successors,
            &mut self.multiplier,
            &mut self.scratch,
        )?;
        self.record_prepared_step(step);
        Ok(())
    }

    pub(crate) fn record_prepared_step(&mut self, mut step: PreparedLiveStep) {
        if let (Some(sym), Some(sym_step)) = (self.sym_es.as_mut(), step.sym_step.take()) {
            sym.record_step(*sym_step);
            return;
        }
        if let Some(msg) = step.mc_error.take() {
            if self.machine_closure.is_some() {
                self.disable_implicit_mc(&msg);
            }
        }
        if let (Some(mc), Some(mc_step)) = (self.machine_closure.as_mut(), step.mc_step.take()) {
            mc.record_prepared_step(*mc_step);
        }
        if let (Some(wp), Some(wp_step)) = (self.while_plus.as_mut(), step.wp_step.take()) {
            wp.record_prepared_step(*wp_step);
        }
        if let (Some(te), Some(te_step)) = (self.temporal_exists.as_mut(), step.te_step.take()) {
            te.record_step(*te_step);
        }
        if self.has_properties {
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
    }

    pub(crate) fn record_prepared_batch(&mut self, steps: Vec<PreparedLiveStep>) {
        for step in steps {
            self.record_prepared_step(step);
        }
    }

    pub(crate) fn verdict(
        &self,
        tool: Option<&ToolInner>,
        threads: usize,
    ) -> VResult<Option<Counterexample>> {
        if !self.has_properties {
            return Ok(None);
        }
        if std::env::var_os("TLARS_LOCK_STATS").is_some() {
            eprintln!("tlc-rs lock stats: liveness_threads={threads}");
        }
        if let (Some(sym), Some(tool)) = (&self.sym_es, tool) {
            let mc_bundle = self
                .machine_closure
                .as_ref()
                .map(|m| (m.solutions(), m.plan()));
            let wp_bundle = self
                .while_plus
                .as_ref()
                .map(|w| (w.solution(), w.plan(), w.obligations()));
            return sym.check(
                tool,
                self.worker.solutions(),
                &self.plan,
                mc_bundle,
                wp_bundle,
                self.temporal_exists.as_ref(),
            );
        }
        if let (Some(te), Some(tool)) = (&self.temporal_exists, tool) {
            let fair = self
                .machine_closure
                .as_ref()
                .map(MachineClosureTrack::fair_reachable_fps);
            if let Some(cex) = te.check(tool, fair.as_ref())? {
                return Ok(Some(cex));
            }
        }
        if let Some(wp) = &self.while_plus {
            let fair = self
                .machine_closure
                .as_ref()
                .map(MachineClosureTrack::fair_reachable_fps);
            let mc_ctx = self
                .machine_closure
                .as_ref()
                .map(|m| (m.solutions(), m.graph()));
            if let Some(cex) = wp.check(fair.as_ref(), mc_ctx) {
                return Ok(Some(cex));
            }
        }
        self.check_all_solutions(tool, threads, true, true)
    }

    pub(crate) fn check_trace(
        &mut self,
        tool: &ToolInner,
        trace: &[Arc<StateMut>],
    ) -> VResult<Option<Counterexample>> {
        if !self.has_properties && self.temporal_exists.is_none() {
            return Ok(None);
        }
        self.graph.clear();
        self.scratch = EvalScratch::default();
        self.multiplier = 1;
        if let Some(mc) = self.machine_closure.as_mut() {
            mc.reset_scratch();
        }
        if let Some(wp) = self.while_plus.as_mut() {
            wp.reset_scratch();
        }
        if let Some(te) = self.temporal_exists.as_mut() {
            te.reset_scratch();
        }
        if let Some(sym) = self.sym_es.as_mut() {
            sym.reset_scratch();
        }
        let Some(first) = trace.first() else {
            return Ok(None);
        };
        let first_fp = tool.state_fingerprint(first)?;
        self.add_init_state(tool, &State::Mut(Arc::clone(first)), first_fp)?;
        for pair in trace.windows(2) {
            let current = &pair[0];
            let next = &pair[1];
            let current_fp = tool.state_fingerprint(current)?;
            let next_fp = tool.state_fingerprint(next)?;
            let successors = [
                (Arc::clone(current), current_fp),
                (Arc::clone(next), next_fp),
            ];
            let step = self.plan.prepare_step(
                tool,
                &State::Mut(Arc::clone(current)),
                current_fp,
                &successors,
                &mut self.multiplier,
                &mut self.scratch,
            )?;
            self.record_prepared_step(step);
        }
        let last = trace.last().expect("traço não vazio");
        let last_fp = tool.state_fingerprint(last)?;
        let step = self.plan.prepare_step(
            tool,
            &State::Mut(Arc::clone(last)),
            last_fp,
            &[(Arc::clone(last), last_fp)],
            &mut self.multiplier,
            &mut self.scratch,
        )?;
        self.record_prepared_step(step);
        if let Some(sym) = &self.sym_es {
            let mc_bundle = self
                .machine_closure
                .as_ref()
                .map(|m| (m.solutions(), m.plan()));
            let wp_bundle = self
                .while_plus
                .as_ref()
                .map(|w| (w.solution(), w.plan(), w.obligations()));
            return sym.check(
                tool,
                self.worker.solutions(),
                &self.plan,
                mc_bundle,
                wp_bundle,
                self.temporal_exists.as_ref(),
            );
        }
        if let Some(te) = &self.temporal_exists {
            let fair = self
                .machine_closure
                .as_ref()
                .map(MachineClosureTrack::fair_reachable_fps);
            if let Some(cex) = te.check(tool, fair.as_ref())? {
                return Ok(Some(cex));
            }
        }
        if let Some(wp) = &self.while_plus {
            let fair = self
                .machine_closure
                .as_ref()
                .map(MachineClosureTrack::fair_reachable_fps);
            let mc_ctx = self
                .machine_closure
                .as_ref()
                .map(|m| (m.solutions(), m.graph()));
            if let Some(cex) = wp.check(fair.as_ref(), mc_ctx) {
                return Ok(Some(cex));
            }
        }
        self.check_all_solutions(None, 1, true, false)
    }

    pub(crate) fn should_warn_stuttering(&self) -> bool {
        self.worker
            .solutions()
            .iter()
            .any(|s| !s.has_empty_pem_and_box_free_promises())
    }

    fn needs_concrete_states(&self) -> bool {
        self.graph.per_edge_tableau() && self.graph.any_tableau()
    }

    fn check_concrete(
        &self,
        tool: &ToolInner,
        final_check: bool,
        announce: bool,
    ) -> VResult<Option<Counterexample>> {
        let mut found = None;
        let mut unknown = 0;
        let mut plan = self.plan.unshared_copy();
        plan.mc_plan = None;
        plan.wp_plan = None;
        let mut late = ConcreteLateStates::new(tool, plan);
        for index in 0..self.worker.solutions().len() {
            let graph = &self.graph;
            if found.is_none() {
                found = self.worker.check_compact_solution_with(
                    index,
                    graph,
                    final_check,
                    Some(&mut late),
                );
            } else {
                self.worker.walk_compact_product(index, graph, &mut late);
            }
            if let Some(error) = late.take_failure() {
                return Err(error);
            }
            unknown += late.take_unknown_successors();
        }
        if announce {
            let nodes = self.node_count() + unknown;
            report::checking_temporal_props(final_check, nodes, self.solutions_len());
        }
        Ok(found)
    }

    fn check_all_solutions(
        &self,
        tool: Option<&ToolInner>,
        threads: usize,
        final_check: bool,
        announce: bool,
    ) -> VResult<Option<Counterexample>> {
        if let Some(tool) = tool.filter(|_| self.needs_concrete_states()) {
            return self.check_concrete(tool, final_check, announce);
        }
        if announce {
            report::checking_temporal_props(final_check, self.node_count(), self.solutions_len());
        }
        let count = self.worker.solutions().len();
        let par = threads.min(count);
        if par <= 1 {
            return Ok((0..count).find_map(|index| {
                self.worker
                    .check_compact_solution_with(index, &self.graph, final_check, None)
            }));
        }
        let next_idx = AtomicUsize::new(0);
        let best_found = AtomicUsize::new(count);
        let mut results: Vec<Option<Counterexample>> = (0..count).map(|_| None).collect();
        let slots: Vec<std::sync::Mutex<Option<Counterexample>>> =
            (0..count).map(|_| std::sync::Mutex::new(None)).collect();
        std::thread::scope(|scope| {
            for _ in 0..par {
                scope.spawn(|| loop {
                    let index = next_idx.fetch_add(1, Ordering::Relaxed);
                    if index >= count || index >= best_found.load(Ordering::Relaxed) {
                        break;
                    }
                    let res = self.worker.check_compact_solution_with(
                        index,
                        &self.graph,
                        final_check,
                        None,
                    );
                    if res.is_some() {
                        best_found.fetch_min(index, Ordering::Relaxed);
                        *slots[index].lock().unwrap_or_else(|e| e.into_inner()) = res;
                    }
                });
            }
        });
        for (idx, slot) in slots.into_iter().enumerate() {
            results[idx] = slot.into_inner().unwrap_or_else(|e| e.into_inner());
        }
        Ok(results.into_iter().flatten().next())
    }
}
