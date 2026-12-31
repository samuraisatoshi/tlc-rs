use std::fmt::Write as _;

use tla_sema::ontology_port::{BlastRadiusEntry, OntGap, RefinementEdge};

use crate::llm::json::json_escape;
use crate::llm::parse::clean_field;

pub(super) struct OntologyPayload {
    pub(super) verdict: &'static str,
    pub(super) exit: i32,
    pub(super) why: String,
    pub(super) cfg_display: String,
    pub(super) spec_display: String,
    pub(super) triple_count: usize,
    pub(super) variables: Vec<String>,
    pub(super) constants: Vec<String>,
    pub(super) invariants: Vec<String>,
    pub(super) properties: Vec<String>,
    pub(super) actions: Vec<String>,
    pub(super) refinements: Vec<RefinementEdge>,
    pub(super) blast_radius: Vec<BlastRadiusEntry>,
    pub(super) gaps: Vec<OntGap>,
    pub(super) lean_module: String,
    pub(super) lean_obligation_count: usize,
    pub(super) lean_discharged_count: usize,
    pub(super) lean_pending_count: usize,
    pub(super) lean_translated_formulas: usize,
    pub(super) stdout_text: String,
    pub(super) stderr_text: String,
}

pub(super) fn error_payload(
    verdict: &'static str,
    exit: i32,
    why: String,
    spec_display: String,
    cfg_display: String,
    stdout_text: String,
    stderr_text: String,
) -> OntologyPayload {
    OntologyPayload {
        verdict,
        exit,
        why,
        cfg_display,
        spec_display,
        triple_count: 0,
        variables: Vec::new(),
        constants: Vec::new(),
        invariants: Vec::new(),
        properties: Vec::new(),
        actions: Vec::new(),
        refinements: Vec::new(),
        blast_radius: Vec::new(),
        gaps: Vec::new(),
        lean_module: String::new(),
        lean_obligation_count: 0,
        lean_discharged_count: 0,
        lean_pending_count: 0,
        lean_translated_formulas: 0,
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

pub(super) fn render_ontology_tsv(
    payload: &OntologyPayload,
    how: &str,
    elapsed_ms: u128,
) -> String {
    let mut tsv = String::new();
    let _ = writeln!(
        tsv,
        "WHAT\t{}\texit={}\tproof=no\tOntology alignment and Lean 4 export.",
        payload.verdict, payload.exit
    );
    let _ = writeln!(tsv, "WHY\t{}", clean_field(&payload.why));
    let _ = writeln!(
        tsv,
        "WHERE\tspec={}\tcfg={}\tstage=ontology",
        clean_field(&payload.spec_display),
        clean_field(&payload.cfg_display)
    );
    let _ = writeln!(tsv, "WHEN\trun=-\telapsed_ms={elapsed_ms}\tdepth=0");
    let _ = writeln!(
        tsv,
        "WHO\tvariables={}\tconstants={}\tinvariants={}\tproperties={}\tactions={}",
        clean_field(&join_or_dash(&payload.variables)),
        clean_field(&join_or_dash(&payload.constants)),
        clean_field(&join_or_dash(&payload.invariants)),
        clean_field(&join_or_dash(&payload.properties)),
        clean_field(&join_or_dash(&payload.actions))
    );
    let _ = writeln!(
        tsv,
        "HOW_MUCH\ttriples={}\tgaps={}\trefinements={}\tlean_obligations={}\tlean_discharged={}\tlean_pending={}\tlean_translated={}",
        payload.triple_count,
        payload.gaps.len(),
        payload.refinements.len(),
        payload.lean_obligation_count,
        payload.lean_discharged_count,
        payload.lean_pending_count,
        payload.lean_translated_formulas
    );
    let _ = writeln!(tsv, "HOW\t{}", clean_field(how));
    let _ = writeln!(
        tsv,
        "ASSURANCE\ttier=syntactic_heuristic\tflags=--tlcrs-ontology\tbounds=proof=no,lean_semantic_subset"
    );
    for gap in &payload.gaps {
        let _ = writeln!(
            tsv,
            "GAP\t{}\t{}\t{}",
            gap.code,
            clean_field(&gap.entity),
            clean_field(&gap.detail)
        );
    }
    for entry in &payload.blast_radius {
        let _ = writeln!(
            tsv,
            "BLAST\t{}\tinvariants={}\tproperties={}\tactions={}",
            clean_field(&entry.symbol),
            clean_field(&join_or_dash(&entry.affected_invariants)),
            clean_field(&join_or_dash(&entry.affected_properties)),
            clean_field(&join_or_dash(&entry.affected_actions))
        );
    }
    tsv
}

pub(super) fn render_ontology_coach(
    payload: &OntologyPayload,
    how: &str,
    elapsed_ms: u128,
) -> String {
    let badge = if payload.exit == 0 {
        "[OK]"
    } else {
        "[ACTION REQUIRED]"
    };
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{badge} Ontology Export ({}, exit={}, {elapsed_ms} ms, proof=no)",
        payload.verdict, payload.exit
    );
    let _ = writeln!(out, "  Summary: {}", clean_field(&payload.why));
    for gap in &payload.gaps {
        let _ = writeln!(
            out,
            "  - [{}] {}: {}",
            clean_field(&gap.code),
            clean_field(&gap.entity),
            clean_field(&gap.detail)
        );
    }
    let _ = writeln!(out, "  Next Step: {}", clean_field(how));
    out
}

fn json_str_array(items: &[String]) -> String {
    items
        .iter()
        .map(|s| format!("\"{}\"", json_escape(&clean_field(s))))
        .collect::<Vec<_>>()
        .join(",")
}

pub(super) fn render_ontology_json(
    payload: &OntologyPayload,
    how: &str,
    elapsed_ms: u128,
) -> String {
    let gaps_json = payload
        .gaps
        .iter()
        .map(|g| {
            format!(
                "{{\"code\":\"{}\",\"entity\":\"{}\",\"detail\":\"{}\"}}",
                json_escape(&clean_field(&g.code)),
                json_escape(&clean_field(&g.entity)),
                json_escape(&clean_field(&g.detail))
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let refs_json = payload
        .refinements
        .iter()
        .map(|r| {
            let alias = match &r.alias {
                Some(a) => format!("\"{}\"", json_escape(&clean_field(a))),
                None => "null".to_string(),
            };
            format!(
                "{{\"impl_spec\":\"{}\",\"abstract_spec\":\"{}\",\"alias\":{alias},\"mapped_symbols\":[{}]}}",
                json_escape(&clean_field(&r.impl_spec)),
                json_escape(&clean_field(&r.abstract_spec)),
                json_str_array(&r.mapped_symbols)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let blast_json = payload
        .blast_radius
        .iter()
        .map(|b| {
            format!(
                "{{\"symbol\":\"{}\",\"affected_invariants\":[{}],\"affected_properties\":[{}],\"affected_actions\":[{}]}}",
                json_escape(&clean_field(&b.symbol)),
                json_str_array(&b.affected_invariants),
                json_str_array(&b.affected_properties),
                json_str_array(&b.affected_actions)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"schema\":\"tlcrs.trace.v1\",\"verdict\":\"{}\",\"exit\":{},\"proof\":false,\"stage\":\"ontology\",\"assurance\":{{\"tier\":\"syntactic_heuristic\",\"flags\":[\"--tlcrs-ontology\"],\"bounds\":[\"proof=no\",\"lean_semantic_subset\"]}},\"spec\":\"{}\",\"cfg\":\"{}\",\"why\":\"{}\",\"how\":\"{}\",\"triple_count\":{},\"gap_count\":{},\"gaps\":[{gaps_json}],\"lean_module\":\"{}\",\"lean_obligation_count\":{},\"lean_discharged_count\":{},\"lean_pending_count\":{},\"lean_translated_formulas\":{},\"refinements\":[{refs_json}],\"blast_radius\":[{blast_json}],\"metrics\":{{\"elapsed_ms\":{elapsed_ms},\"variables\":{},\"constants\":{},\"invariants\":{},\"properties\":{},\"actions\":{}}},\"total_steps\":0,\"steps\":[]}}\n",
        json_escape(payload.verdict),
        payload.exit,
        json_escape(&clean_field(&payload.spec_display)),
        json_escape(&clean_field(&payload.cfg_display)),
        json_escape(&clean_field(&payload.why)),
        json_escape(&clean_field(how)),
        payload.triple_count,
        payload.gaps.len(),
        json_escape(&clean_field(&payload.lean_module)),
        payload.lean_obligation_count,
        payload.lean_discharged_count,
        payload.lean_pending_count,
        payload.lean_translated_formulas,
        payload.variables.len(),
        payload.constants.len(),
        payload.invariants.len(),
        payload.properties.len(),
        payload.actions.len()
    )
}
