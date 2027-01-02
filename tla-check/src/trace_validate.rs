use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Instant;

use tla_eval::action::Action;
use tla_eval::lock::lock;
use tla_eval::state::{State, StateMut};
use tla_eval::tool::{NextStateFunctor, StateFunctor, Tool};
use tla_value::error::VResult;

pub use crate::trace_validate_match::{
    collect_invariant_vars, matches_bindings, states_equal, GuardFailure, TraceEvent,
    TraceValidateConfig, TraceValidateReport, TraceValue, TraceVerdict, DEFAULT_MAX_FRONTIER,
    HARD_MAX_EXPANSIONS_PER_STEP, HARD_MAX_FRONTIER, HARD_MAX_SILENT_DEPTH,
    HARD_MAX_TOTAL_EXPANSIONS,
};
use crate::trace_validate_match::{early_refusal, Frontier, InsertResult};

const MAX_GUARD_FAILURES: usize = 8;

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

fn mark_truncated(truncated: &mut bool, reason: &mut Option<String>, tag: &str) {
    *truncated = true;
    if reason.is_none() {
        *reason = Some(tag.to_string());
    }
}

fn push_failure(list: &mut Vec<GuardFailure>, failure: GuardFailure) {
    if list.len() < MAX_GUARD_FAILURES {
        list.push(failure);
    }
}

fn check_invariants(
    tool: &Tool,
    invariants: &[(Action, String)],
    state_enum: &State,
) -> Result<Option<String>, String> {
    for (act, inv_name) in invariants {
        if !tool
            .is_valid_in(act, state_enum)
            .map_err(|err| err.message.clone())?
        {
            return Ok(Some(inv_name.clone()));
        }
    }
    Ok(None)
}

pub fn validate_trace(
    tool: &Tool,
    events: &[TraceEvent],
    cfg: &TraceValidateConfig,
) -> Result<TraceValidateReport, String> {
    let started = Instant::now();
    let cfg = cfg.clamped();
    let total_steps = events.len();

    let (has_temporal, var_names, invariants) = {
        let spec = lock(&tool.spec);
        let has_t = !spec.temporals.is_empty() || !spec.implied_temporals.is_empty();
        let vars: Vec<String> = spec
            .variables
            .iter()
            .map(|&vid| tool.sema.name(vid).to_string())
            .collect();
        let invs = spec.invariants.clone();
        (has_t, vars, invs)
    };

    if has_temporal {
        return Ok(early_refusal(
            TraceVerdict::RefusedTemporalLiveness,
            "Trace validation supports safety prefixes only; temporal/liveness properties are refused.".to_string(),
            total_steps,
            None,
            None,
            started,
        ));
    }

    if total_steps < 2 {
        return Ok(early_refusal(
            TraceVerdict::RefusedVacuousCoverage,
            format!(
                "Trace contains {total_steps} record(s); at least 2 records (Init + 1 action) are required."
            ),
            total_steps,
            None,
            None,
            started,
        ));
    }

    let mut prev_seq: Option<i128> = None;
    for (idx, ev) in events.iter().enumerate() {
        if let Some(seq) = ev.seq {
            if let Some(prev) = prev_seq {
                if seq < prev {
                    return Ok(early_refusal(
                        TraceVerdict::RefusedReorderedLog,
                        format!(
                            "Trace log is out of order at step {idx} (line {}): seq {seq} < previous seq {prev}.",
                            ev.line
                        ),
                        total_steps,
                        Some(idx),
                        Some(ev.line),
                        started,
                    ));
                }
            }
            prev_seq = Some(seq);
        }
    }

    if !cfg.dropped_fields.is_empty() {
        let inv_vars = collect_invariant_vars(tool);
        for dropped in &cfg.dropped_fields {
            for (inv_name, vars) in &inv_vars {
                if vars.iter().any(|v| v == dropped) {
                    return Ok(early_refusal(
                        TraceVerdict::RefusedUnsoundProjection,
                        format!(
                            "TRACE_UNSOUND_PROJECTION: dropped_fields omits invariant variable '{dropped}' used by '{inv_name}'."
                        ),
                        total_steps,
                        None,
                        None,
                        started,
                    ));
                }
            }
        }
    }

    let mut truncated = false;
    let mut truncation_reason: Option<String> = None;
    let mut total_expansions = 0usize;
    let mut max_frontier_seen = 0usize;

    let init_ev = &events[0];
    let mut init_failures = Vec::new();
    let mut init_collector = InitCollector { states: Vec::new() };
    tool.get_init_states(&mut init_collector)
        .map_err(|err| err.message.clone())?;

    let mut frontier = Frontier::new();
    for raw in init_collector.states {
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
        if let Some((var, expected, actual)) =
            matches_bindings(&var_names, &raw, &init_ev.bindings)?
        {
            push_failure(
                &mut init_failures,
                GuardFailure {
                    step: 0,
                    line: init_ev.line,
                    action: "Init".to_string(),
                    span: "-".to_string(),
                    detail: format!("variable '{var}' expected {expected}, got {actual}"),
                },
            );
            continue;
        }
        if let Some(inv_name) = check_invariants(tool, &invariants, &state_enum)? {
            push_failure(
                &mut init_failures,
                GuardFailure {
                    step: 0,
                    line: init_ev.line,
                    action: "Init".to_string(),
                    span: "-".to_string(),
                    detail: format!("invariant '{inv_name}' violated in initial state"),
                },
            );
            continue;
        }
        let fp = raw
            .fingerprint_plain(&tool.fp64)
            .map_err(|err| err.message.clone())?;
        if matches!(
            frontier.insert(fp, raw, cfg.max_frontier),
            InsertResult::CapExceeded
        ) {
            mark_truncated(&mut truncated, &mut truncation_reason, "max_frontier");
        }
    }

    if frontier.is_empty() {
        let verdict = if truncated {
            TraceVerdict::InconclusiveBounded
        } else {
            TraceVerdict::InvalidTrace
        };
        let why = if truncated {
            format!(
                "Step 0 (line {}) could not be decided due to truncation ({}).",
                init_ev.line,
                truncation_reason.as_deref().unwrap_or("bounded")
            )
        } else {
            format!("No initial state satisfies step 0 (line {}).", init_ev.line)
        };
        return Ok(TraceValidateReport {
            verdict,
            proof: false,
            why,
            steps_validated: 0,
            total_steps,
            max_frontier_seen,
            total_expansions,
            truncated,
            truncation_reason,
            failed_step: Some(0),
            failed_line: Some(init_ev.line),
            guard_failures: init_failures,
            elapsed_ms: started.elapsed().as_millis(),
        });
    }
    max_frontier_seen = max_frontier_seen.max(frontier.len());

    let mut steps_validated = 1usize;
    for (step_idx, ev) in events.iter().enumerate().skip(1) {
        let mut next_frontier = Frontier::new();
        let mut step_failures = Vec::new();
        let mut step_expansions = 0usize;
        let mut queue: VecDeque<(Arc<StateMut>, usize)> = frontier
            .states
            .iter()
            .map(|s| (Arc::clone(s), 0usize))
            .collect();
        let mut seen_step = Frontier::new();
        for s in &frontier.states {
            let fp = s
                .fingerprint_plain(&tool.fp64)
                .map_err(|err| err.message.clone())?;
            let _ = seen_step.insert(fp, Arc::clone(s), cfg.max_frontier);
        }

        let mut any_enabled = false;
        let mut any_action_matched = false;
        while let Some((cur, silent_depth)) = queue.pop_front() {
            if step_expansions >= cfg.max_expansions_per_step {
                mark_truncated(
                    &mut truncated,
                    &mut truncation_reason,
                    "max_expansions_per_step",
                );
                break;
            }
            if total_expansions >= cfg.max_total_expansions {
                mark_truncated(
                    &mut truncated,
                    &mut truncation_reason,
                    "max_total_expansions",
                );
                break;
            }
            step_expansions += 1;
            total_expansions += 1;

            let cur_enum = State::Mut(Arc::clone(&cur));
            let mut collector = NextCollector {
                tool: Arc::clone(tool),
                items: Vec::new(),
            };
            tool.get_next_states(&mut collector, &cur_enum)
                .map_err(|err| err.message.clone())?;

            if !collector.items.is_empty() {
                any_enabled = true;
            }

            for (action_name, action_span, succ) in collector.items {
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
                succ.deep_normalize().map_err(|err| err.message.clone())?;
                let action_ok = ev
                    .action
                    .as_deref()
                    .is_none_or(|expected| expected == action_name);
                if action_ok {
                    any_action_matched = true;
                    match matches_bindings(&var_names, &succ, &ev.bindings)? {
                        None => {
                            if let Some(inv_name) = check_invariants(tool, &invariants, &succ_enum)?
                            {
                                push_failure(
                                    &mut step_failures,
                                    GuardFailure {
                                        step: step_idx,
                                        line: ev.line,
                                        action: action_name,
                                        span: action_span,
                                        detail: format!("invariant '{inv_name}' violated"),
                                    },
                                );
                            } else {
                                let fp = succ
                                    .fingerprint_plain(&tool.fp64)
                                    .map_err(|err| err.message.clone())?;
                                if matches!(
                                    next_frontier.insert(fp, Arc::clone(&succ), cfg.max_frontier),
                                    InsertResult::CapExceeded
                                ) {
                                    mark_truncated(
                                        &mut truncated,
                                        &mut truncation_reason,
                                        "max_frontier",
                                    );
                                }
                            }
                        }
                        Some((var, expected, actual)) => {
                            push_failure(
                                &mut step_failures,
                                GuardFailure {
                                    step: step_idx,
                                    line: ev.line,
                                    action: action_name,
                                    span: action_span,
                                    detail: format!(
                                        "variable '{var}' expected {expected}, got {actual}"
                                    ),
                                },
                            );
                        }
                    }
                }
                if silent_depth < cfg.max_silent_depth {
                    let fp = succ
                        .fingerprint_plain(&tool.fp64)
                        .map_err(|err| err.message.clone())?;
                    if matches!(
                        seen_step.insert(fp, Arc::clone(&succ), cfg.max_frontier),
                        InsertResult::Added
                    ) {
                        queue.push_back((succ, silent_depth + 1));
                    }
                }
            }
        }

        if next_frontier.is_empty() {
            if !any_enabled {
                push_failure(
                    &mut step_failures,
                    GuardFailure {
                        step: step_idx,
                        line: ev.line,
                        action: ev.action.clone().unwrap_or_else(|| "Next".to_string()),
                        span: "-".to_string(),
                        detail: "no action enabled from current frontier".to_string(),
                    },
                );
            } else if !any_action_matched {
                if let Some(expected) = &ev.action {
                    push_failure(
                        &mut step_failures,
                        GuardFailure {
                            step: step_idx,
                            line: ev.line,
                            action: expected.clone(),
                            span: "-".to_string(),
                            detail: format!(
                                "action '{expected}' not enabled from current frontier"
                            ),
                        },
                    );
                }
            }
            let verdict = if truncated {
                TraceVerdict::InconclusiveBounded
            } else {
                TraceVerdict::InvalidTrace
            };
            let why = if truncated {
                format!(
                    "Step {step_idx} (line {}) inconclusive due to truncation ({}).",
                    ev.line,
                    truncation_reason.as_deref().unwrap_or("bounded")
                )
            } else {
                format!(
                    "No valid transition matches step {step_idx} (line {}).",
                    ev.line
                )
            };
            return Ok(TraceValidateReport {
                verdict,
                proof: false,
                why,
                steps_validated,
                total_steps,
                max_frontier_seen,
                total_expansions,
                truncated,
                truncation_reason,
                failed_step: Some(step_idx),
                failed_line: Some(ev.line),
                guard_failures: step_failures,
                elapsed_ms: started.elapsed().as_millis(),
            });
        }

        frontier = next_frontier;
        max_frontier_seen = max_frontier_seen.max(frontier.len());
        steps_validated = step_idx + 1;
    }

    Ok(TraceValidateReport {
        verdict: TraceVerdict::ValidPrefix,
        proof: false,
        why: format!(
            "Validated {steps_validated}/{total_steps} trace steps as a valid safety prefix (proof=no)."
        ),
        steps_validated,
        total_steps,
        max_frontier_seen,
        total_expansions,
        truncated,
        truncation_reason,
        failed_step: None,
        failed_line: None,
        guard_failures: Vec::new(),
        elapsed_ms: started.elapsed().as_millis(),
    })
}
