use std::fmt::Write as _;

use tla_check::witness_waypoints::{WitnessReport, WitnessStep, WitnessVerdict};

use crate::blueprint_cmd::estimate_tokens;
use crate::llm::json::json_escape;

pub const STEP_DELTA_TOKEN_BUDGET: usize = 300;
pub const SCHEMA_WITNESS: &str = "tlcrs.witness.v1";
pub const EXIT_WITNESS_INCONCLUSIVE: i32 = 7;
pub const EXIT_WITNESS_UNREACHABLE: i32 = 8;

#[derive(Clone, Copy)]
struct StepCaps {
    include_span: bool,
    max_changes: usize,
    max_val_chars: usize,
}

pub fn render_witness_json(module: &str, report: &WitnessReport, exit: i32, full: bool) -> String {
    let (step_delta_json, step_delta_truncated) = build_step_delta(&report.steps, full);
    let exhaustive = report.verdict == WitnessVerdict::UnreachableExhaustive;

    let mut out = String::with_capacity(512 + step_delta_json.len());
    out.push('{');
    push_str_kv(&mut out, "schema", SCHEMA_WITNESS, true);
    push_str_kv(&mut out, "verdict", report.verdict.as_str(), true);
    let _ = write!(
        out,
        "\"exit\":{},\"proof\":false,\"exhaustive\":{},\"truncated\":{},",
        exit, exhaustive, report.truncated
    );
    match &report.truncation_reason {
        Some(reason) => push_str_kv(&mut out, "truncation_reason", reason, true),
        None => out.push_str("\"truncation_reason\":null,"),
    }
    let _ = write!(out, "\"step_delta_truncated\":{},", step_delta_truncated);
    push_str_kv(&mut out, "module", module, true);
    out.push_str("\"waypoints\":[");
    for (idx, wp) in report.waypoints.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let _ = write!(out, "\"{}\"", json_escape(wp));
    }
    out.push_str("],");
    push_str_kv(&mut out, "why", &report.why, true);
    let _ = write!(
        out,
        "\"metrics\":{{\"distinct_product_states\":{},\"generated_states\":{},\"max_depth_reached\":{},\"queue_remaining\":{},\"total_steps\":{},\"elapsed_ms\":{}}},",
        report.distinct_product_states,
        report.generated_states,
        report.max_depth_reached,
        report.queue_remaining,
        report.steps.len(),
        report.elapsed_ms
    );
    let _ = writeln!(out, "\"step_delta\":{step_delta_json}}}");
    out
}

pub fn render_witness_error_json(code: &str, exit: i32, message: &str) -> String {
    let mut out = String::with_capacity(256);
    out.push('{');
    push_str_kv(&mut out, "schema", SCHEMA_WITNESS, true);
    push_str_kv(&mut out, "verdict", code, true);
    let _ = write!(out, "\"exit\":{},\"proof\":false,", exit);
    push_str_kv(&mut out, "error", message, false);
    out.push_str("}\n");
    out
}

fn build_step_delta(steps: &[WitnessStep], full: bool) -> (String, bool) {
    if steps.is_empty() {
        return ("[]".to_string(), false);
    }
    let full_caps = StepCaps {
        include_span: true,
        max_changes: usize::MAX,
        max_val_chars: usize::MAX,
    };
    let all_rendered = render_steps(steps, full_caps);
    if full || estimate_tokens(&all_rendered) <= STEP_DELTA_TOKEN_BUDGET {
        return (all_rendered, false);
    }

    let key_steps = select_key_steps(steps);
    let schedules: &[(bool, usize, usize)] = &[
        (true, usize::MAX, usize::MAX),
        (false, usize::MAX, usize::MAX),
        (false, 4, 32),
        (false, 2, 24),
        (false, 1, 20),
        (false, 0, 0),
    ];
    for &(include_span, max_changes, max_val_chars) in schedules {
        let caps = StepCaps {
            include_span,
            max_changes,
            max_val_chars,
        };
        let rendered = render_steps(&key_steps, caps);
        if estimate_tokens(&rendered) <= STEP_DELTA_TOKEN_BUDGET {
            return (rendered, true);
        }
    }

    if steps.len() >= 2 {
        let ends = [steps[0].clone(), steps[steps.len() - 1].clone()];
        for max_changes in [1usize, 0usize] {
            let rendered = render_steps(
                &ends,
                StepCaps {
                    include_span: false,
                    max_changes,
                    max_val_chars: 16,
                },
            );
            if estimate_tokens(&rendered) <= STEP_DELTA_TOKEN_BUDGET {
                return (rendered, true);
            }
        }
    }

    let last_only = render_steps(
        &[steps[steps.len() - 1].clone()],
        StepCaps {
            include_span: false,
            max_changes: 0,
            max_val_chars: 0,
        },
    );
    if estimate_tokens(&last_only) <= STEP_DELTA_TOKEN_BUDGET {
        return (last_only, true);
    }
    ("[]".to_string(), true)
}

fn select_key_steps(steps: &[WitnessStep]) -> Vec<WitnessStep> {
    let last_idx = steps.len().saturating_sub(1);
    steps
        .iter()
        .enumerate()
        .filter(|(idx, step)| *idx == 0 || *idx == last_idx || !step.matched_waypoints.is_empty())
        .map(|(_, step)| step.clone())
        .collect()
}

fn render_steps(steps: &[WitnessStep], caps: StepCaps) -> String {
    let mut out = String::with_capacity(256);
    out.push('[');
    for (idx, step) in steps.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"step\":{},\"action\":\"{}\"",
            step.step,
            json_escape(&step.action)
        );
        if caps.include_span {
            let _ = write!(out, ",\"span\":\"{}\"", json_escape(&step.span));
        }
        let _ = write!(out, ",\"stage\":{}", step.stage);
        if !step.matched_waypoints.is_empty() {
            out.push_str(",\"matched\":[");
            for (wi, wp) in step.matched_waypoints.iter().enumerate() {
                if wi > 0 {
                    out.push(',');
                }
                let _ = write!(out, "\"{}\"", json_escape(wp));
            }
            out.push(']');
        }
        if caps.max_changes > 0 {
            out.push_str(",\"changes\":{");
            for (ci, (k, v)) in step.changes.iter().take(caps.max_changes).enumerate() {
                if ci > 0 {
                    out.push(',');
                }
                let capped = truncate_value(v, caps.max_val_chars);
                let _ = write!(out, "\"{}\":\"{}\"", json_escape(k), json_escape(&capped));
            }
            out.push('}');
        }
        out.push('}');
    }
    out.push(']');
    out
}

fn truncate_value(value: &str, max_chars: usize) -> String {
    if max_chars == usize::MAX || value.chars().count() <= max_chars {
        return value.to_string();
    }
    let keep = max_chars.saturating_sub(3);
    let mut out: String = value.chars().take(keep).collect();
    out.push_str("...");
    out
}

fn push_str_kv(out: &mut String, key: &str, val: &str, trailing_comma: bool) {
    let _ = write!(out, "\"{}\":\"{}\"", key, json_escape(val));
    if trailing_comma {
        out.push(',');
    }
}
