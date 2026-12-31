use std::fmt::Write as _;

use tla_check::inductive::{InductiveObligationReport, InductiveStatus};

use crate::llm::json::json_escape;
use crate::llm::parse::clean_field;

pub(super) struct InductivePayload {
    pub(super) verdict: &'static str,
    pub(super) exit: i32,
    pub(super) proof: bool,
    pub(super) why: String,
    pub(super) cfg_display: String,
    pub(super) spec_display: String,
    pub(super) variables: Vec<String>,
    pub(super) constants: Vec<String>,
    pub(super) invariants: Vec<String>,
    pub(super) obligations: Vec<InductiveObligationReport>,
    pub(super) smt2_written: Option<String>,
    pub(super) cert_written: Option<String>,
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
) -> InductivePayload {
    InductivePayload {
        verdict,
        exit,
        proof: false,
        why,
        cfg_display,
        spec_display,
        variables: Vec::new(),
        constants: Vec::new(),
        invariants: Vec::new(),
        obligations: Vec::new(),
        smt2_written: None,
        cert_written: None,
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

fn counts(obs: &[InductiveObligationReport]) -> (usize, usize, usize) {
    let mut proved = 0usize;
    let mut refuted = 0usize;
    let mut inconclusive = 0usize;
    for ob in obs {
        match ob.status {
            InductiveStatus::Proved => proved += 1,
            InductiveStatus::Refuted => refuted += 1,
            InductiveStatus::Inconclusive | InductiveStatus::Refused => inconclusive += 1,
        }
    }
    (proved, refuted, inconclusive)
}

pub(super) fn render_inductive_tsv(
    payload: &InductivePayload,
    how: &str,
    elapsed_ms: u128,
) -> String {
    let (proved, refuted, inconclusive) = counts(&payload.obligations);
    let proof_str = if payload.proof { "yes" } else { "no" };
    let mut tsv = String::new();
    let _ = writeln!(
        tsv,
        "WHAT\t{}\texit={}\tproof={proof_str}\tInductive invariant check.",
        payload.verdict, payload.exit
    );
    let _ = writeln!(tsv, "WHY\t{}", clean_field(&payload.why));
    let _ = writeln!(
        tsv,
        "WHERE\tspec={}\tcfg={}\tstage=inductive",
        clean_field(&payload.spec_display),
        clean_field(&payload.cfg_display)
    );
    let _ = writeln!(tsv, "WHEN\trun=-\telapsed_ms={elapsed_ms}\tdepth=1");
    let _ = writeln!(
        tsv,
        "WHO\tvariables={}\tconstants={}\tinvariants={}",
        clean_field(&join_or_dash(&payload.variables)),
        clean_field(&join_or_dash(&payload.constants)),
        clean_field(&join_or_dash(&payload.invariants))
    );
    let _ = writeln!(
        tsv,
        "HOW_MUCH\tobligations={}\tproved={proved}\trefuted={refuted}\tinconclusive={inconclusive}",
        payload.obligations.len()
    );
    let _ = writeln!(tsv, "HOW\t{}", clean_field(how));
    let _ = writeln!(
        tsv,
        "ASSURANCE\ttier=inductive_certified\tflags=--tlcrs-inductive\tbounds=4d_lia_fm_or_lrat,scalar_subset"
    );
    for ob in &payload.obligations {
        let _ = writeln!(
            tsv,
            "OBLIGATION\t{}:{}\t{}\t{}",
            ob.kind.as_str(),
            clean_field(&ob.invariant),
            ob.status.as_str(),
            clean_field(&ob.reason)
        );
    }
    tsv
}

pub(super) fn render_inductive_coach(
    payload: &InductivePayload,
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
        "{badge} Inductive Check ({}, exit={}, {elapsed_ms} ms, proof={proof_str})",
        payload.verdict, payload.exit
    );
    let _ = writeln!(out, "  Summary: {}", clean_field(&payload.why));
    for ob in &payload.obligations {
        let _ = writeln!(
            out,
            "  - {}:{} [{}] {}",
            ob.kind.as_str(),
            clean_field(&ob.invariant),
            ob.status.as_str(),
            clean_field(&ob.reason)
        );
    }
    let _ = writeln!(out, "  Next Step: {}", clean_field(how));
    out
}

pub(super) fn render_inductive_json(
    payload: &InductivePayload,
    how: &str,
    elapsed_ms: u128,
) -> String {
    let (proved, refuted, inconclusive) = counts(&payload.obligations);
    let obs_json = payload
        .obligations
        .iter()
        .map(|ob| {
            let cti = match &ob.cti {
                Some(wit) => format!("\"{}\"", json_escape(&clean_field(&wit.summary_line()))),
                None => "null".to_string(),
            };
            format!(
                "{{\"id\":\"{}:{}\",\"status\":\"{}\",\"reason\":\"{}\",\"cti\":{cti}}}",
                ob.kind.as_str(),
                json_escape(&clean_field(&ob.invariant)),
                ob.status.as_str(),
                json_escape(&clean_field(&ob.reason))
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let smt2_field = match &payload.smt2_written {
        Some(p) => format!("\"{}\"", json_escape(&clean_field(p))),
        None => "null".to_string(),
    };
    let cert_field = match &payload.cert_written {
        Some(p) => format!("\"{}\"", json_escape(&clean_field(p))),
        None => "null".to_string(),
    };
    format!(
        "{{\"schema\":\"tlcrs.trace.v1\",\"verdict\":\"{}\",\"exit\":{},\"proof\":{},\"stage\":\"inductive\",\"assurance\":{{\"tier\":\"inductive_certified\",\"flags\":[\"--tlcrs-inductive\"],\"bounds\":[\"4d_lia_fm_or_lrat\",\"scalar_subset\"]}},\"spec\":\"{}\",\"cfg\":\"{}\",\"why\":\"{}\",\"how\":\"{}\",\"smt2_file\":{smt2_field},\"cert_file\":{cert_field},\"obligations\":[{obs_json}],\"metrics\":{{\"elapsed_ms\":{elapsed_ms},\"obligations\":{},\"proved\":{proved},\"refuted\":{refuted},\"inconclusive\":{inconclusive},\"variables\":{},\"constants\":{},\"invariants\":{}}},\"total_steps\":0,\"steps\":[]}}\n",
        json_escape(payload.verdict),
        payload.exit,
        payload.proof,
        json_escape(&clean_field(&payload.spec_display)),
        json_escape(&clean_field(&payload.cfg_display)),
        json_escape(&clean_field(&payload.why)),
        json_escape(&clean_field(how)),
        payload.obligations.len(),
        payload.variables.len(),
        payload.constants.len(),
        payload.invariants.len()
    )
}
