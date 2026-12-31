use std::collections::BTreeMap;
use std::fmt::Write as _;

use tla_check::inductive::cti::ScalarVal;
use tla_check::symbolic::{SymbolicInvariantReport, SymbolicStatus};

use crate::llm::json::json_escape;
use crate::llm::parse::clean_field;

pub(super) struct SymbolicPayload {
    pub(super) verdict: &'static str,
    pub(super) exit: i32,
    pub(super) proof: bool,
    pub(super) why: String,
    pub(super) cfg_display: String,
    pub(super) spec_display: String,
    pub(super) max_depth: usize,
    pub(super) variables: Vec<String>,
    pub(super) invariants: Vec<String>,
    pub(super) results: Vec<SymbolicInvariantReport>,
    pub(super) stdout_text: String,
    pub(super) stderr_text: String,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn error_payload(
    verdict: &'static str,
    exit: i32,
    why: String,
    spec_display: String,
    cfg_display: String,
    max_depth: usize,
    stdout_text: String,
    stderr_text: String,
) -> SymbolicPayload {
    SymbolicPayload {
        verdict,
        exit,
        proof: false,
        why,
        cfg_display,
        spec_display,
        max_depth,
        variables: Vec::new(),
        invariants: Vec::new(),
        results: Vec::new(),
        stdout_text,
        stderr_text,
    }
}

fn join_or_dash(items: &[String]) -> String {
    if items.is_empty() {
        "-".to_string()
    } else {
        items.join(",")
    }
}

fn counts(results: &[SymbolicInvariantReport]) -> (usize, usize, usize) {
    let mut proved = 0usize;
    let mut refuted = 0usize;
    let mut inconclusive = 0usize;
    for r in results {
        match r.status {
            SymbolicStatus::Proved => proved += 1,
            SymbolicStatus::Refuted => refuted += 1,
            SymbolicStatus::Inconclusive | SymbolicStatus::Refused => inconclusive += 1,
        }
    }
    (proved, refuted, inconclusive)
}

fn scalar_text(val: &ScalarVal) -> String {
    match val {
        ScalarVal::Int(n) => n.to_string(),
        ScalarVal::Bool(b) => {
            if *b {
                "TRUE".to_string()
            } else {
                "FALSE".to_string()
            }
        }
        ScalarVal::Str(s) => s.clone(),
    }
}

fn trace_state_summary(state: &BTreeMap<String, ScalarVal>) -> String {
    state
        .iter()
        .map(|(k, v)| format!("{k}={}", scalar_text(v)))
        .collect::<Vec<_>>()
        .join(",")
}

fn trace_steps_json(results: &[SymbolicInvariantReport]) -> (usize, String) {
    let Some(bad) = results
        .iter()
        .find(|r| r.status == SymbolicStatus::Refuted && !r.trace.is_empty())
    else {
        return (0, "[]".to_string());
    };
    let steps = bad
        .trace
        .iter()
        .enumerate()
        .map(|(idx, st)| {
            let vars = st
                .iter()
                .map(|(k, v)| {
                    format!(
                        "\"{}\":\"{}\"",
                        json_escape(&clean_field(k)),
                        json_escape(&scalar_text(v))
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{{\"step\":{},\"action\":\"{}\",\"vars\":{{{vars}}}}}",
                idx + 1,
                if idx == 0 { "Init" } else { "Next" }
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    (bad.trace.len(), format!("[{steps}]"))
}

pub(super) fn render_symbolic_tsv(
    payload: &SymbolicPayload,
    how: &str,
    elapsed_ms: u128,
) -> String {
    let (proved, refuted, inconclusive) = counts(&payload.results);
    let proof_str = if payload.proof { "yes" } else { "no" };
    let max_d = payload
        .results
        .iter()
        .map(|r| r.depth)
        .max()
        .unwrap_or(payload.max_depth);
    let mut tsv = String::new();
    let _ = writeln!(
        tsv,
        "WHAT\t{}\texit={}\tproof={proof_str}\tSymbolic engine check.",
        payload.verdict, payload.exit
    );
    let _ = writeln!(tsv, "WHY\t{}", clean_field(&payload.why));
    let _ = writeln!(
        tsv,
        "WHERE\tspec={}\tcfg={}\tstage=symbolic",
        clean_field(&payload.spec_display),
        clean_field(&payload.cfg_display)
    );
    let _ = writeln!(tsv, "WHEN\trun=-\telapsed_ms={elapsed_ms}\tdepth={max_d}");
    let _ = writeln!(
        tsv,
        "WHO\tvariables={}\tconstants=-\tinvariants={}",
        clean_field(&join_or_dash(&payload.variables)),
        clean_field(&join_or_dash(&payload.invariants))
    );
    let _ = writeln!(
        tsv,
        "HOW_MUCH\tinvariants={}\tproved={proved}\trefuted={refuted}\tinconclusive={inconclusive}",
        payload.results.len()
    );
    let _ = writeln!(tsv, "HOW\t{}", clean_field(how));
    let _ = writeln!(
        tsv,
        "ASSURANCE\ttier=symbolic_verified\tflags=--tlcrs-engine=symbolic\tbounds=4f_bmc_kind_ic3_dbm,depth={}",
        payload.max_depth
    );
    for r in &payload.results {
        let _ = writeln!(
            tsv,
            "INVARIANT\t{}\t{}\t{}\tdepth={}\t{}",
            clean_field(&r.invariant),
            r.status.as_str(),
            r.method.as_str(),
            r.depth,
            clean_field(&r.reason)
        );
        if !r.trace.is_empty() {
            for (idx, st) in r.trace.iter().enumerate() {
                let _ = writeln!(
                    tsv,
                    "STEP\t{}\t{}\t{}",
                    idx + 1,
                    if idx == 0 { "Init" } else { "Next" },
                    clean_field(&trace_state_summary(st))
                );
            }
        }
    }
    tsv
}

pub(super) fn render_symbolic_coach(
    payload: &SymbolicPayload,
    how: &str,
    elapsed_ms: u128,
) -> String {
    let badge = if payload.exit == 0 {
        "[OK]"
    } else {
        "[ACTION REQUIRED]"
    };
    let proof_str = if payload.proof { "yes" } else { "no" };
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{badge} Symbolic Check ({}, exit={}, {elapsed_ms} ms, proof={proof_str})",
        payload.verdict, payload.exit
    );
    let _ = writeln!(out, "  Summary: {}", clean_field(&payload.why));
    for r in &payload.results {
        let _ = writeln!(
            out,
            "  - {} [{}] via {} (depth={}): {}",
            clean_field(&r.invariant),
            r.status.as_str(),
            r.method.as_str(),
            r.depth,
            clean_field(&r.reason)
        );
    }
    let _ = writeln!(out, "  Next Step: {}", clean_field(how));
    out
}

pub(super) fn render_symbolic_json(
    payload: &SymbolicPayload,
    how: &str,
    elapsed_ms: u128,
) -> String {
    let (proved, refuted, inconclusive) = counts(&payload.results);
    let (total_steps, steps_json) = trace_steps_json(&payload.results);
    let invs_json = payload
        .results
        .iter()
        .map(|r| {
            format!(
                "{{\"name\":\"{}\",\"status\":\"{}\",\"method\":\"{}\",\"depth\":{},\"reason\":\"{}\"}}",
                json_escape(&clean_field(&r.invariant)),
                r.status.as_str(),
                r.method.as_str(),
                r.depth,
                json_escape(&clean_field(&r.reason))
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"schema\":\"tlcrs.trace.v1\",\"verdict\":\"{}\",\"exit\":{},\"proof\":{},\"stage\":\"symbolic\",\"assurance\":{{\"tier\":\"symbolic_verified\",\"flags\":[\"--tlcrs-engine=symbolic\"],\"bounds\":[\"4f_bmc_kind_ic3_dbm\",\"depth={}\"]}},\"spec\":\"{}\",\"cfg\":\"{}\",\"why\":\"{}\",\"how\":\"{}\",\"results\":[{invs_json}],\"metrics\":{{\"elapsed_ms\":{elapsed_ms},\"invariants\":{},\"proved\":{proved},\"refuted\":{refuted},\"inconclusive\":{inconclusive},\"variables\":{},\"max_depth\":{}}},\"total_steps\":{total_steps},\"steps\":{steps_json}}}\n",
        json_escape(payload.verdict),
        payload.exit,
        payload.proof,
        payload.max_depth,
        json_escape(&clean_field(&payload.spec_display)),
        json_escape(&clean_field(&payload.cfg_display)),
        json_escape(&clean_field(&payload.why)),
        json_escape(&clean_field(how)),
        payload.results.len(),
        payload.variables.len(),
        payload.max_depth
    )
}
