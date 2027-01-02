use std::collections::BTreeMap;
use std::fmt::Write as _;

use tla_check::trace_validate::{TraceValidateReport, TraceVerdict};

use crate::audit_cmd::EXIT_AUDIT_WEAK;
use crate::llm::json::json_escape;
use crate::refusal::EXIT_REFUSED;
use crate::trace_json::TraceInputFormat;
use crate::trace_map::TRACE_MAP_SCHEMA;

pub const SCHEMA_TRACE_VALIDATE: &str = "tlcrs.trace_validate.v1";
pub const EXIT_TRACE_INCONCLUSIVE: i32 = 7;
pub const EXIT_TRACE_INVALID: i32 = 15;
pub const EXIT_TRACE_REORDERED: i32 = 16;

pub fn exit_code_for(verdict: TraceVerdict) -> i32 {
    match verdict {
        TraceVerdict::ValidPrefix => 0,
        TraceVerdict::RefusedUnsoundProjection | TraceVerdict::RefusedTemporalLiveness => {
            EXIT_REFUSED
        }
        TraceVerdict::RefusedVacuousCoverage => EXIT_AUDIT_WEAK,
        TraceVerdict::InconclusiveBounded => EXIT_TRACE_INCONCLUSIVE,
        TraceVerdict::InvalidTrace => EXIT_TRACE_INVALID,
        TraceVerdict::RefusedReorderedLog => EXIT_TRACE_REORDERED,
    }
}

pub fn format_label(format: TraceInputFormat) -> &'static str {
    match format {
        TraceInputFormat::Jsonl => "jsonl",
        TraceInputFormat::NativeTlcrsV1 => "tlcrs.trace.v1",
    }
}

pub fn render_trace_validate_json(
    module: &str,
    format: TraceInputFormat,
    trace_sha256: &str,
    map_sha256: Option<&str>,
    domain_drift: &[String],
    report: &TraceValidateReport,
) -> String {
    let exit_code = exit_code_for(report.verdict);
    let mut out = String::with_capacity(512);
    out.push('{');
    push_str_kv(&mut out, "schema", SCHEMA_TRACE_VALIDATE);
    push_str_kv(&mut out, "verdict", report.verdict.as_str());
    push_str_kv(&mut out, "proof", "no");
    let _ = write!(out, "\"exit_code\":{exit_code},");
    push_str_kv(&mut out, "module", module);
    push_str_kv(&mut out, "trace_format", format_label(format));
    push_str_kv(&mut out, "trace_sha256", trace_sha256);
    push_opt_str_kv(&mut out, "map_sha256", map_sha256);
    let _ = write!(
        out,
        "\"steps_validated\":{},\"total_steps\":{},\"max_frontier_seen\":{},\"total_expansions\":{},\"truncated\":{},",
        report.steps_validated,
        report.total_steps,
        report.max_frontier_seen,
        report.total_expansions,
        report.truncated
    );
    push_opt_str_kv(
        &mut out,
        "truncation_reason",
        report.truncation_reason.as_deref(),
    );
    match report.failed_step {
        Some(step) => {
            let _ = write!(out, "\"failed_step\":{step},");
        }
        None => out.push_str("\"failed_step\":null,"),
    }
    match report.failed_line {
        Some(line) => {
            let _ = write!(out, "\"failed_line\":{line},");
        }
        None => out.push_str("\"failed_line\":null,"),
    }
    out.push_str("\"ontology_domain_drift\":[");
    for (idx, item) in domain_drift.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let _ = write!(out, "\"{}\"", json_escape(item));
    }
    out.push_str("],\"guard_failures\":[");
    for (idx, gf) in report.guard_failures.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"step\":{},\"line\":{},\"action\":\"{}\",\"span\":\"{}\",\"detail\":\"{}\"}}",
            gf.step,
            gf.line,
            json_escape(&gf.action),
            json_escape(&gf.span),
            json_escape(&gf.detail)
        );
    }
    out.push_str("],");
    let _ = write!(out, "\"elapsed_ms\":{},", report.elapsed_ms);
    let _ = write!(out, "\"why\":\"{}\"}}", json_escape(&report.why));
    out.push('\n');
    out
}

pub fn render_trace_error_json(code: &str, exit_code: i32, message: &str) -> String {
    format!(
        "{{\"schema\":\"{SCHEMA_TRACE_VALIDATE}\",\"verdict\":\"{}\",\"proof\":\"no\",\"exit_code\":{exit_code},\"why\":\"{}\"}}\n",
        json_escape(code),
        json_escape(message)
    )
}

pub fn render_trace_map_init_json(
    variables: &[String],
    actions: &[String],
    domain_concepts: &BTreeMap<String, String>,
) -> String {
    let mut out = String::with_capacity(512);
    out.push_str("{\n");
    let _ = writeln!(out, "  \"schema\": \"{TRACE_MAP_SCHEMA}\",");
    out.push_str("  \"action_field\": \"action\",\n");
    out.push_str("  \"seq_field\": \"seq\",\n");
    out.push_str("  \"variables\": {");
    write_str_map_body(
        &mut out,
        variables.iter().map(|v| (v.as_str(), v.as_str())),
        variables.len(),
    );
    out.push_str("},\n");
    out.push_str("  \"actions\": {");
    write_str_map_body(
        &mut out,
        actions.iter().map(|a| (a.as_str(), a.as_str())),
        actions.len(),
    );
    out.push_str("},\n");
    out.push_str("  \"dropped_fields\": [],\n");
    out.push_str("  \"domain_concepts\": {");
    write_str_map_body(
        &mut out,
        domain_concepts
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str())),
        domain_concepts.len(),
    );
    out.push_str("},\n");
    out.push_str("  \"max_silent_depth\": 0,\n");
    out.push_str("  \"max_frontier\": 1024\n");
    out.push_str("}\n");
    out
}

fn write_str_map_body<'a>(
    out: &mut String,
    items: impl Iterator<Item = (&'a str, &'a str)>,
    len: usize,
) {
    if len == 0 {
        return;
    }
    out.push('\n');
    for (idx, (k, v)) in items.enumerate() {
        let comma = if idx + 1 < len { "," } else { "" };
        let _ = writeln!(
            out,
            "    \"{}\": \"{}\"{comma}",
            json_escape(k),
            json_escape(v)
        );
    }
    out.push_str("  ");
}

pub fn detect_map_domain_drift(
    directives: &[tla_sema::directives::Directive],
    map: Option<&crate::trace_map::TraceMapSpec>,
) -> Vec<String> {
    let Some(map) = map else {
        return Vec::new();
    };
    let mut drift = Vec::new();
    let mut map_targets_by_concept: BTreeMap<&str, std::collections::BTreeSet<&str>> =
        BTreeMap::new();
    for (target, concept) in &map.domain_concepts {
        map_targets_by_concept
            .entry(concept.as_str())
            .or_default()
            .insert(target.as_str());
    }
    for dir in directives {
        let tla_sema::directives::Directive::Domain {
            target, concept, ..
        } = dir
        else {
            continue;
        };
        match map_targets_by_concept.get(concept.as_str()) {
            None => drift.push(format!(
                "ONTOLOGY_DOMAIN_DRIFT:dropped_concept:{concept}:target={target}"
            )),
            Some(targets) if targets.len() > 1 => drift.push(format!(
                "ONTOLOGY_DOMAIN_DRIFT:split_concept:{concept}:count={}",
                targets.len()
            )),
            Some(_) => {}
        }
    }
    drift
}

fn push_str_kv(out: &mut String, key: &str, val: &str) {
    let _ = write!(out, "\"{}\":\"{}\",", json_escape(key), json_escape(val));
}

fn push_opt_str_kv(out: &mut String, key: &str, val: Option<&str>) {
    match val {
        Some(text) => push_str_kv(out, key, text),
        None => {
            let _ = write!(out, "\"{}\":null,", json_escape(key));
        }
    }
}
