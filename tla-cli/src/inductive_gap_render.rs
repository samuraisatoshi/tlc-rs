use std::fmt::Write as _;

use tla_check::inductive::gap::{GapCti, GapStep, InductiveGapReport};

use crate::blueprint_cmd::estimate_tokens;
use crate::llm::json::json_escape;

pub const SCHEMA_INDUCTIVE_GAP: &str = "tlcrs.inductive_gap.v1";
pub const STEP_DELTA_TOKEN_BUDGET: usize = 300;
pub const EXIT_INDUCTIVE_GAP_UNREACHABLE: i32 = 17;

#[derive(Clone, Copy)]
struct StepCaps {
    include_span: bool,
    max_changes: usize,
    max_val_chars: usize,
}

pub fn render_inductive_gap_json(
    module: &str,
    report: &InductiveGapReport,
    exit: i32,
    full: bool,
) -> String {
    let (step_delta_json, step_delta_truncated) =
        build_step_delta(&report.reachability_steps, report.cti.as_ref(), full);
    let mut out = String::with_capacity(512 + step_delta_json.len());
    out.push('{');
    push_str_kv(&mut out, "schema", SCHEMA_INDUCTIVE_GAP, true);
    push_str_kv(&mut out, "verdict", report.verdict.as_str(), true);
    let _ = write!(out, "\"exit\":{},\"proof\":{},", exit, report.proof);
    push_str_kv(&mut out, "source", report.source.as_str(), true);
    push_str_kv(&mut out, "module", module, true);
    push_str_kv(&mut out, "why", &report.why, true);
    out.push_str("\"cti\":");
    match &report.cti {
        Some(cti) => push_cti(&mut out, cti),
        None => out.push_str("null"),
    }
    out.push(',');
    let g = &report.guards;
    let _ = write!(
        out,
        "\"guards\":{{\"exact_domain_match\":{},\"zero_constraints\":{},\"view_lossless_or_absent\":{},\"symmetry_active\":{},\"canonical_orbit_checked\":{},\"queue_empty\":{},\"truncated\":{},\"downgrade_reasons\":[",
        g.exact_domain_match,
        g.zero_constraints,
        g.view_lossless_or_absent,
        g.symmetry_active,
        g.canonical_orbit_checked,
        g.queue_empty,
        g.truncated
    );
    for (idx, reason) in g.downgrade_reasons.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let _ = write!(out, "\"{}\"", json_escape(reason));
    }
    let _ = writeln!(
        out,
        "]}},\"metrics\":{{\"distinct_states\":{},\"generated_states\":{},\"max_depth_reached\":{},\"queue_remaining\":{},\"reachability_steps\":{},\"elapsed_ms\":{}}},\"step_delta_truncated\":{},\"step_delta\":{step_delta_json}}}",
        report.distinct_states,
        report.generated_states,
        report.max_depth_reached,
        report.queue_remaining,
        report.reachability_steps.len(),
        report.elapsed_ms,
        step_delta_truncated
    );
    out
}

pub fn render_inductive_gap_error_json(code: &str, exit: i32, message: &str) -> String {
    let mut out = String::with_capacity(256);
    out.push('{');
    push_str_kv(&mut out, "schema", SCHEMA_INDUCTIVE_GAP, true);
    push_str_kv(&mut out, "verdict", code, true);
    let _ = write!(out, "\"exit\":{},\"proof\":false,", exit);
    push_str_kv(&mut out, "error", message, false);
    out.push_str("}\n");
    out
}

fn push_cti(out: &mut String, cti: &GapCti) {
    out.push('{');
    push_str_kv(out, "source", cti.source.as_str(), true);
    push_str_kv(out, "obligation", &cti.obligation_kind, true);
    push_str_kv(out, "invariant", &cti.invariant, true);
    out.push_str("\"pre_state\":");
    push_pairs(out, &cti.pre_state);
    out.push_str(",\"post_state\":");
    push_pairs(out, &cti.post_state);
    out.push_str(",\"delta\":");
    push_pairs(out, &cti.cti_delta);
    out.push('}');
}

fn push_pairs(out: &mut String, pairs: &[(String, String)]) {
    out.push('{');
    for (idx, (k, v)) in pairs.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let _ = write!(out, "\"{}\":\"{}\"", json_escape(k), json_escape(v));
    }
    out.push('}');
}

fn build_step_delta(steps: &[GapStep], cti: Option<&GapCti>, full: bool) -> (String, bool) {
    let effective: Vec<GapStep> = if !steps.is_empty() {
        steps.to_vec()
    } else if let Some(c) = cti {
        vec![GapStep {
            step: 0,
            action: format!("CTI({}:{})", c.obligation_kind, c.invariant),
            span: "-".to_string(),
            changes: c.cti_delta.clone(),
        }]
    } else {
        return ("[]".to_string(), false);
    };

    let full_caps = StepCaps {
        include_span: true,
        max_changes: usize::MAX,
        max_val_chars: usize::MAX,
    };
    let all_rendered = render_steps(&effective, full_caps);
    if full || estimate_tokens(&all_rendered) <= STEP_DELTA_TOKEN_BUDGET {
        return (all_rendered, false);
    }

    let key_steps = if effective.len() > 2 {
        vec![effective[0].clone(), effective[effective.len() - 1].clone()]
    } else {
        effective.clone()
    };
    let schedules: &[(bool, usize, usize)] = &[
        (true, usize::MAX, usize::MAX),
        (false, usize::MAX, usize::MAX),
        (false, 4, 32),
        (false, 2, 24),
        (false, 1, 20),
        (false, 0, 0),
    ];
    for &(include_span, max_changes, max_val_chars) in schedules {
        let rendered = render_steps(
            &key_steps,
            StepCaps {
                include_span,
                max_changes,
                max_val_chars,
            },
        );
        if estimate_tokens(&rendered) <= STEP_DELTA_TOKEN_BUDGET {
            return (rendered, true);
        }
    }
    let last_only = render_steps(
        &[effective[effective.len() - 1].clone()],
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

fn render_steps(steps: &[GapStep], caps: StepCaps) -> String {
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
