use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Instant;

use tla_eval::action::Action;
use tla_eval::context::Context;
use tla_eval::lock::lock;
use tla_eval::obj::Obj;
use tla_eval::state::{State, StateMut};
use tla_eval::tool::{NextStateFunctor, StateFunctor, Tool};
use tla_sema::ast::VARIABLE_LEVEL;
use tla_value::error::VResult;
use tla_value::Value;

pub const MAX_WITNESS_WAYPOINTS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WitnessVerdict {
    Found,
    UnreachableExhaustive,
    InconclusiveBounded,
}

impl WitnessVerdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Found => "WITNESS_FOUND",
            Self::UnreachableExhaustive => "WITNESS_UNREACHABLE_EXHAUSTIVE",
            Self::InconclusiveBounded => "WITNESS_INCONCLUSIVE_BOUNDED",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WitnessConfig {
    pub waypoints: Vec<String>,
    pub max_depth: Option<usize>,
    pub max_states: Option<usize>,
    pub max_time_secs: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WitnessStep {
    pub step: usize,
    pub action: String,
    pub span: String,
    pub stage: usize,
    pub matched_waypoints: Vec<String>,
    pub changes: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WitnessReport {
    pub verdict: WitnessVerdict,
    pub why: String,
    pub waypoints: Vec<String>,
    pub steps: Vec<WitnessStep>,
    pub distinct_product_states: usize,
    pub generated_states: u64,
    pub max_depth_reached: usize,
    pub queue_remaining: usize,
    pub truncated: bool,
    pub truncation_reason: Option<String>,
    pub elapsed_ms: u128,
}

enum WaypointPred {
    Const(bool),
    Action(Action),
}

struct WitnessNode {
    state: Arc<StateMut>,
    stage: u8,
    depth: usize,
    parent: Option<usize>,
    action_name: String,
    action_span: String,
}

struct InitCollector {
    states: Vec<Arc<StateMut>>,
}

impl StateFunctor for InitCollector {
    fn add_state(&mut self, state: Arc<StateMut>) -> VResult<()> {
        self.states.push(state);
        Ok(())
    }
}

struct NextCollector {
    tool: Tool,
    items: Vec<(String, String, Arc<StateMut>)>,
}

impl NextStateFunctor for NextCollector {
    fn add_next(
        &mut self,
        _current: &State,
        action: &Action,
        successor: Arc<StateMut>,
    ) -> VResult<()> {
        let name = tla_intern::text_of(action.name)
            .map_or_else(|| "UnnamedAction".to_string(), |s| s.to_string());
        let loc = self.tool.sema.location(action.display_node()).to_string();
        let span = if loc.is_empty() { "-".to_string() } else { loc };
        self.items.push((name, span, successor));
        Ok(())
    }
}

pub fn search_witness(tool: &Tool, cfg: &WitnessConfig) -> Result<WitnessReport, String> {
    let started = Instant::now();
    if cfg.waypoints.is_empty() {
        return Err("Error: --tlcrs-witness requires at least one waypoint predicate.".to_string());
    }
    if cfg.waypoints.len() > MAX_WITNESS_WAYPOINTS {
        return Err(format!(
            "Error: --tlcrs-witness accepts at most {MAX_WITNESS_WAYPOINTS} waypoints (got {}).",
            cfg.waypoints.len()
        ));
    }

    let preds = resolve_waypoints(tool, &cfg.waypoints)?;
    let target_stage = preds.len() as u8;
    let var_names: Vec<String> = {
        let spec = lock(&tool.spec);
        spec.variables
            .iter()
            .map(|&vid| tool.sema.name(vid).to_string())
            .collect()
    };

    let mut visited: HashMap<(u64, u8), Vec<Arc<StateMut>>> = HashMap::new();
    let mut nodes: Vec<WitnessNode> = Vec::new();
    let mut queue: VecDeque<usize> = VecDeque::new();
    let mut generated_states = 0u64;
    let mut max_depth_reached = 0usize;
    let mut truncated = false;
    let mut truncation_reason: Option<String> = None;

    let mut init_collector = InitCollector { states: Vec::new() };
    tool.get_init_states(&mut init_collector)
        .map_err(|err| err.message.clone())?;

    for raw in init_collector.states {
        generated_states += 1;
        let state_enum = State::Mut(Arc::clone(&raw));
        if !tool.is_good_state(&state_enum) {
            return Err("Error: initial state did not assign all variables.".to_string());
        }
        if !tool
            .is_in_model(&state_enum)
            .map_err(|err| err.message.clone())?
        {
            mark_truncated(&mut truncated, &mut truncation_reason, "state_constraint");
            continue;
        }
        raw.deep_normalize().map_err(|err| err.message.clone())?;
        let fp = raw
            .fingerprint_plain(&tool.fp64)
            .map_err(|err| err.message.clone())?;
        let stage = advance_stage(tool, &preds, &state_enum, 0)?;
        if is_visited(&visited, fp, stage, &raw) {
            continue;
        }
        if cfg.max_states.is_some_and(|cap| nodes.len() >= cap) {
            mark_truncated(&mut truncated, &mut truncation_reason, "max_states");
            break;
        }
        visited
            .entry((fp, stage))
            .or_default()
            .push(Arc::clone(&raw));
        let idx = nodes.len();
        nodes.push(WitnessNode {
            state: raw,
            stage,
            depth: 0,
            parent: None,
            action_name: "<Init>".to_string(),
            action_span: "-".to_string(),
        });
        queue.push_back(idx);
        if stage == target_stage {
            let steps = reconstruct_trace(&nodes, idx, &var_names, &cfg.waypoints)?;
            return Ok(WitnessReport {
                verdict: WitnessVerdict::Found,
                why: format!(
                    "Reached all {} waypoint(s) in order at depth 0.",
                    cfg.waypoints.len()
                ),
                waypoints: cfg.waypoints.clone(),
                steps,
                distinct_product_states: nodes.len(),
                generated_states,
                max_depth_reached,
                queue_remaining: queue.len(),
                truncated,
                truncation_reason,
                elapsed_ms: started.elapsed().as_millis(),
            });
        }
    }

    'bfs: while let Some(cur_idx) = queue.pop_front() {
        if let Some(secs) = cfg.max_time_secs {
            if started.elapsed().as_secs() >= secs {
                queue.push_front(cur_idx);
                mark_truncated(&mut truncated, &mut truncation_reason, "max_time");
                break;
            }
        }
        let (cur_state, cur_stage, cur_depth) = {
            let node = &nodes[cur_idx];
            (Arc::clone(&node.state), node.stage, node.depth)
        };
        if cur_depth > max_depth_reached {
            max_depth_reached = cur_depth;
        }

        let cur_enum = State::Mut(Arc::clone(&cur_state));
        let mut next_collector = NextCollector {
            tool: Arc::clone(tool),
            items: Vec::new(),
        };
        tool.get_next_states(&mut next_collector, &cur_enum)
            .map_err(|err| err.message.clone())?;

        for (action_name, action_span, succ) in next_collector.items {
            generated_states += 1;
            let succ_enum = State::Mut(Arc::clone(&succ));
            if !tool.is_good_state(&succ_enum) {
                return Err("Error: successor state did not assign all variables.".to_string());
            }
            if !tool
                .is_in_model(&succ_enum)
                .map_err(|err| err.message.clone())?
            {
                mark_truncated(&mut truncated, &mut truncation_reason, "state_constraint");
                continue;
            }
            if !tool
                .is_in_actions(&cur_enum, &succ_enum)
                .map_err(|err| err.message.clone())?
            {
                mark_truncated(&mut truncated, &mut truncation_reason, "action_constraint");
                continue;
            }
            let next_depth = cur_depth + 1;
            if cfg.max_depth.is_some_and(|lim| next_depth > lim) {
                mark_truncated(&mut truncated, &mut truncation_reason, "max_depth");
                continue;
            }
            succ.deep_normalize().map_err(|err| err.message.clone())?;
            let fp = succ
                .fingerprint_plain(&tool.fp64)
                .map_err(|err| err.message.clone())?;
            let next_stage = advance_stage(tool, &preds, &succ_enum, cur_stage)?;
            if is_visited(&visited, fp, next_stage, &succ) {
                continue;
            }
            if cfg.max_states.is_some_and(|cap| nodes.len() >= cap) {
                mark_truncated(&mut truncated, &mut truncation_reason, "max_states");
                break 'bfs;
            }
            if next_depth > max_depth_reached {
                max_depth_reached = next_depth;
            }
            visited
                .entry((fp, next_stage))
                .or_default()
                .push(Arc::clone(&succ));
            let next_idx = nodes.len();
            nodes.push(WitnessNode {
                state: succ,
                stage: next_stage,
                depth: next_depth,
                parent: Some(cur_idx),
                action_name,
                action_span,
            });
            queue.push_back(next_idx);
            if next_stage == target_stage {
                let steps = reconstruct_trace(&nodes, next_idx, &var_names, &cfg.waypoints)?;
                return Ok(WitnessReport {
                    verdict: WitnessVerdict::Found,
                    why: format!(
                        "Reached all {} waypoint(s) in order at depth {next_depth}.",
                        cfg.waypoints.len()
                    ),
                    waypoints: cfg.waypoints.clone(),
                    steps,
                    distinct_product_states: nodes.len(),
                    generated_states,
                    max_depth_reached,
                    queue_remaining: queue.len(),
                    truncated,
                    truncation_reason,
                    elapsed_ms: started.elapsed().as_millis(),
                });
            }
        }
    }

    let (verdict, why) = if !truncated && queue.is_empty() {
        (
            WitnessVerdict::UnreachableExhaustive,
            format!(
                "Explored all {} reachable product state(s) without satisfying waypoint sequence.",
                nodes.len()
            ),
        )
    } else {
        let reason = truncation_reason.as_deref().unwrap_or("bounded_search");
        (
            WitnessVerdict::InconclusiveBounded,
            format!(
                "Search stopped before exhaustion ({reason}); waypoint reachability is unknown."
            ),
        )
    };

    Ok(WitnessReport {
        verdict,
        why,
        waypoints: cfg.waypoints.clone(),
        steps: Vec::new(),
        distinct_product_states: nodes.len(),
        generated_states,
        max_depth_reached,
        queue_remaining: queue.len(),
        truncated,
        truncation_reason,
        elapsed_ms: started.elapsed().as_millis(),
    })
}

fn mark_truncated(truncated: &mut bool, reason: &mut Option<String>, tag: &str) {
    *truncated = true;
    if reason.is_none() {
        *reason = Some(tag.to_string());
    }
}

fn resolve_waypoints(tool: &Tool, names: &[String]) -> Result<Vec<WaypointPred>, String> {
    let mut out = Vec::with_capacity(names.len());
    for name in names {
        match tool.defn_named(name) {
            Some(Obj::Node(def)) if tool.sema.is_op_def(def) => {
                if tool.sema.arity(def) != 0 {
                    return Err(format!(
                        "Error: waypoint '{name}' must take 0 arguments (got {}).",
                        tool.sema.arity(def)
                    ));
                }
                let level = tool.sema.node(def).lvl.level;
                if level > VARIABLE_LEVEL {
                    return Err(format!(
                        "Error: waypoint '{name}' must be a constant or state predicate (level <= {VARIABLE_LEVEL}, got {level})."
                    ));
                }
                let body = tool.sema.op_def(def).body;
                let tok = tool.name_tok(def);
                out.push(WaypointPred::Action(Action::named(
                    body,
                    Context::empty(),
                    def,
                    tok,
                )));
            }
            Some(Obj::Value(Value::Bool(flag))) => out.push(WaypointPred::Const(flag)),
            Some(_) => {
                return Err(format!(
                    "Error: waypoint '{name}' does not evaluate to a boolean state predicate."
                ));
            }
            None => {
                return Err(format!(
                    "Error: waypoint predicate '{name}' is not defined in module."
                ));
            }
        }
    }
    Ok(out)
}

fn advance_stage(
    tool: &Tool,
    preds: &[WaypointPred],
    state: &State,
    mut stage: u8,
) -> Result<u8, String> {
    while (stage as usize) < preds.len() {
        let matched = match &preds[stage as usize] {
            WaypointPred::Const(flag) => *flag,
            WaypointPred::Action(action) => tool
                .is_valid_in(action, state)
                .map_err(|err| err.message.clone())?,
        };
        if !matched {
            break;
        }
        stage += 1;
    }
    Ok(stage)
}

fn is_visited(
    visited: &HashMap<(u64, u8), Vec<Arc<StateMut>>>,
    fp: u64,
    stage: u8,
    candidate: &StateMut,
) -> bool {
    let Some(bucket) = visited.get(&(fp, stage)) else {
        return false;
    };
    bucket
        .iter()
        .any(|existing| states_equal(existing, candidate))
}

fn states_equal(a: &StateMut, b: &StateMut) -> bool {
    a.with_values(|va| {
        b.with_values(|vb| {
            if va.len() != vb.len() {
                return false;
            }
            for (sa, sb) in va.iter().zip(vb.iter()) {
                match (sa, sb) {
                    (Some(xa), Some(xb)) => match xa.equals(xb) {
                        Ok(true) => {}
                        _ => return false,
                    },
                    (None, None) => {}
                    _ => return false,
                }
            }
            true
        })
    })
}

fn reconstruct_trace(
    nodes: &[WitnessNode],
    goal_idx: usize,
    var_names: &[String],
    waypoints: &[String],
) -> Result<Vec<WitnessStep>, String> {
    let mut chain = Vec::new();
    let mut cur = Some(goal_idx);
    while let Some(idx) = cur {
        chain.push(idx);
        cur = nodes[idx].parent;
    }
    chain.reverse();

    let mut steps = Vec::with_capacity(chain.len());
    let mut prev_vals: Vec<String> = Vec::new();
    let mut prev_stage = 0usize;

    for (pos, idx) in chain.into_iter().enumerate() {
        let node = &nodes[idx];
        let cur_vals = format_state_values(&node.state, var_names.len())?;
        let mut changes = Vec::new();
        for (vi, vname) in var_names.iter().enumerate() {
            if pos == 0 || prev_vals.get(vi) != cur_vals.get(vi) {
                changes.push((vname.clone(), cur_vals[vi].clone()));
            }
        }
        let stage = node.stage as usize;
        let matched_waypoints = if stage > prev_stage {
            waypoints[prev_stage..stage].to_vec()
        } else {
            Vec::new()
        };
        steps.push(WitnessStep {
            step: pos + 1,
            action: node.action_name.clone(),
            span: node.action_span.clone(),
            stage,
            matched_waypoints,
            changes,
        });
        prev_vals = cur_vals;
        prev_stage = stage;
    }
    Ok(steps)
}

fn format_state_values(state: &StateMut, var_count: usize) -> Result<Vec<String>, String> {
    let mut out = Vec::with_capacity(var_count);
    for loc in 0..var_count {
        let text = match state.value_at(loc) {
            Some(val) => val.text().map_err(|err| err.message.clone())?,
            None => "null".to_string(),
        };
        out.push(text);
    }
    Ok(out)
}
