use std::collections::BTreeSet;

pub use tla_syntax::config::{parse_config, ConfigValue, ModelConfig};

use crate::audit_walk::{Auditor, ScanAcc};
use crate::graph::Nid;
use crate::sema::Sema;

const NETWORK_VAR_TOKENS: &[&str] = &[
    "msg", "msgs", "message", "messages", "net", "network", "chan", "channel", "channels",
    "packet", "packets", "inbox", "outbox", "wire", "rpc",
];

const ROLE_VAR_TOKENS: &[&str] = &[
    "node", "nodes", "replica", "replicas", "server", "servers", "leader", "rmstate", "tmstate",
    "broker",
];

const FAILURE_TOKENS: &[&str] = &[
    "fail",
    "fault",
    "crash",
    "drop",
    "lose",
    "loss",
    "lost",
    "timeout",
    "timedout",
    "retry",
    "retries",
    "dup",
    "duplicate",
    "reorder",
    "delay",
    "partition",
    "heal",
    "recover",
    "recovery",
    "restart",
    "reboot",
    "abort",
    "nack",
    "reject",
    "disconnect",
    "stale",
    "corrupt",
    "byzantine",
    "evict",
    "expire",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FindingCode {
    TrivialInvariant,
    UnderSampledConcurrency,
    MissingFailureModes,
    DisconnectedState,
}

impl FindingCode {
    pub fn as_str(self) -> &'static str {
        match self {
            FindingCode::TrivialInvariant => "TRIVIAL_INVARIANT",
            FindingCode::UnderSampledConcurrency => "UNDER_SAMPLED_CONCURRENCY",
            FindingCode::MissingFailureModes => "MISSING_FAILURE_MODES",
            FindingCode::DisconnectedState => "DISCONNECTED_STATE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditStatus {
    Pass,
    QualityWeak,
}

impl AuditStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            AuditStatus::Pass => "AUDIT_PASS",
            AuditStatus::QualityWeak => "QUALITY_WEAK",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditFinding {
    pub code: FindingCode,
    pub symbol: String,
    pub detail: String,
    pub remediation: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditReport {
    pub status: AuditStatus,
    pub findings: Vec<AuditFinding>,
    pub variables: Vec<String>,
    pub constants: Vec<String>,
    pub invariants: Vec<String>,
    pub properties: Vec<String>,
}

pub fn audit_spec(
    sema: &mut Sema,
    root_mod: Nid,
    config: Option<&ModelConfig>,
    ignore_pcal_pc: bool,
) -> AuditReport {
    let auditor = Auditor::new(sema, root_mod);
    let variables: Vec<String> = auditor.vars.values().cloned().collect();
    let constants: Vec<String> = auditor.consts.values().cloned().collect();
    let invariants: Vec<String> = config.map(|c| c.invariants.clone()).unwrap_or_default();
    let properties: Vec<String> = config.map(|c| c.properties.clone()).unwrap_or_default();

    let mut findings = Vec::new();
    let mut covered_vars = BTreeSet::new();

    if let Some(cfg) = config {
        check_invariants_and_props(&auditor, cfg, &mut covered_vars, &mut findings);
    }

    let next_resolved = resolve_next(&auditor, config);
    let mut next_acc = ScanAcc::default();
    if let Some((_, next_id)) = &next_resolved {
        let mut active = BTreeSet::new();
        auditor.scan(*next_id, false, false, false, &mut active, &mut next_acc);
    }
    let mut init_acc = ScanAcc::default();
    if let Some(init_id) = resolve_init(&auditor, config) {
        let mut active = BTreeSet::new();
        auditor.scan(init_id, false, false, false, &mut active, &mut init_acc);
    }

    let mut concurrency_consts: BTreeSet<Nid> = next_acc.bound_consts.clone();
    for &cid in &init_acc.init_fcn_consts {
        if next_acc.all_consts.contains(&cid) {
            concurrency_consts.insert(cid);
        }
    }
    let range_consts: BTreeSet<Nid> = next_acc
        .range_consts
        .union(&init_acc.range_consts)
        .copied()
        .collect();

    if let Some(cfg) = config {
        check_concurrency_bounds(
            &auditor,
            cfg,
            &concurrency_consts,
            &range_consts,
            &mut findings,
        );
    }

    let has_net_var = variables
        .iter()
        .any(|v| matches_any_token(v, NETWORK_VAR_TOKENS));
    let has_role_var = variables
        .iter()
        .any(|v| matches_any_token(v, ROLE_VAR_TOKENS));
    let is_distributed = has_net_var || (!concurrency_consts.is_empty() && has_role_var);
    if is_distributed {
        if let Some((next_name, _)) = &next_resolved {
            let has_failure = next_acc
                .tokens
                .iter()
                .any(|tok| matches_any_substr(tok, FAILURE_TOKENS));
            if !has_failure {
                findings.push(AuditFinding {
                    code: FindingCode::MissingFailureModes,
                    symbol: next_name.clone(),
                    detail: "distributed Next action has no failure or retry branch".to_string(),
                    remediation: "Add loss, timeout, crash, abort, or retry transitions."
                        .to_string(),
                });
            }
        }
    }

    if config.is_some() {
        for (&vid, vname) in &auditor.vars {
            if ignore_pcal_pc && vname == "pc" {
                continue;
            }
            if !covered_vars.contains(&vid) {
                findings.push(AuditFinding {
                    code: FindingCode::DisconnectedState,
                    symbol: vname.clone(),
                    detail: "variable is not checked by any invariant or property".to_string(),
                    remediation: "Constrain this variable in an invariant or temporal property."
                        .to_string(),
                });
            }
        }
    }

    findings.sort_by(|a, b| (a.code, &a.symbol).cmp(&(b.code, &b.symbol)));
    findings.dedup_by(|a, b| a.code == b.code && a.symbol == b.symbol);
    let status = if findings.is_empty() {
        AuditStatus::Pass
    } else {
        AuditStatus::QualityWeak
    };
    AuditReport {
        status,
        findings,
        variables,
        constants,
        invariants,
        properties,
    }
}

fn check_invariants_and_props(
    auditor: &Auditor<'_>,
    cfg: &ModelConfig,
    covered_vars: &mut BTreeSet<Nid>,
    findings: &mut Vec<AuditFinding>,
) {
    for inv_name in &cfg.invariants {
        let Some(&inv_id) = auditor.ops_by_name.get(inv_name) else {
            continue;
        };
        let mut active = BTreeSet::new();
        let trivial = auditor.trivial_reason(inv_id, &mut active);
        let mut acc = ScanAcc::default();
        let mut scan_active = BTreeSet::new();
        auditor.scan(inv_id, false, false, false, &mut scan_active, &mut acc);
        covered_vars.extend(acc.vars.iter().copied());
        if let Some(reason) = trivial {
            findings.push(AuditFinding {
                code: FindingCode::TrivialInvariant,
                symbol: inv_name.clone(),
                detail: reason.to_string(),
                remediation: "Replace with a state-dependent safety predicate.".to_string(),
            });
        } else if acc.vars.is_empty() && !auditor.vars.is_empty() {
            findings.push(AuditFinding {
                code: FindingCode::TrivialInvariant,
                symbol: inv_name.clone(),
                detail: "invariant references zero state variables".to_string(),
                remediation: "Reference at least one state variable in this invariant.".to_string(),
            });
        }
    }
    for prop_name in &cfg.properties {
        if let Some(&prop_id) = auditor.ops_by_name.get(prop_name) {
            let mut acc = ScanAcc::default();
            let mut scan_active = BTreeSet::new();
            auditor.scan(prop_id, false, false, false, &mut scan_active, &mut acc);
            covered_vars.extend(acc.vars.iter().copied());
        }
    }
}

fn check_concurrency_bounds(
    auditor: &Auditor<'_>,
    cfg: &ModelConfig,
    concurrency_consts: &BTreeSet<Nid>,
    range_consts: &BTreeSet<Nid>,
    findings: &mut Vec<AuditFinding>,
) {
    for &cid in concurrency_consts {
        let cname = &auditor.consts[&cid];
        if let Some(val) = lookup_const_value(cfg, cname) {
            match val {
                ConfigValue::Set(items) if items.len() <= 1 => {
                    findings.push(AuditFinding {
                        code: FindingCode::UnderSampledConcurrency,
                        symbol: cname.clone(),
                        detail: format!("set bound has size {}", items.len()),
                        remediation: "Assign at least two elements to exercise interleavings."
                            .to_string(),
                    });
                }
                ConfigValue::Int(n) if *n <= 1 && range_consts.contains(&cid) => {
                    findings.push(AuditFinding {
                        code: FindingCode::UnderSampledConcurrency,
                        symbol: cname.clone(),
                        detail: format!("range bound is {n}"),
                        remediation: "Increase this bound to at least 2 for concurrency."
                            .to_string(),
                    });
                }
                _ => {}
            }
        }
    }
}

fn resolve_next(auditor: &Auditor<'_>, config: Option<&ModelConfig>) -> Option<(String, Nid)> {
    if let Some(cfg) = config {
        if !cfg.next.is_empty() {
            if let Some(&id) = auditor.ops_by_name.get(&cfg.next) {
                return Some((cfg.next.clone(), id));
            }
        }
        if !cfg.spec.is_empty() {
            if let Some(&spec_id) = auditor.ops_by_name.get(&cfg.spec) {
                if let Some(next_id) = auditor.extract_spec_next(spec_id) {
                    let name = auditor.op_name(next_id).unwrap_or("Next").to_string();
                    return Some((name, next_id));
                }
            }
        }
    }
    auditor
        .ops_by_name
        .get("Next")
        .copied()
        .map(|id| ("Next".to_string(), id))
}

fn resolve_init(auditor: &Auditor<'_>, config: Option<&ModelConfig>) -> Option<Nid> {
    if let Some(cfg) = config {
        if !cfg.init.is_empty() {
            if let Some(&id) = auditor.ops_by_name.get(&cfg.init) {
                return Some(id);
            }
        }
        if !cfg.spec.is_empty() {
            if let Some(&spec_id) = auditor.ops_by_name.get(&cfg.spec) {
                if let Some(init_id) = auditor.extract_spec_init(spec_id) {
                    return Some(init_id);
                }
            }
        }
    }
    auditor.ops_by_name.get("Init").copied()
}

fn lookup_const_value<'a>(cfg: &'a ModelConfig, name: &str) -> Option<&'a ConfigValue> {
    if let Some(line) = cfg.constants.iter().find(|c| c.name == name) {
        return line.values.last();
    }
    for lines in cfg.mod_constants.values() {
        if let Some(line) = lines.iter().find(|c| c.name == name) {
            return line.values.last();
        }
    }
    None
}

fn matches_any_token(ident: &str, list: &[&str]) -> bool {
    let lower = ident.to_ascii_lowercase();
    if list.iter().any(|&k| lower == k) {
        return true;
    }
    lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|part| list.contains(&part))
        || list.iter().any(|&k| k.len() >= 4 && lower.contains(k))
}

fn matches_any_substr(text: &str, list: &[&str]) -> bool {
    let lower = text.to_ascii_lowercase();
    list.iter().any(|&k| lower.contains(k))
}

#[cfg(test)]
#[path = "audit_tests.rs"]
mod tests;
