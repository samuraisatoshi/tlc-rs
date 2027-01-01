use std::fmt::Write as _;

use crate::llm::json::json_escape;

pub const COMPACT_TOKEN_BUDGET: usize = 400;
pub const SCHEMA_BLUEPRINT: &str = "tlcrs.blueprint.v1";
pub const SCHEMA_METRICS: &str = "tlcrs.metrics.v1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlueprintVar {
    pub name: String,
    pub role: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlueprintAction {
    pub name: String,
    pub reads: Vec<String>,
    pub writes: Vec<String>,
    pub unchanged: Vec<String>,
    pub seam: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlueprintMitigation {
    pub property: String,
    pub hazard: String,
    pub status: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlueprintDomainTerm {
    pub target: String,
    pub concept: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlueprintMetrics {
    pub vars: usize,
    pub consts: usize,
    pub actions: usize,
    pub invariants: usize,
    pub properties: usize,
    pub history_vars: usize,
    pub fault_seams: usize,
    pub command_seams: usize,
    pub independent_pairs: usize,
    pub directives_ok: bool,
    pub history_sound: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlueprintData {
    pub module: String,
    pub evidence_hash: String,
    pub modules: Vec<String>,
    pub variables: Vec<BlueprintVar>,
    pub constants: Vec<String>,
    pub invariants: Vec<String>,
    pub properties: Vec<String>,
    pub actions: Vec<BlueprintAction>,
    pub independent_pairs: Vec<(String, String)>,
    pub mitigations: Vec<BlueprintMitigation>,
    pub domain_glossary: Vec<BlueprintDomainTerm>,
    pub metrics: BlueprintMetrics,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlueprintError {
    pub code: &'static str,
    pub exit: i32,
    pub message: String,
    pub details: Vec<String>,
}

#[derive(Clone, Copy)]
struct RenderCaps {
    truncated: bool,
    include_modules: bool,
    include_unchanged: bool,
    include_rw: bool,
    max_vars: usize,
    max_consts: usize,
    max_invs: usize,
    max_props: usize,
    max_actions: usize,
    max_pairs: usize,
    max_mits: usize,
    max_terms: usize,
}

pub fn estimate_tokens(text: &str) -> usize {
    let mut word_punct = 0usize;
    let mut in_word = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            if !in_word {
                word_punct += 1;
                in_word = true;
            }
        } else {
            in_word = false;
            if !ch.is_ascii_whitespace() {
                word_punct += 1;
            }
        }
    }
    word_punct.max(text.len().div_ceil(4))
}

pub fn render_blueprint_json(data: &BlueprintData, full: bool) -> String {
    if full {
        let caps = RenderCaps {
            truncated: false,
            include_modules: true,
            include_unchanged: true,
            include_rw: true,
            max_vars: data.variables.len(),
            max_consts: data.constants.len(),
            max_invs: data.invariants.len(),
            max_props: data.properties.len(),
            max_actions: data.actions.len(),
            max_pairs: data.independent_pairs.len(),
            max_mits: data.mitigations.len(),
            max_terms: data.domain_glossary.len(),
        };
        return render_with_caps(data, false, caps);
    }

    let tier0 = RenderCaps {
        truncated: false,
        include_modules: true,
        include_unchanged: true,
        include_rw: true,
        max_vars: data.variables.len(),
        max_consts: data.constants.len(),
        max_invs: data.invariants.len(),
        max_props: data.properties.len(),
        max_actions: data.actions.len(),
        max_pairs: data.independent_pairs.len(),
        max_mits: data.mitigations.len(),
        max_terms: data.domain_glossary.len(),
    };
    let candidate = render_with_caps(data, true, tier0);
    if estimate_tokens(&candidate) <= COMPACT_TOKEN_BUDGET {
        return candidate;
    }

    let schedules: &[(bool, bool, bool, usize, usize, usize)] = &[
        (true, false, true, 16, 12, 8),
        (true, false, true, 8, 6, 4),
        (true, false, false, 8, 6, 4),
        (false, false, false, 6, 5, 3),
        (false, false, false, 4, 4, 2),
        (false, false, false, 3, 2, 1),
        (false, false, false, 2, 1, 0),
        (false, false, false, 0, 0, 0),
    ];
    for &(inc_mod, inc_unch, inc_rw, max_va, max_ip, max_mt) in schedules {
        let caps = RenderCaps {
            truncated: true,
            include_modules: inc_mod,
            include_unchanged: inc_unch,
            include_rw: inc_rw,
            max_vars: data.variables.len().min(max_va),
            max_consts: data.constants.len().min(max_ip),
            max_invs: data.invariants.len().min(max_ip),
            max_props: data.properties.len().min(max_ip),
            max_actions: data.actions.len().min(max_va),
            max_pairs: data.independent_pairs.len().min(max_mt),
            max_mits: data.mitigations.len().min(max_mt),
            max_terms: data.domain_glossary.len().min(max_mt),
        };
        let rendered = render_with_caps(data, true, caps);
        if estimate_tokens(&rendered) <= COMPACT_TOKEN_BUDGET {
            return rendered;
        }
    }

    render_minimal_fallback(data)
}

pub fn render_metrics_json(data: &BlueprintData) -> String {
    let mut out = String::with_capacity(384);
    out.push('{');
    push_str_kv(&mut out, "schema", SCHEMA_METRICS, true);
    out.push_str("\"proof\":false,");
    push_str_kv(&mut out, "module", &data.module, true);
    push_str_kv(&mut out, "evidence_hash", &data.evidence_hash, true);
    out.push_str("\"metrics\":");
    push_metrics(&mut out, &data.metrics);
    out.push_str("}\n");
    out
}

pub fn render_error_json(schema: &str, err: &BlueprintError) -> String {
    let mut out = String::with_capacity(256);
    out.push('{');
    push_str_kv(&mut out, "schema", schema, true);
    push_str_kv(&mut out, "verdict", err.code, true);
    let _ = write!(out, "\"exit\":{},\"proof\":false,", err.exit);
    push_str_kv(&mut out, "error", &err.message, true);
    out.push_str("\"details\":[");
    for (idx, item) in err.details.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let _ = write!(out, "\"{}\"", json_escape(item));
    }
    out.push_str("]}\n");
    out
}

fn render_with_caps(data: &BlueprintData, compact: bool, caps: RenderCaps) -> String {
    let mut out = String::with_capacity(768);
    out.push('{');
    push_str_kv(&mut out, "schema", SCHEMA_BLUEPRINT, true);
    let _ = write!(
        out,
        "\"compact\":{},\"truncated\":{},\"proof\":false,",
        compact, caps.truncated
    );
    push_str_kv(&mut out, "module", &data.module, true);
    push_str_kv(&mut out, "evidence_hash", &data.evidence_hash, true);

    if caps.include_modules {
        push_str_list(&mut out, "modules", &data.modules, true);
    }

    out.push_str("\"variables\":[");
    for (idx, v) in data.variables.iter().take(caps.max_vars).enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"name\":\"{}\",\"role\":\"{}\"}}",
            json_escape(&v.name),
            v.role
        );
    }
    out.push_str("],");

    push_str_list(
        &mut out,
        "constants",
        &data.constants[..data.constants.len().min(caps.max_consts)],
        true,
    );
    push_str_list(
        &mut out,
        "invariants",
        &data.invariants[..data.invariants.len().min(caps.max_invs)],
        true,
    );
    push_str_list(
        &mut out,
        "properties",
        &data.properties[..data.properties.len().min(caps.max_props)],
        true,
    );

    out.push_str("\"actions\":[");
    for (idx, act) in data.actions.iter().take(caps.max_actions).enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('{');
        push_str_kv(&mut out, "name", &act.name, false);
        if caps.include_rw {
            out.push(',');
            push_str_list(&mut out, "reads", &act.reads, true);
            push_str_list(&mut out, "writes", &act.writes, false);
        }
        if caps.include_unchanged {
            out.push(',');
            push_str_list(&mut out, "unchanged", &act.unchanged, false);
        }
        if let Some(seam) = act.seam {
            out.push(',');
            push_str_kv(&mut out, "seam", seam, false);
        }
        out.push('}');
    }
    out.push_str("],");

    out.push_str("\"independent_pairs\":[");
    for (idx, (a, b)) in data
        .independent_pairs
        .iter()
        .take(caps.max_pairs)
        .enumerate()
    {
        if idx > 0 {
            out.push(',');
        }
        let _ = write!(out, "[\"{}\",\"{}\"]", json_escape(a), json_escape(b));
    }
    out.push_str("],");

    out.push_str("\"mitigations\":[");
    for (idx, m) in data.mitigations.iter().take(caps.max_mits).enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"property\":\"{}\",\"hazard\":\"{}\",\"status\":\"{}\"}}",
            json_escape(&m.property),
            json_escape(&m.hazard),
            m.status
        );
    }
    out.push_str("],");

    out.push_str("\"domain_glossary\":[");
    for (idx, t) in data.domain_glossary.iter().take(caps.max_terms).enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"target\":\"{}\",\"concept\":\"{}\"}}",
            json_escape(&t.target),
            json_escape(&t.concept)
        );
    }
    out.push_str("],");

    out.push_str("\"metrics\":");
    push_metrics(&mut out, &data.metrics);
    out.push_str("}\n");
    out
}

fn render_minimal_fallback(data: &BlueprintData) -> String {
    let mut out = String::with_capacity(320);
    out.push('{');
    push_str_kv(&mut out, "schema", SCHEMA_BLUEPRINT, true);
    out.push_str("\"compact\":true,\"truncated\":true,\"proof\":false,");
    push_str_kv(&mut out, "module", &data.module, true);
    push_str_kv(&mut out, "evidence_hash", &data.evidence_hash, true);
    out.push_str("\"metrics\":");
    push_metrics(&mut out, &data.metrics);
    out.push_str("}\n");
    out
}

fn push_metrics(out: &mut String, m: &BlueprintMetrics) {
    let _ = write!(
        out,
        "{{\"vars\":{},\"consts\":{},\"actions\":{},\"invariants\":{},\"properties\":{},\"history_vars\":{},\"fault_seams\":{},\"command_seams\":{},\"independent_pairs\":{},\"directives_ok\":{},\"history_sound\":{}}}",
        m.vars,
        m.consts,
        m.actions,
        m.invariants,
        m.properties,
        m.history_vars,
        m.fault_seams,
        m.command_seams,
        m.independent_pairs,
        m.directives_ok,
        m.history_sound
    );
}

fn push_str_kv(out: &mut String, key: &str, val: &str, trailing_comma: bool) {
    let _ = write!(out, "\"{}\":\"{}\"", key, json_escape(val));
    if trailing_comma {
        out.push(',');
    }
}

fn push_str_list(out: &mut String, key: &str, items: &[String], trailing_comma: bool) {
    let _ = write!(out, "\"{}\":[", key);
    for (idx, item) in items.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let _ = write!(out, "\"{}\"", json_escape(item));
    }
    out.push(']');
    if trailing_comma {
        out.push(',');
    }
}
