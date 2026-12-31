use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use tla_eval::lock::lock;
use tla_eval::state::{State, StateFun, StateMut};
use tla_eval::tool::ToolInner;
use tla_eval::vars;
use tla_sema::graph::Nid;
use tla_value::error::{fail, fail_params, VResult, ValueError};
use tla_value::Value;

use crate::cdcl_oracle::CdclOracle;
use crate::liveness::sym_emerson_sistla::SymPreparedStep;
use crate::liveness::temporal_exists::{
    reachable_states, solve_witness_problem, WitnessGraph, WitnessOutcome, WitnessTables,
};
use crate::liveness::Counterexample;

use super::te_domain::{build_var_domains, cartesian_tuples, eval_bool_preds};
use super::te_extract::{extract_te_obligations, TeObligation};

pub(crate) struct TemporalExistsTrack {
    obligations: Vec<TeObligation>,
    init_states: Vec<(Arc<StateMut>, u64)>,
    seen_inits: HashSet<u64>,
    state_idx_by_fp: HashMap<u64, usize>,
    states: Vec<(Arc<StateMut>, u64)>,
    edges: Vec<Vec<usize>>,
}

impl TemporalExistsTrack {
    pub(super) fn new(tool: &ToolInner) -> VResult<Option<Self>> {
        let obligations = extract_te_obligations(tool)?;
        if obligations.is_empty() {
            return Ok(None);
        }
        super::te_live_eval::check_view_soundness(tool, &obligations)?;
        let temps = lock(&tool.spec).temporals.clone();
        for (action, _) in &temps {
            let con = tool.action_context(action, false);
            if super::te_ast::temporal_has_safety_assumption(tool, action.pred, &con, 0) {
                return fail_params(
                    tla_msg::ec::TLC_LIVE_CANNOT_HANDLE_FORMULA,
                    &[format!(
                        "unsupported temporal assumption with \\EE: {}",
                        tool.node_text(action.pred)
                    )],
                );
            }
        }
        crate::engine::mark_temporal_exists_used();
        Ok(Some(Self {
            obligations,
            init_states: Vec::new(),
            seen_inits: HashSet::new(),
            state_idx_by_fp: HashMap::new(),
            states: Vec::new(),
            edges: Vec::new(),
        }))
    }

    fn ensure_state(&mut self, state: &Arc<StateMut>, fp: u64) -> usize {
        if let Some(&idx) = self.state_idx_by_fp.get(&fp) {
            return idx;
        }
        let idx = self.states.len();
        self.state_idx_by_fp.insert(fp, idx);
        self.states.push((Arc::clone(state), fp));
        self.edges.push(Vec::new());
        idx
    }

    pub(super) fn add_init_state(&mut self, state: &State, fp: u64) {
        if let State::Mut(cur) = state {
            if self.seen_inits.insert(fp) {
                self.init_states.push((Arc::clone(cur), fp));
                self.ensure_state(cur, fp);
            }
        }
    }

    pub(super) fn record_step(&mut self, step: SymPreparedStep) {
        let src = self.ensure_state(&step.current, step.current_fp);
        for (succ, succ_fp) in step.successors {
            let dst = self.ensure_state(&succ, succ_fp);
            if !self.edges[src].contains(&dst) {
                self.edges[src].push(dst);
            }
        }
        if !self.edges[src].contains(&src) {
            self.edges[src].push(src);
        }
    }

    pub(super) fn reset_scratch(&mut self) {
        self.init_states.clear();
        self.seen_inits.clear();
        self.state_idx_by_fp.clear();
        self.states.clear();
        self.edges.clear();
    }

    pub(super) fn check(
        &self,
        tool: &ToolInner,
        fair_fps: Option<&HashSet<u64>>,
    ) -> VResult<Option<Counterexample>> {
        let node_fps: Vec<u64> = self.states.iter().map(|(_, fp)| *fp).collect();
        let inits: Vec<usize> = self
            .init_states
            .iter()
            .filter_map(|(_, fp)| self.state_idx_by_fp.get(fp).copied())
            .collect();
        let mut edges = self.edges.clone();
        for (idx, out) in edges.iter_mut().enumerate() {
            if !out.contains(&idx) {
                out.push(idx);
            }
        }
        let concrete: Vec<Arc<StateMut>> = self
            .states
            .iter()
            .map(|(state, _)| Arc::clone(state))
            .collect();
        let graph = WitnessGraph {
            node_fps,
            inits,
            edges,
        };
        self.check_graph(tool, &graph, &concrete, fair_fps)
    }

    pub(crate) fn check_lifted(
        &self,
        tool: &ToolInner,
        init_fps: &[u64],
        adj: &[(u64, Vec<u64>)],
        concrete_by_fp: &HashMap<u64, Arc<StateMut>>,
        fair_fps: Option<&HashSet<u64>>,
    ) -> VResult<Option<Counterexample>> {
        let mut idx_by_fp = HashMap::new();
        let mut node_fps = Vec::new();
        let mut concrete = Vec::new();
        let mut edges = Vec::new();
        for &fp in init_fps {
            if let std::collections::hash_map::Entry::Vacant(e) = idx_by_fp.entry(fp) {
                if let Some(state) = concrete_by_fp.get(&fp) {
                    let idx = node_fps.len();
                    e.insert(idx);
                    node_fps.push(fp);
                    concrete.push(Arc::clone(state));
                    edges.push(Vec::new());
                }
            }
        }
        for (src_fp, _) in adj {
            if let std::collections::hash_map::Entry::Vacant(e) = idx_by_fp.entry(*src_fp) {
                if let Some(state) = concrete_by_fp.get(src_fp) {
                    let idx = node_fps.len();
                    e.insert(idx);
                    node_fps.push(*src_fp);
                    concrete.push(Arc::clone(state));
                    edges.push(Vec::new());
                }
            }
        }
        for (src_fp, dsts) in adj {
            let Some(&src) = idx_by_fp.get(src_fp) else {
                continue;
            };
            for dst_fp in dsts {
                if let Some(&dst) = idx_by_fp.get(dst_fp) {
                    if !edges[src].contains(&dst) {
                        edges[src].push(dst);
                    }
                }
            }
            if !edges[src].contains(&src) {
                edges[src].push(src);
            }
        }
        let inits: Vec<usize> = init_fps
            .iter()
            .filter_map(|fp| idx_by_fp.get(fp).copied())
            .collect();
        let graph = WitnessGraph {
            node_fps,
            inits,
            edges,
        };
        self.check_graph(tool, &graph, &concrete, fair_fps)
    }

    fn check_graph(
        &self,
        tool: &ToolInner,
        graph: &WitnessGraph,
        concrete: &[Arc<StateMut>],
        fair_fps: Option<&HashSet<u64>>,
    ) -> VResult<Option<Counterexample>> {
        let filtered = filter_graph_by_fair(graph, fair_fps);
        if filtered.inits.is_empty() {
            return Ok(None);
        }
        for ob in &self.obligations {
            if let Some(cex) = check_single_obligation(tool, ob, &filtered, concrete)? {
                return Ok(Some(cex));
            }
        }
        Ok(None)
    }
}

fn filter_graph_by_fair(graph: &WitnessGraph, fair_fps: Option<&HashSet<u64>>) -> WitnessGraph {
    let Some(fair) = fair_fps else {
        return graph.clone();
    };
    let inits: Vec<usize> = graph
        .inits
        .iter()
        .copied()
        .filter(|&u| fair.contains(&graph.node_fps[u]))
        .collect();
    let edges: Vec<Vec<usize>> = graph
        .edges
        .iter()
        .enumerate()
        .map(|(u, out)| {
            if !fair.contains(&graph.node_fps[u]) {
                return Vec::new();
            }
            out.iter()
                .copied()
                .filter(|&w| fair.contains(&graph.node_fps[w]))
                .collect()
        })
        .collect();
    WitnessGraph {
        node_fps: graph.node_fps.clone(),
        inits,
        edges,
    }
}

pub(super) fn state_with_hidden(base: &StateMut, hidden_vars: &[Nid], tuple: &[Value]) -> State {
    let mut fun = StateFun::empty();
    let names = vars::var_names();
    for (slot, tok) in names.into_iter().enumerate() {
        if let Some(val) = base.value_at_owned(slot) {
            fun = fun.bind(Nid::NULL, tok, val);
        }
    }
    for (&nid, val) in hidden_vars.iter().zip(tuple.iter()) {
        fun = fun.bind_param(nid, val.clone());
    }
    State::Fun(fun)
}

fn check_single_obligation(
    tool: &ToolInner,
    ob: &TeObligation,
    graph: &WitnessGraph,
    concrete: &[Arc<StateMut>],
) -> VResult<Option<Counterexample>> {
    let var_domains = build_var_domains(tool, ob, graph, concrete)?;
    let tuples = cartesian_tuples(&var_domains)?;
    let n = graph.node_fps.len();
    let d = tuples.len();
    let reach = reachable_states(graph);
    let init_set: HashSet<usize> = graph.inits.iter().copied().collect();

    let mut init_ok = vec![vec![false; d]; n];
    let mut state_ok = vec![vec![false; d]; n];
    let mut edge_ok = Vec::with_capacity(n);

    for (u, state) in concrete.iter().enumerate() {
        if !reach[u] {
            continue;
        }
        let is_init = init_set.contains(&u);
        for (idx, tuple) in tuples.iter().enumerate() {
            let s0 = state_with_hidden(state, &ob.hidden_vars, tuple);
            state_ok[u][idx] = eval_bool_preds(tool, &ob.always_state_preds, &s0, None)?;
            if is_init && state_ok[u][idx] {
                init_ok[u][idx] = eval_bool_preds(tool, &ob.init_preds, &s0, None)?;
            }
        }
    }

    for (u, out_edges) in graph.edges.iter().enumerate() {
        let mut per_edge = Vec::with_capacity(out_edges.len());
        for &w in out_edges {
            let mut matrix = vec![false; d * d];
            if reach[u] {
                for (d1, t1) in tuples.iter().enumerate() {
                    if !state_ok[u][d1] {
                        continue;
                    }
                    let s0 = state_with_hidden(&concrete[u], &ob.hidden_vars, t1);
                    for (d2, t2) in tuples.iter().enumerate() {
                        if !state_ok[w][d2] {
                            continue;
                        }
                        let s1 = state_with_hidden(&concrete[w], &ob.hidden_vars, t2);
                        matrix[d1 * d + d2] =
                            eval_bool_preds(tool, &ob.always_action_preds, &s0, Some(&s1))?;
                    }
                }
            }
            per_edge.push(matrix);
        }
        edge_ok.push(per_edge);
    }

    let tables = WitnessTables {
        domain_len: d,
        init_ok,
        state_ok,
        edge_ok,
    };

    if ob.live_obligations.is_empty() {
        return match solve_witness_problem(&CdclOracle, graph, &tables).map_err(ValueError::fail)? {
            WitnessOutcome::MappingVerified(mapping) => {
                reverify_mapping_in_eval(tool, ob, graph, concrete, &tuples, &mapping, &reach)?;
                crate::engine::record_refinement_witness();
                Ok(None)
            }
            WitnessOutcome::HistoryVerified => {
                crate::engine::record_refinement_witness();
                Ok(None)
            }
            WitnessOutcome::Refuted { prefix, .. } => {
                let last = prefix.len().saturating_sub(1);
                let path: Vec<u64> = prefix.iter().map(|&idx| graph.node_fps[idx]).collect();
                let cycle_start = path.get(last).copied().unwrap_or(0);
                let cex_states: Vec<Arc<StateMut>> = prefix
                    .iter()
                    .map(|&idx| Arc::clone(&concrete[idx]))
                    .collect();
                Ok(Some(Counterexample {
                    solution: 0,
                    component: prefix.clone(),
                    states: prefix.clone(),
                    path,
                    cycle_start,
                    stuttering: true,
                    cycle_position: prefix.len(),
                    concrete_states: Some(cex_states),
                    property_name: Some(ob.property_name.clone()),
                }))
            }
        };
    }

    crate::engine::mark_ee_liveness_used();
    let live = super::te_live_eval::build_live_tables(
        tool, ob, graph, concrete, &tuples, &tables, &reach,
    )?;
    let spec_fair =
        super::te_live_eval::extract_spec_fair_tables(tool, graph, concrete, d, &reach)?;
    match crate::liveness::te_liveness::solve_liveness_witness_problem_with_fair(
        &CdclOracle,
        graph,
        &tables,
        &live,
        &spec_fair,
    )
    .map_err(ValueError::fail)?
    {
        crate::liveness::te_liveness::LivenessWitnessOutcome::MappingVerified(mapping) => {
            super::te_live_eval::reverify_liveness_mapping(
                tool, ob, graph, concrete, &tuples, &tables, &live, &spec_fair, &mapping, &reach,
            )?;
            crate::engine::record_refinement_witness();
            Ok(None)
        }
        crate::liveness::te_liveness::LivenessWitnessOutcome::HistoryVerified => {
            crate::engine::record_refinement_witness();
            Ok(None)
        }
        crate::liveness::te_liveness::LivenessWitnessOutcome::Refuted { lasso } => {
            let trace = lasso.flat_trace();
            let path: Vec<u64> = trace.iter().map(|&idx| graph.node_fps[idx]).collect();
            let cycle_start = graph.node_fps[lasso.cycle[0]];
            let cycle_position = lasso.stem.len();
            let cex_states: Vec<Arc<StateMut>> = trace
                .iter()
                .map(|&idx| Arc::clone(&concrete[idx]))
                .collect();
            Ok(Some(Counterexample {
                solution: 0,
                component: lasso.cycle.clone(),
                states: trace,
                path,
                cycle_start,
                stuttering: lasso.cycle.len() == 1,
                cycle_position,
                concrete_states: Some(cex_states),
                property_name: Some(ob.property_name.clone()),
            }))
        }
    }
}

pub(super) fn reverify_mapping_in_eval(
    tool: &ToolInner,
    ob: &TeObligation,
    graph: &WitnessGraph,
    concrete: &[Arc<StateMut>],
    tuples: &[Vec<Value>],
    mapping: &[usize],
    reach: &[bool],
) -> VResult<()> {
    for &u in &graph.inits {
        let s0 = state_with_hidden(&concrete[u], &ob.hidden_vars, &tuples[mapping[u]]);
        if !eval_bool_preds(tool, &ob.init_preds, &s0, None)? {
            return fail("Temporal witness failed independent init re-verification.");
        }
    }
    for (u, out_edges) in graph.edges.iter().enumerate() {
        if !reach[u] {
            continue;
        }
        let s0 = state_with_hidden(&concrete[u], &ob.hidden_vars, &tuples[mapping[u]]);
        if !eval_bool_preds(tool, &ob.always_state_preds, &s0, None)? {
            return fail("Temporal witness failed independent state re-verification.");
        }
        for &w in out_edges {
            let s1 = state_with_hidden(&concrete[w], &ob.hidden_vars, &tuples[mapping[w]]);
            if !eval_bool_preds(tool, &ob.always_action_preds, &s0, Some(&s1))? {
                return fail("Temporal witness failed independent action re-verification.");
            }
        }
    }
    Ok(())
}
