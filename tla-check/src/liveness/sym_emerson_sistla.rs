use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;

use tla_eval::state::{State, StateMut};
use tla_eval::tool::ToolInner;
use tla_value::error::{fail, VResult};
use tla_value::{MVPerm, Value};

use super::compact_check::check_compact_solution;
use super::compact_graph::{CompactBehaviorGraph, CompactStep};
use super::live_check::Counterexample;
use super::machine_closure::MachineClosureResult;
use super::solution::OrderOfSolution;
use super::while_plus::{check_while_plus_graph_with_mc, fair_reachable_fps, WhilePlusObligation};
use crate::checker::liveness::{EvalPlan, EvalScratch};

const MAX_LIFTED_STATES: usize = 2_000_000;

#[derive(Debug, Clone)]
pub(crate) struct SymGroup {
    pub(crate) perms: Vec<MVPerm>,
    pub(crate) mul: Vec<Vec<usize>>,
    pub(crate) inv: Vec<usize>,
    pub(crate) closed: bool,
}

impl SymGroup {
    pub(crate) fn from_perms(input: &[MVPerm]) -> SymGroup {
        let mut perms = Vec::with_capacity(input.len() + 1);
        perms.push(MVPerm::new());
        for p in input {
            if !p.is_identity() && !perms.contains(p) {
                perms.push(p.clone());
            }
        }
        let n = perms.len();
        let mut mul = vec![vec![0usize; n]; n];
        let mut inv = vec![usize::MAX; n];
        let mut closed = true;
        for a in 0..n {
            for b in 0..n {
                let composed = perms[a].compose(&perms[b]);
                if let Some(idx) = perms.iter().position(|p| p == &composed) {
                    mul[a][b] = idx;
                    if idx == 0 {
                        inv[a] = b;
                    }
                } else {
                    closed = false;
                }
            }
            if inv[a] == usize::MAX {
                closed = false;
                inv[a] = 0;
            }
        }
        SymGroup {
            perms,
            mul,
            inv,
            closed,
        }
    }

    pub(crate) fn find_mapping(&self, src: &StateMut, dst: &StateMut) -> VResult<Option<usize>> {
        for (idx, perm) in self.perms.iter().enumerate() {
            let mapped = permute_state(src, perm)?;
            if states_equal(&mapped, dst)? {
                return Ok(Some(idx));
            }
        }
        Ok(None)
    }
}

pub(crate) fn permute_state(state: &StateMut, perm: &MVPerm) -> VResult<Arc<StateMut>> {
    if perm.is_identity() {
        return Ok(Arc::new(state.unshared_copy()));
    }
    let values = state.with_values(|slots| -> VResult<Vec<Value>> {
        let mut out = Vec::with_capacity(slots.len());
        for slot in slots {
            match slot {
                Some(v) => out.push(v.permute(perm)?),
                None => out.push(Value::Null),
            }
        }
        Ok(out)
    })?;
    Ok(Arc::new(StateMut::from_values(values)))
}

pub(crate) fn states_equal(a: &StateMut, b: &StateMut) -> VResult<bool> {
    a.with_values(|sa| {
        b.with_values(|sb| {
            if sa.len() != sb.len() {
                return Ok(false);
            }
            for (x, y) in sa.iter().zip(sb.iter()) {
                match (x, y) {
                    (None, None) => {}
                    (Some(vx), Some(vy)) => {
                        if !vx.equals(vy)? {
                            return Ok(false);
                        }
                    }
                    _ => return Ok(false),
                }
            }
            Ok(true)
        })
    })
}

pub(crate) struct SymPreparedStep {
    pub(crate) current: Arc<StateMut>,
    pub(crate) current_fp: u64,
    pub(crate) successors: Vec<(Arc<StateMut>, u64)>,
}

const MAX_RAW_STEPS: usize = 2_000_000;

type RawStep = (u64, Arc<StateMut>, Vec<(Arc<StateMut>, u64)>);
type Aqg = (
    Vec<Vec<(usize, usize)>>,
    Vec<(usize, usize)>,
    Vec<Arc<StateMut>>,
);

pub(crate) struct SymEmersonSistlaTrack {
    group: SymGroup,
    init_states: Vec<(Arc<StateMut>, u64)>,
    seen_init_raw: HashSet<u64>,
    raw_steps: Vec<RawStep>,
    raw_steps_overflow: bool,
}

struct LiftedGraphs {
    main_graph: CompactBehaviorGraph,
    mc_graph: Option<CompactBehaviorGraph>,
    wp_graph: Option<CompactBehaviorGraph>,
    concrete_by_fp: HashMap<u64, Arc<StateMut>>,
    concrete_inits: Vec<u64>,
    concrete_edges: Vec<(u64, Vec<u64>)>,
}

fn resolve_orbit(
    group: &SymGroup,
    buckets: &mut HashMap<u64, Vec<usize>>,
    reps: &mut Vec<Arc<StateMut>>,
    sym_fp: u64,
    state: &Arc<StateMut>,
) -> VResult<(usize, usize)> {
    if let Some(found) = find_orbit(group, buckets, reps, sym_fp, state)? {
        return Ok(found);
    }
    if reps.len() >= MAX_LIFTED_STATES {
        return fail(format!(
            "Symmetry liveness orbit table exceeded {MAX_LIFTED_STATES} orbits."
        ));
    }
    let idx = reps.len();
    reps.push(Arc::clone(state));
    buckets.entry(sym_fp).or_default().push(idx);
    Ok((idx, 0))
}

fn find_orbit(
    group: &SymGroup,
    buckets: &HashMap<u64, Vec<usize>>,
    reps: &[Arc<StateMut>],
    sym_fp: u64,
    state: &StateMut,
) -> VResult<Option<(usize, usize)>> {
    let Some(indices) = buckets.get(&sym_fp) else {
        return Ok(None);
    };
    for &idx in indices {
        if let Some(alpha) = group.find_mapping(&reps[idx], state)? {
            return Ok(Some((idx, alpha)));
        }
    }
    Ok(None)
}

impl SymEmersonSistlaTrack {
    pub(crate) fn new(perms: &[MVPerm]) -> Self {
        Self {
            group: SymGroup::from_perms(perms),
            init_states: Vec::new(),
            seen_init_raw: HashSet::new(),
            raw_steps: Vec::new(),
            raw_steps_overflow: false,
        }
    }

    pub(crate) fn reset_scratch(&mut self) {
        self.init_states.clear();
        self.seen_init_raw.clear();
        self.raw_steps.clear();
        self.raw_steps_overflow = false;
    }

    pub(crate) fn add_init_state(
        &mut self,
        tool: &ToolInner,
        state: &Arc<StateMut>,
        sym_fp: u64,
    ) -> VResult<()> {
        let raw_fp = tool.raw_state_fingerprint(state)?;
        if self.seen_init_raw.insert(raw_fp) {
            self.init_states
                .push((Arc::new(state.unshared_copy()), sym_fp));
        }
        Ok(())
    }

    pub(crate) fn record_step(&mut self, step: SymPreparedStep) {
        if self.raw_steps.len() >= MAX_RAW_STEPS {
            self.raw_steps_overflow = true;
            return;
        }
        let copied_succs = step
            .successors
            .into_iter()
            .map(|(s, fp)| (Arc::new(s.unshared_copy()), fp))
            .collect();
        self.raw_steps.push((
            step.current_fp,
            Arc::new(step.current.unshared_copy()),
            copied_succs,
        ));
    }

    fn build_aqg(&self) -> VResult<Aqg> {
        if !self.group.closed {
            return fail(
                "Symmetry liveness requires SYMMETRY to be a permutation group closed under composition.",
            );
        }
        if self.raw_steps_overflow {
            return fail(format!(
                "Symmetry liveness recorded steps exceeded {MAX_RAW_STEPS} steps."
            ));
        }
        let mut orbit_buckets: HashMap<u64, Vec<usize>> = HashMap::new();
        let mut orbit_reps: Vec<Arc<StateMut>> = Vec::new();
        let mut src_resolved: Vec<(usize, usize)> = Vec::with_capacity(self.raw_steps.len());
        for (init_state, init_fp) in &self.init_states {
            let _ = resolve_orbit(
                &self.group,
                &mut orbit_buckets,
                &mut orbit_reps,
                *init_fp,
                init_state,
            )?;
        }
        for (src_fp, src_state, _) in &self.raw_steps {
            let pair = resolve_orbit(
                &self.group,
                &mut orbit_buckets,
                &mut orbit_reps,
                *src_fp,
                src_state,
            )?;
            src_resolved.push(pair);
        }
        let mut edge_sets: Vec<BTreeSet<(usize, usize)>> = vec![BTreeSet::new(); orbit_reps.len()];
        for ((_, _, succs), &(src_orbit, alpha)) in self.raw_steps.iter().zip(src_resolved.iter()) {
            let alpha_inv = self.group.inv[alpha];
            for (succ_state, succ_fp) in succs {
                let Some((dst_orbit, beta)) = find_orbit(
                    &self.group,
                    &orbit_buckets,
                    &orbit_reps,
                    *succ_fp,
                    succ_state,
                )?
                else {
                    continue;
                };
                let gamma = self.group.mul[beta][alpha_inv];
                edge_sets[src_orbit].insert((dst_orbit, gamma));
            }
        }
        let edges = edge_sets
            .into_iter()
            .map(|s| s.into_iter().collect())
            .collect();
        let mut inits = Vec::with_capacity(self.init_states.len());
        let mut seen_inits = BTreeSet::new();
        for (init_state, init_fp) in &self.init_states {
            let Some((orbit_idx, g)) = find_orbit(
                &self.group,
                &orbit_buckets,
                &orbit_reps,
                *init_fp,
                init_state,
            )?
            else {
                continue;
            };
            if seen_inits.insert((orbit_idx, g)) {
                inits.push((orbit_idx, g));
            }
        }
        Ok((edges, inits, orbit_reps))
    }

    fn lift_graphs(
        &self,
        tool: &ToolInner,
        solutions: &[OrderOfSolution],
        plan: &EvalPlan,
        mc_bundle: Option<(&[OrderOfSolution], &EvalPlan)>,
        wp_bundle: Option<(&OrderOfSolution, &EvalPlan)>,
    ) -> VResult<LiftedGraphs> {
        let (aqg_edges, aqg_inits, orbit_reps) = self.build_aqg()?;
        let mut main_graph = CompactBehaviorGraph::from_solutions(solutions, false);
        let mut mc_graph = mc_bundle.map(|(s, _)| CompactBehaviorGraph::from_solutions(s, false));
        let mut wp_graph = wp_bundle
            .map(|(s, _)| CompactBehaviorGraph::from_solutions(std::slice::from_ref(s), false));
        let mut main_plan = plan.unshared_copy_base();
        let mut mc_plan = mc_bundle.map(|(_, p)| p.unshared_copy_base());
        let mut wp_plan = wp_bundle.map(|(_, p)| p.unshared_copy_base());
        let mut main_scratch = EvalScratch::default();
        let mut mc_scratch = EvalScratch::default();
        let mut wp_scratch = EvalScratch::default();
        let (mut main_mult, mut mc_mult, mut wp_mult) = (1usize, 1usize, 1usize);

        let mut concrete_by_fp: HashMap<u64, Arc<StateMut>> = HashMap::new();
        let mut concrete_inits: Vec<u64> = Vec::new();
        let mut concrete_edges: Vec<(u64, Vec<u64>)> = Vec::new();
        let mut queue: VecDeque<(usize, usize, u64, Arc<StateMut>)> = VecDeque::new();
        let mut visited: HashSet<u64> = HashSet::new();

        for (orbit_idx, g_idx) in aqg_inits {
            let state = permute_state(&orbit_reps[orbit_idx], &self.group.perms[g_idx])?;
            let raw_fp = tool.raw_state_fingerprint(&state)?;
            if visited.insert(raw_fp) {
                let st_ref = State::Mut(Arc::clone(&state));
                if !solutions.is_empty() {
                    let bits = main_plan.eval_init_bits(tool, &st_ref)?;
                    main_graph.add_init(raw_fp, &bits);
                }
                if let (Some(g), Some(p)) = (mc_graph.as_mut(), mc_plan.as_mut()) {
                    let bits = p.eval_init_bits(tool, &st_ref)?;
                    g.add_init(raw_fp, &bits);
                }
                if let (Some(g), Some(p)) = (wp_graph.as_mut(), wp_plan.as_mut()) {
                    let bits = p.eval_init_bits(tool, &st_ref)?;
                    g.add_init(raw_fp, &bits);
                }
                concrete_inits.push(raw_fp);
                concrete_by_fp.insert(raw_fp, Arc::clone(&state));
                queue.push_back((orbit_idx, g_idx, raw_fp, state));
            }
        }
        main_plan.finalize_init_activity();
        while let Some((orbit_idx, g_idx, cur_fp, cur_state)) = queue.pop_front() {
            if concrete_by_fp.len() > MAX_LIFTED_STATES {
                return fail(format!(
                    "Symmetry liveness lifted state space exceeded {MAX_LIFTED_STATES} states."
                ));
            }
            let mut succs: Vec<(Arc<StateMut>, u64)> = Vec::new();
            let mut seen_succ: HashSet<u64> = HashSet::new();
            for &(dst_orbit, gamma) in &aqg_edges[orbit_idx] {
                let g_next = self.group.mul[gamma][g_idx];
                let dst_state = permute_state(&orbit_reps[dst_orbit], &self.group.perms[g_next])?;
                let dst_fp = tool.raw_state_fingerprint(&dst_state)?;
                if seen_succ.insert(dst_fp) {
                    if visited.insert(dst_fp) {
                        concrete_by_fp.insert(dst_fp, Arc::clone(&dst_state));
                        queue.push_back((dst_orbit, g_next, dst_fp, Arc::clone(&dst_state)));
                    }
                    succs.push((dst_state, dst_fp));
                }
            }
            if seen_succ.insert(cur_fp) {
                succs.push((Arc::clone(&cur_state), cur_fp));
            }
            concrete_edges.push((cur_fp, succs.iter().map(|(_, fp)| *fp).collect()));
            let cur_ref = State::Mut(cur_state);
            if !solutions.is_empty() {
                let step = main_plan.prepare_step(
                    tool,
                    &cur_ref,
                    cur_fp,
                    &succs,
                    &mut main_mult,
                    &mut main_scratch,
                )?;
                record_into(&mut main_graph, &step);
            }
            if let (Some(g), Some(p)) = (mc_graph.as_mut(), mc_plan.as_mut()) {
                let step = p.prepare_step(
                    tool,
                    &cur_ref,
                    cur_fp,
                    &succs,
                    &mut mc_mult,
                    &mut mc_scratch,
                )?;
                record_into(g, &step);
            }
            if let (Some(g), Some(p)) = (wp_graph.as_mut(), wp_plan.as_mut()) {
                let step = p.prepare_step(
                    tool,
                    &cur_ref,
                    cur_fp,
                    &succs,
                    &mut wp_mult,
                    &mut wp_scratch,
                )?;
                record_into(g, &step);
            }
        }
        Ok(LiftedGraphs {
            main_graph,
            mc_graph,
            wp_graph,
            concrete_by_fp,
            concrete_inits,
            concrete_edges,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn check(
        &self,
        tool: &ToolInner,
        solutions: &[OrderOfSolution],
        plan: &EvalPlan,
        mc_bundle: Option<(&[OrderOfSolution], &EvalPlan)>,
        wp_bundle: Option<(&OrderOfSolution, &EvalPlan, &[WhilePlusObligation])>,
        te_track: Option<&crate::checker::liveness::TemporalExistsTrack>,
    ) -> VResult<Option<Counterexample>> {
        let wp_lift = wp_bundle.map(|(sol, p, _)| (sol, p));
        let lifted = self.lift_graphs(tool, solutions, plan, mc_bundle, wp_lift)?;
        let fair_fps = mc_bundle
            .zip(lifted.mc_graph.as_ref())
            .map(|((mc_sols, _), mc_g)| fair_reachable_fps(mc_sols, mc_g));
        if let Some(te) = te_track {
            if let Some(cex) = te.check_lifted(
                tool,
                &lifted.concrete_inits,
                &lifted.concrete_edges,
                &lifted.concrete_by_fp,
                fair_fps.as_ref(),
            )? {
                return Ok(Some(cex));
            }
        }
        if let (Some((_, _, obligations)), Some(wp_graph)) = (wp_bundle, &lifted.wp_graph) {
            let fair_mask = fair_fps.as_ref().map(|fps| {
                (0..wp_graph.node_count())
                    .map(|idx| fps.contains(&wp_graph.node_fp(idx)))
                    .collect::<Vec<bool>>()
            });
            let mc_ctx = mc_bundle
                .zip(lifted.mc_graph.as_ref())
                .map(|((s, _), g)| (s, g));
            if let Some(mut cex) =
                check_while_plus_graph_with_mc(obligations, wp_graph, fair_mask.as_deref(), mc_ctx)
            {
                attach_concrete(&mut cex, &lifted.concrete_by_fp);
                return Ok(Some(cex));
            }
        }
        for (index, solution) in solutions.iter().enumerate() {
            if let Some(mut cex) =
                check_compact_solution(index, solution, &lifted.main_graph, true, None)
            {
                attach_concrete(&mut cex, &lifted.concrete_by_fp);
                return Ok(Some(cex));
            }
        }
        Ok(None)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.init_states.is_empty()
    }

    pub(crate) fn check_machine_closure(
        &self,
        tool: &ToolInner,
        solutions: &[OrderOfSolution],
        plan: &EvalPlan,
        diag_ctx: Option<(&[(String, super::LiveExpr)], super::ActionClassifyMode)>,
    ) -> VResult<(MachineClosureResult, Option<Vec<Arc<StateMut>>>)> {
        if self.init_states.is_empty() {
            return Ok((MachineClosureResult::Closed, None));
        }
        let empty_plan = EvalPlan::new(&[]);
        let lifted = self.lift_graphs(tool, &[], &empty_plan, Some((solutions, plan)), None)?;
        let mc_graph = lifted.mc_graph.as_ref().expect("mc_graph");
        let res = super::machine_closure_diag::check_and_diagnose(solutions, mc_graph, diag_ctx);
        let concrete = match &res {
            MachineClosureResult::Violated(v) => v
                .witness_path
                .iter()
                .map(|fp| lifted.concrete_by_fp.get(fp).map(Arc::clone))
                .collect::<Option<Vec<_>>>(),
            _ => None,
        };
        Ok((res, concrete))
    }
}

fn record_into(
    graph: &mut CompactBehaviorGraph,
    step: &crate::checker::liveness::PreparedLiveStep,
) {
    graph.record_step(CompactStep {
        current_fp: step.current_fp,
        state_bits: &step.state_bits,
        target_fps: &step.target_fps,
        per_solution_actions: &step.per_solution_actions,
        per_solution_consistent: &step.per_solution_consistent,
        generation: &step.generation,
        has_dup_fp: step.has_dup_fp,
    });
}

fn attach_concrete(cex: &mut Counterexample, concrete_by_fp: &HashMap<u64, Arc<StateMut>>) {
    let mut states = Vec::with_capacity(cex.path.len());
    for fp in &cex.path {
        let Some(state) = concrete_by_fp.get(fp) else {
            return;
        };
        states.push(Arc::clone(state));
    }
    cex.concrete_states = Some(states);
}

#[cfg(test)]
#[path = "sym_emerson_sistla_tests.rs"]
mod tests;
