use std::path::Path;

use crate::proof_cert::{
    format_drat, format_lrat, format_sat_cert_json, json_escape_str, ProofFormat, SatProofCert,
};

use super::lia_cert::LiaBranchCert;
use super::solver::ObligationCert;
use super::{InductiveObligationReport, InductiveReport, InductiveStatus};

fn fnv1a_64_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn collect_sat_certs(report: &InductiveReport) -> Vec<&SatProofCert> {
    let mut out = Vec::new();
    for ob in &report.obligations {
        if let Some(ObligationCert::Sat(cert)) = &ob.cert {
            out.push(cert);
        }
    }
    out
}

pub fn render_proof_cert_file(report: &InductiveReport, path: &Path) -> Result<String, String> {
    if path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("smt2"))
    {
        return Ok(report.smt2.clone());
    }
    match ProofFormat::from_path(path) {
        ProofFormat::Lrat => {
            let sats = collect_sat_certs(report);
            if sats.is_empty() {
                return Err(
                    "no SAT/LRAT proof certificate was produced for this inductive check (use .json for LIA certificates)"
                        .to_string(),
                );
            }
            Ok(format_lrat(&sats[0].steps))
        }
        ProofFormat::Drat => {
            let sats = collect_sat_certs(report);
            if sats.is_empty() {
                return Err(
                    "no SAT/DRAT proof certificate was produced for this inductive check (use .json for LIA certificates)"
                        .to_string(),
                );
            }
            Ok(format_drat(&sats[0].steps))
        }
        ProofFormat::Json => Ok(render_json_bundle(report)),
    }
}

fn render_lia_cert_json(certs: &[LiaBranchCert]) -> String {
    let step_total: usize = certs.iter().map(|c| c.steps.len()).sum();
    format!(
        "{{\"kind\":\"lia_fm\",\"verified\":true,\"branches\":{},\"steps\":{}}}",
        certs.len(),
        step_total
    )
}

fn render_obligation_json(ob: &InductiveObligationReport) -> String {
    let kind = ob.kind.as_str();
    let status = match ob.status {
        InductiveStatus::Proved => "proved",
        InductiveStatus::Refuted => "refuted",
        InductiveStatus::Inconclusive => "inconclusive",
        InductiveStatus::Refused => "refused",
    };
    let cert_json = match &ob.cert {
        Some(ObligationCert::Sat(cert)) => format_sat_cert_json(cert),
        Some(ObligationCert::Lia(certs)) => render_lia_cert_json(certs),
        None => "null".to_string(),
    };
    let cti_json = match &ob.cti {
        Some(wit) => format!("\"{}\"", json_escape_str(&wit.summary_line())),
        None => "null".to_string(),
    };
    format!(
        "{{\"id\":\"{kind}:{}\",\"status\":\"{status}\",\"reason\":\"{}\",\"cert\":{cert_json},\"cti\":{cti_json}}}",
        json_escape_str(&ob.invariant),
        json_escape_str(&ob.reason)
    )
}

pub fn render_json_bundle(report: &InductiveReport) -> String {
    let obs: Vec<String> = report
        .obligations
        .iter()
        .map(render_obligation_json)
        .collect();
    let status = report.status.as_str();
    let smt2_hash = fnv1a_64_hex(report.smt2.as_bytes());
    format!(
        "{{\"schema\":\"tlcrs.proof_cert.v1\",\"kind\":\"inductive\",\"status\":\"{status}\",\"proof\":{},\"smt2_bytes\":{},\"smt2_fnv1a64\":\"{smt2_hash}\",\"obligations\":[{}]}}\n",
        report.status == InductiveStatus::Proved,
        report.smt2.len(),
        obs.join(",")
    )
}
