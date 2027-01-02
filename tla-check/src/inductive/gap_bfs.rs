use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Instant;

use tla_eval::action::Action;
use tla_eval::lock::lock;
use tla_eval::state::{State, StateMut};
use tla_eval::tool::{NextStateFunctor, StateFunctor, Tool};
use tla_value::error::VResult;
use tla_value::{MVPerm, OrdinalSymmetry, Value};

use super::gap::{GapConfig, GapStep};

pub(super) enum BfsOutcome {
    Reachable,
    Completed,
    Error(String),
}

pub(super) struct GapBfsInput<'a> {
    pub(super) invariant_name: &'a str,
    pub(super) var_names: &'a [String],
    pub(super) symmetry_active: bool,
    pub(super) cfg: &'a GapConfig,
    pub(super) started: Instant,
}

pub(super) struct GapBfsResult {
    pub(super) status: BfsOutcome,
    pub(super) steps: Vec<GapStep>,
    pub(super) distinct_states: usize,
    pub(super) generated_states: u64,
    pub(super) max_depth_reached: usize,
    pub(super) queue_remaining: usize,
    pub(super) truncated: bool,
    pub(super) truncation_reasons: Vec<String>,
    pub(super) canonical_orbit_checked: bool,
}

struct GapNode {
    state: Arc<StateMut>,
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

pub(super) fn run_gap_bfs(tool: &Tool, input: &GapBfsInput<'_>) -> GapBfsResult {
    let (target_inv, perms, ordinal_sym) = {
        let spec = lock(&tool.spec);
        let inv = spec
            .invariants
            .iter()
            .find(|(_, name)| name == input.invariant_name)
            .map(|(act, _)| act.clone());
        (inv, spec.perms.clone(), spec.ordinal_sym.clone())
    };
    let Some(inv_act) = target_inv else {
        return err_result(
            format!("Invariant {} not found in Tool.", input.invariant_name),
            0,
            0,
        );
    };
    let sym = SymCtx {
        active: input.symmetry_active,
        perms: perms.as_deref(),
        ordinal_sym: ordinal_sym.as_ref(),
    };

    let mut visited: HashMap<u64, Vec<Arc<StateMut>>> = HashMap::new();
    let mut nodes: Vec<GapNode> = Vec::new();
    let mut queue: VecDeque<usize> = VecDeque::new();
    let mut generated_states = 0u64;
    let mut max_depth_reached = 0usize;
    let mut truncated = false;
    let mut truncation_reasons = Vec::new();

    let mut init_collector = InitCollector { states: Vec::new() };
    if let Err(err) = tool.get_init_states(&mut init_collector) {
        return err_result(err.message.clone(), 0, 0);
    }

    for raw in init_collector.states {
        generated_states += 1;
        let state_enum = State::Mut(Arc::clone(&raw));
        if !tool.is_good_state(&state_enum) {
            return err_result(
                "Initial state did not assign all variables.".to_string(),
                nodes.len(),
                generated_states,
            );
        }
        match tool.is_in_model(&state_enum) {
            Ok(true) => {}
            Ok(false) => {
                mark_trunc(&mut truncated, &mut truncation_reasons, "state_constraint");
                continue;
            }
            Err(err) => return err_result(err.message.clone(), nodes.len(), generated_states),
        }
        if let Err(err) = raw.deep_normalize() {
            return err_result(err.message.clone(), nodes.len(), generated_states);
        }
        let fp = match orbit_fingerprint(tool, &raw, &sym) {
            Ok(v) => v,
            Err(err) => return err_result(err.message.clone(), nodes.len(), generated_states),
        };
        match is_visited(&visited, fp, &raw, &sym) {
            Ok(true) => continue,
            Ok(false) => {}
            Err(err) => return err_result(err.message.clone(), nodes.len(), generated_states),
        }
        if nodes.len() >= input.cfg.max_states {
            mark_trunc(&mut truncated, &mut truncation_reasons, "max_states");
            break;
        }
        visited.entry(fp).or_default().push(Arc::clone(&raw));
        let idx = nodes.len();
        nodes.push(GapNode {
            state: raw,
            depth: 0,
            parent: None,
            action_name: "<Init>".to_string(),
            action_span: "-".to_string(),
        });
        queue.push_back(idx);
        match tool.is_valid_in(&inv_act, &state_enum) {
            Ok(true) => {}
            Ok(false) => {
                let steps = reconstruct_steps(&nodes, idx, input.var_names);
                return GapBfsResult {
                    status: BfsOutcome::Reachable,
                    steps,
                    distinct_states: nodes.len(),
                    generated_states,
                    max_depth_reached,
                    queue_remaining: queue.len(),
                    truncated,
                    truncation_reasons,
                    canonical_orbit_checked: true,
                };
            }
            Err(err) => return err_result(err.message.clone(), nodes.len(), generated_states),
        }
    }

    'bfs: while let Some(cur_idx) = queue.pop_front() {
        if let Some(secs) = input.cfg.max_time_secs {
            if input.started.elapsed().as_secs() >= secs {
                queue.push_front(cur_idx);
                mark_trunc(&mut truncated, &mut truncation_reasons, "max_time");
                break;
            }
        }
        let (cur_state, cur_depth) = {
            let n = &nodes[cur_idx];
            (Arc::clone(&n.state), n.depth)
        };
        if cur_depth > max_depth_reached {
            max_depth_reached = cur_depth;
        }
        let cur_enum = State::Mut(Arc::clone(&cur_state));
        let mut next_collector = NextCollector {
            tool: Arc::clone(tool),
            items: Vec::new(),
        };
        if let Err(err) = tool.get_next_states(&mut next_collector, &cur_enum) {
            return err_result(err.message.clone(), nodes.len(), generated_states);
        }

        for (action_name, action_span, succ) in next_collector.items {
            generated_states += 1;
            let succ_enum = State::Mut(Arc::clone(&succ));
            if !tool.is_good_state(&succ_enum) {
                return err_result(
                    "Successor state did not assign all variables.".to_string(),
                    nodes.len(),
                    generated_states,
                );
            }
            match tool.is_in_model(&succ_enum) {
                Ok(true) => {}
                Ok(false) => {
                    mark_trunc(&mut truncated, &mut truncation_reasons, "state_constraint");
                    continue;
                }
                Err(err) => return err_result(err.message.clone(), nodes.len(), generated_states),
            }
            match tool.is_in_actions(&cur_enum, &succ_enum) {
                Ok(true) => {}
                Ok(false) => {
                    mark_trunc(&mut truncated, &mut truncation_reasons, "action_constraint");
                    continue;
                }
                Err(err) => return err_result(err.message.clone(), nodes.len(), generated_states),
            }
            let next_depth = cur_depth + 1;
            if input.cfg.max_depth.is_some_and(|lim| next_depth > lim) {
                mark_trunc(&mut truncated, &mut truncation_reasons, "max_depth");
                continue;
            }
            if let Err(err) = succ.deep_normalize() {
                return err_result(err.message.clone(), nodes.len(), generated_states);
            }
            let inv_ok = match tool.is_valid_in(&inv_act, &succ_enum) {
                Ok(v) => v,
                Err(err) => return err_result(err.message.clone(), nodes.len(), generated_states),
            };
            if !inv_ok {
                let next_idx = nodes.len();
                nodes.push(GapNode {
                    state: succ,
                    depth: next_depth,
                    parent: Some(cur_idx),
                    action_name,
                    action_span,
                });
                let steps = reconstruct_steps(&nodes, next_idx, input.var_names);
                return GapBfsResult {
                    status: BfsOutcome::Reachable,
                    steps,
                    distinct_states: nodes.len(),
                    generated_states,
                    max_depth_reached: max_depth_reached.max(next_depth),
                    queue_remaining: queue.len(),
                    truncated,
                    truncation_reasons,
                    canonical_orbit_checked: true,
                };
            }
            let fp = match orbit_fingerprint(tool, &succ, &sym) {
                Ok(v) => v,
                Err(err) => return err_result(err.message.clone(), nodes.len(), generated_states),
            };
            match is_visited(&visited, fp, &succ, &sym) {
                Ok(true) => continue,
                Ok(false) => {}
                Err(err) => return err_result(err.message.clone(), nodes.len(), generated_states),
            }
            if nodes.len() >= input.cfg.max_states {
                mark_trunc(&mut truncated, &mut truncation_reasons, "max_states");
                break 'bfs;
            }
            if next_depth > max_depth_reached {
                max_depth_reached = next_depth;
            }
            visited.entry(fp).or_default().push(Arc::clone(&succ));
            let next_idx = nodes.len();
            nodes.push(GapNode {
                state: succ,
                depth: next_depth,
                parent: Some(cur_idx),
                action_name,
                action_span,
            });
            queue.push_back(next_idx);
        }
    }

    GapBfsResult {
        status: BfsOutcome::Completed,
        steps: Vec::new(),
        distinct_states: nodes.len(),
        generated_states,
        max_depth_reached,
        queue_remaining: queue.len(),
        truncated,
        truncation_reasons,
        canonical_orbit_checked: true,
    }
}

struct SymCtx<'a> {
    active: bool,
    perms: Option<&'a [MVPerm]>,
    ordinal_sym: Option<&'a OrdinalSymmetry>,
}

fn orbit_fingerprint(tool: &Tool, state: &Arc<StateMut>, sym: &SymCtx<'_>) -> VResult<u64> {
    if !sym.active {
        return state.fingerprint_plain(&tool.fp64);
    }
    if let Some(ord) = sym.ordinal_sym {
        if !ord.is_trivial() {
            return state.with_values(|slots| ord.fingerprint_slots(&tool.fp64, slots));
        }
    }
    let Some(perms) = sym.perms else {
        return state.fingerprint_plain(&tool.fp64);
    };
    if perms.is_empty() {
        return state.fingerprint_plain(&tool.fp64);
    }
    state.with_values(|slots| {
        let mut min_vals: Vec<Value> = slots
            .iter()
            .map(|s| s.as_ref().cloned().unwrap_or(Value::Null))
            .collect();
        for perm in perms {
            let mut cand = Vec::with_capacity(slots.len());
            let mut cmp = 0;
            let mut better = false;
            for (j, slot) in slots.iter().enumerate() {
                let orig = slot.as_ref().unwrap_or(&Value::Null);
                let p_opt = orig.permute_opt(perm)?;
                let c_ref = p_opt.as_ref().unwrap_or(orig);
                if cmp == 0 {
                    cmp = c_ref.compare_to(&min_vals[j])?;
                    if cmp > 0 {
                        break;
                    }
                    if cmp < 0 {
                        better = true;
                    }
                }
                cand.push(p_opt.unwrap_or_else(|| orig.clone()));
            }
            if better && cand.len() == slots.len() {
                min_vals = cand;
            }
        }
        let mut fp = tool.fp64.new_fp();
        for v in &min_vals {
            fp = v.fingerprint(&tool.fp64, fp)?;
        }
        Ok(fp)
    })
}

fn is_visited(
    visited: &HashMap<u64, Vec<Arc<StateMut>>>,
    fp: u64,
    cand: &Arc<StateMut>,
    sym: &SymCtx<'_>,
) -> VResult<bool> {
    let Some(bucket) = visited.get(&fp) else {
        return Ok(false);
    };
    for existing in bucket {
        if states_in_same_orbit(existing, cand, sym)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn states_in_same_orbit(a: &Arc<StateMut>, b: &Arc<StateMut>, sym: &SymCtx<'_>) -> VResult<bool> {
    if Arc::ptr_eq(a, b) {
        return Ok(true);
    }
    let direct = a.with_values(|sa| b.with_values(|sb| slots_equal(sa, sb)))?;
    if direct || !sym.active {
        return Ok(direct);
    }
    if let Some(ord) = sym.ordinal_sym {
        if !ord.is_trivial() {
            let ca = a.with_values(|sa| ord.canonicalize_slots(sa))?;
            let cb = b.with_values(|sb| ord.canonicalize_slots(sb))?;
            return values_equal(&ca, &cb);
        }
    }
    let Some(perms) = sym.perms else {
        return Ok(false);
    };
    b.with_values(|sb| {
        for perm in perms {
            if perm.is_identity() {
                continue;
            }
            let eq = a.with_values(|sa| -> VResult<bool> {
                if sa.len() != sb.len() {
                    return Ok(false);
                }
                for (va, vb) in sa.iter().zip(sb.iter()) {
                    let Some(oa) = va.as_ref() else {
                        if vb.is_some() {
                            return Ok(false);
                        }
                        continue;
                    };
                    let Some(ob) = vb.as_ref() else {
                        return Ok(false);
                    };
                    let p_opt = oa.permute_opt(perm)?;
                    let pa = p_opt.as_ref().unwrap_or(oa);
                    if !pa.equals(ob)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            })?;
            if eq {
                return Ok(true);
            }
        }
        Ok(false)
    })
}

fn slots_equal(a: &[Option<Value>], b: &[Option<Value>]) -> VResult<bool> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (va, vb) in a.iter().zip(b.iter()) {
        match (va, vb) {
            (Some(x), Some(y)) => {
                if !x.equals(y)? {
                    return Ok(false);
                }
            }
            (None, None) => {}
            _ => return Ok(false),
        }
    }
    Ok(true)
}

fn values_equal(a: &[Value], b: &[Value]) -> VResult<bool> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (x, y) in a.iter().zip(b.iter()) {
        if !x.equals(y)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn reconstruct_steps(nodes: &[GapNode], end_idx: usize, var_names: &[String]) -> Vec<GapStep> {
    let mut chain = Vec::new();
    let mut cur = Some(end_idx);
    while let Some(idx) = cur {
        chain.push(idx);
        cur = nodes[idx].parent;
    }
    chain.reverse();
    let mut steps = Vec::with_capacity(chain.len());
    let mut prev: Option<Vec<String>> = None;
    for (step_num, idx) in chain.into_iter().enumerate() {
        let node = &nodes[idx];
        let vals = snapshot_values(&node.state, var_names.len());
        let mut changes = Vec::new();
        for (i, name) in var_names.iter().enumerate() {
            let v = vals.get(i).cloned().unwrap_or_else(|| "null".to_string());
            let changed = match &prev {
                None => true,
                Some(p) => p.get(i).map(String::as_str) != Some(v.as_str()),
            };
            if changed {
                changes.push((name.clone(), v));
            }
        }
        steps.push(GapStep {
            step: step_num,
            action: node.action_name.clone(),
            span: node.action_span.clone(),
            changes,
        });
        prev = Some(vals);
    }
    steps
}

fn snapshot_values(state: &Arc<StateMut>, count: usize) -> Vec<String> {
    state
        .with_values(|slots| -> VResult<Vec<String>> {
            let mut out = Vec::with_capacity(count);
            for i in 0..count {
                let text = match slots.get(i).and_then(Option::as_ref) {
                    Some(v) => v.ppr()?,
                    None => "null".to_string(),
                };
                out.push(text);
            }
            Ok(out)
        })
        .unwrap_or_default()
}

fn mark_trunc(truncated: &mut bool, reasons: &mut Vec<String>, reason: &str) {
    *truncated = true;
    if !reasons.iter().any(|r| r == reason) {
        reasons.push(reason.to_string());
    }
}

fn err_result(msg: String, distinct_states: usize, generated_states: u64) -> GapBfsResult {
    GapBfsResult {
        status: BfsOutcome::Error(msg),
        steps: Vec::new(),
        distinct_states,
        generated_states,
        max_depth_reached: 0,
        queue_remaining: 0,
        truncated: true,
        truncation_reasons: vec!["bfs_error".to_string()],
        canonical_orbit_checked: false,
    }
}
