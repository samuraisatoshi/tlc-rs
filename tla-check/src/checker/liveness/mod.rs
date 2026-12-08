mod atoms;
mod order;
mod plan;

use std::sync::Arc;
use std::time::{Duration, Instant};

use tla_eval::lock::lock;
use tla_eval::state::{State, StateMut};
use tla_eval::tool::ToolInner;
use tla_msg::{ec, sink};
use tla_value::error::VResult;

use crate::liveness::ast_to_live;
use crate::liveness::be_graph::BEGraph;
use crate::liveness::solution::process_liveness;
use crate::liveness::{Counterexample, LiveExpr, LiveWorker};
use crate::report;

use self::order::{graph_grew, successor_order};
use self::plan::EvalPlan;

pub(crate) struct Liveness {
    graphs: Vec<BEGraph>,
    worker: LiveWorker,
    plan: EvalPlan,
    nodes_at_last_check: Vec<usize>,
    next_periodic: Option<Instant>,
    spent: Duration,
    multiplier: usize,
}

impl Liveness {
    pub(crate) fn new(tool: &ToolInner) -> VResult<Option<Liveness>> {
        let Some(temporal) = parse_liveness(tool)? else {
            return Ok(None);
        };
        {
            let config = &lock(&tool.spec).config;
            if !config.symmetry.is_empty() {
                sink::print_warning(ec::TLC_FEATURE_UNSUPPORTED_LIVENESS_SYMMETRY, &[]);
            }
            if !config.constraints.is_empty() || !config.action_constraints.is_empty() {
                sink::print_warning(ec::TLC_FEATURE_LIVENESS_CONSTRAINTS, &[]);
            }
        }
        let solutions = process_liveness(&temporal)?;
        if !solutions.is_empty() {
            report::implied_branches(solutions.len());
        }
        let solutions_len = solutions.len();
        let graphs = solutions.iter().map(|_| BEGraph::new()).collect();
        let plan = EvalPlan::new(&solutions);
        Ok(Some(Liveness {
            graphs,
            worker: LiveWorker::new(solutions),
            plan,
            nodes_at_last_check: vec![0; solutions_len],
            next_periodic: None,
            spent: Duration::ZERO,
            multiplier: 1,
        }))
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.worker.is_empty()
    }

    pub(crate) fn node_count(&self) -> usize {
        self.graphs.iter().map(|graph| graph.nodes().len()).sum()
    }

    pub(crate) fn solutions_len(&self) -> usize {
        self.worker.solutions().len()
    }

    pub(crate) fn add_init_state(
        &mut self,
        tool: &ToolInner,
        state: &State,
        fingerprint: u64,
    ) -> VResult<()> {
        let bits = self.plan.eval_init_bits(tool, state)?;
        for (graph, checks) in self.graphs.iter_mut().zip(bits) {
            let node = graph.find_or_add(fingerprint, -1);
            graph.node_mut(node).set_checks(&checks);
            graph.add_init_node(node);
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
        let (ordered, generation) = successor_order(successors, &mut self.multiplier)?;
        let (state_bits, per_solution) = self
            .plan
            .eval_transition_step(tool, current, &ordered, successors)?;
        for ((graph, bits), links) in self.graphs.iter_mut().zip(state_bits).zip(per_solution) {
            let from = graph.find_or_add(current_fp, -1);
            graph.node_mut(from).set_checks(&bits);
            for (fingerprint, checks, consistent) in links {
                graph.find_or_add(fingerprint, -1);
                graph
                    .node_mut(from)
                    .add_instance(fingerprint, -1, checks, consistent);
            }
            graph
                .node_mut(from)
                .set_generation_order(generation.clone());
            graph.node_mut(from).set_done();
        }
        Ok(())
    }

    pub(crate) fn verdict(&self) -> Option<Counterexample> {
        (0..self.graphs.len())
            .find_map(|index| self.worker.check_solution(index, &self.graphs[index], true))
    }

    pub(crate) fn maybe_check(
        &mut self,
        started: Instant,
        periodic_started: Instant,
    ) -> Option<(Counterexample, u64)> {
        const FIRST: Duration = Duration::from_secs(3);
        const PERIOD: Duration = Duration::from_secs(60);
        const RATIO: f64 = 0.2;
        let now = Instant::now();
        let due = *self.next_periodic.get_or_insert(periodic_started + FIRST);
        if now < due {
            return None;
        }
        self.next_periodic = Some(now + PERIOD);
        let total = now.duration_since(started);
        let grew = self
            .graphs
            .iter()
            .zip(&self.nodes_at_last_check)
            .any(|(graph, &last)| graph_grew(graph.nodes().len(), last, self.spent, total));
        if !grew {
            return None;
        }
        if !total.is_zero() && self.spent.as_secs_f64() / total.as_secs_f64() > RATIO {
            return None;
        }
        self.nodes_at_last_check = self
            .graphs
            .iter()
            .map(|graph| graph.nodes().len())
            .collect();
        report::checking_temporal_props(false, self.node_count(), self.solutions_len());
        let check_started = Instant::now();
        let found = (0..self.graphs.len()).find_map(|index| {
            self.worker
                .check_solution(index, &self.graphs[index], false)
        });
        let elapsed = check_started.elapsed();
        self.spent += elapsed;
        match found {
            Some(found) => Some((found, elapsed.as_millis() as u64)),
            None => {
                report::checking_temporal_props_end(elapsed.as_millis() as u64);
                None
            }
        }
    }
}

fn parse_liveness(tool: &ToolInner) -> VResult<Option<LiveExpr>> {
    let (temporals, checks) = {
        let spec = lock(&tool.spec);
        (spec.temporals.clone(), spec.implied_temporals.clone())
    };
    if checks.is_empty() {
        return Ok(None);
    }
    let mut parts = Vec::with_capacity(temporals.len() + 1);
    for (action, _) in &temporals {
        parts.push(ast_to_live::from_action(tool, action)?);
    }
    match checks.len() {
        0 => {}
        1 => {
            let negation = LiveExpr::Neg(Box::new(ast_to_live::from_action(tool, &checks[0].0)?));
            if parts.is_empty() {
                return Ok(Some(negation));
            }
            parts.push(negation);
        }
        _ => {
            let mut negations = Vec::with_capacity(checks.len());
            for (action, _) in &checks {
                negations.push(LiveExpr::Neg(Box::new(ast_to_live::from_action(
                    tool, action,
                )?)));
            }
            let disjunction = LiveExpr::Disj(negations);
            if parts.is_empty() {
                return Ok(Some(disjunction));
            }
            parts.push(disjunction);
        }
    }
    Ok(Some(LiveExpr::Conj(parts)))
}
