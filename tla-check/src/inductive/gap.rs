use std::collections::BTreeMap;
use std::time::Instant;

use tla_eval::lock::lock;
use tla_eval::tool::Tool;
use tla_sema::audit::ModelConfig;
use tla_sema::graph::Nid;
use tla_sema::sema::Sema;
use tla_value::Value;

use crate::symbolic::{check_symbolic, SymbolicConfig, SymbolicStatus};

use super::cti::{CtiWitness, ScalarVal};
use super::gap_bfs::{run_gap_bfs, BfsOutcome, GapBfsInput};
use super::{check_inductive, InductiveStatus};

pub const DEFAULT_GAP_MAX_STATES: usize = 50_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GapVerdict {
    InductiveProved,
    ReachableBug,
    UnreachableExhaustive,
    UnknownBounded,
    Refused,
}

impl GapVerdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InductiveProved => "INDUCTIVE_PROVED",
            Self::ReachableBug => "REACHABLE_BUG",
            Self::UnreachableExhaustive => "UNREACHABLE_EXHAUSTIVE",
            Self::UnknownBounded => "UNKNOWN_BOUNDED",
            Self::Refused => "REFUSED",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GapSource {
    Inductive4D,
    Symbolic4F,
    None,
}

impl GapSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Inductive4D => "4D",
            Self::Symbolic4F => "4F",
            Self::None => "none",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GapConfig {
    pub max_states: usize,
    pub max_depth: Option<usize>,
    pub max_time_secs: Option<u64>,
    pub symbolic_depth: usize,
}

impl Default for GapConfig {
    fn default() -> Self {
        Self {
            max_states: DEFAULT_GAP_MAX_STATES,
            max_depth: None,
            max_time_secs: None,
            symbolic_depth: crate::symbolic::DEFAULT_SYMBOLIC_DEPTH,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GapGuards {
    pub exact_domain_match: bool,
    pub zero_constraints: bool,
    pub view_lossless_or_absent: bool,
    pub symmetry_active: bool,
    pub canonical_orbit_checked: bool,
    pub queue_empty: bool,
    pub truncated: bool,
    pub downgrade_reasons: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GapStep {
    pub step: usize,
    pub action: String,
    pub span: String,
    pub changes: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GapCti {
    pub source: GapSource,
    pub obligation_kind: String,
    pub invariant: String,
    pub pre_state: Vec<(String, String)>,
    pub post_state: Vec<(String, String)>,
    pub cti_delta: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InductiveGapReport {
    pub verdict: GapVerdict,
    pub proof: bool,
    pub source: GapSource,
    pub why: String,
    pub cti: Option<GapCti>,
    pub guards: GapGuards,
    pub reachability_steps: Vec<GapStep>,
    pub distinct_states: usize,
    pub generated_states: u64,
    pub max_depth_reached: usize,
    pub queue_remaining: usize,
    pub elapsed_ms: u128,
}

struct CandidateCti {
    source: GapSource,
    obligation_kind: String,
    invariant: String,
    witness: CtiWitness,
    opaque_4d: bool,
}

pub fn analyze_inductive_gap(
    sema: &mut Sema,
    root_mod: Nid,
    parsed_cfg: &ModelConfig,
    tool: &Tool,
    cfg: &GapConfig,
) -> InductiveGapReport {
    let started = Instant::now();
    let (var_names, has_constraints, symmetry_active) = {
        let spec = lock(&tool.spec);
        let names: Vec<String> = spec
            .variables
            .iter()
            .map(|&vid| tool.sema.name(vid).to_string())
            .collect();
        let has_c = !spec.model_constraints.is_empty() || !spec.action_constraints.is_empty();
        let sym = spec.perms.as_ref().is_some_and(|p| !p.is_empty())
            || spec.ordinal_sym.as_ref().is_some_and(|o| !o.is_trivial());
        (names, has_c, sym)
    };
    let view_lossless_or_absent = crate::checker::liveness::is_view_lossless(tool);

    let mut guards = GapGuards {
        exact_domain_match: true,
        zero_constraints: !has_constraints,
        view_lossless_or_absent,
        symmetry_active,
        canonical_orbit_checked: false,
        queue_empty: false,
        truncated: false,
        downgrade_reasons: Vec::new(),
    };
    if !guards.zero_constraints {
        push_reason(&mut guards.downgrade_reasons, "constraint_present");
    }
    if !guards.view_lossless_or_absent {
        push_reason(&mut guards.downgrade_reasons, "lossy_view");
    }

    let candidate = match collect_candidate(sema, root_mod, parsed_cfg, cfg.symbolic_depth) {
        CandidateStep::Refused(why) => {
            return InductiveGapReport {
                verdict: GapVerdict::Refused,
                proof: false,
                source: GapSource::None,
                why,
                cti: None,
                guards,
                reachability_steps: Vec::new(),
                distinct_states: 0,
                generated_states: 0,
                max_depth_reached: 0,
                queue_remaining: 0,
                elapsed_ms: started.elapsed().as_millis(),
            };
        }
        CandidateStep::Proved(source, why) => {
            guards.exact_domain_match = true;
            guards.queue_empty = true;
            return InductiveGapReport {
                verdict: GapVerdict::InductiveProved,
                proof: true,
                source,
                why,
                cti: None,
                guards,
                reachability_steps: Vec::new(),
                distinct_states: 0,
                generated_states: 0,
                max_depth_reached: 0,
                queue_remaining: 0,
                elapsed_ms: started.elapsed().as_millis(),
            };
        }
        CandidateStep::NoCti {
            source,
            why,
            opaque,
            domain_reason,
        } => {
            if opaque {
                guards.exact_domain_match = false;
                push_reason(&mut guards.downgrade_reasons, domain_reason);
            } else {
                push_reason(&mut guards.downgrade_reasons, domain_reason);
            }
            return InductiveGapReport {
                verdict: GapVerdict::UnknownBounded,
                proof: false,
                source,
                why,
                cti: None,
                guards,
                reachability_steps: Vec::new(),
                distinct_states: 0,
                generated_states: 0,
                max_depth_reached: 0,
                queue_remaining: 0,
                elapsed_ms: started.elapsed().as_millis(),
            };
        }
        CandidateStep::Cti(c) => c,
    };

    if candidate.opaque_4d {
        guards.exact_domain_match = false;
        push_reason(&mut guards.downgrade_reasons, "opaque_4d_formula");
    }

    let target_pre_slots = convert_witness_slots(&var_names, &candidate.witness.pre_state);
    if target_pre_slots.is_none() || !constants_match(tool, &candidate.witness.consts) {
        guards.exact_domain_match = false;
        push_reason(&mut guards.downgrade_reasons, "domain_mismatch");
    }

    let gap_cti = build_gap_cti(&candidate);
    let bfs_in = GapBfsInput {
        invariant_name: &candidate.invariant,
        var_names: &var_names,
        symmetry_active,
        cfg,
        started,
    };

    let outcome = run_gap_bfs(tool, &bfs_in);
    guards.canonical_orbit_checked = outcome.canonical_orbit_checked;
    guards.queue_empty = outcome.queue_remaining == 0;
    guards.truncated = outcome.truncated;
    for r in outcome.truncation_reasons {
        push_reason(&mut guards.downgrade_reasons, &r);
    }

    let (verdict, why) = match outcome.status {
        BfsOutcome::Reachable => {
            guards.downgrade_reasons.clear();
            (
                GapVerdict::ReachableBug,
                format!(
                    "Invariant {} is reachable-violated from Init in {} step(s).",
                    candidate.invariant,
                    outcome.steps.len().saturating_sub(1)
                ),
            )
        }
        BfsOutcome::Completed => {
            let can_prove_unreachable = guards.queue_empty
                && !guards.truncated
                && guards.exact_domain_match
                && guards.zero_constraints
                && guards.view_lossless_or_absent
                && (!guards.symmetry_active || guards.canonical_orbit_checked);
            if can_prove_unreachable {
                (
                    GapVerdict::UnreachableExhaustive,
                    format!(
                        "CTI for {} is unreachable across all {} distinct reachable state(s).",
                        candidate.invariant, outcome.distinct_states
                    ),
                )
            } else {
                (
                    GapVerdict::UnknownBounded,
                    format!(
                        "No reachable violation found for {}, but exhaustiveness guards failed ({}).",
                        candidate.invariant,
                        guards.downgrade_reasons.join(", ")
                    ),
                )
            }
        }
        BfsOutcome::Error(msg) => {
            guards.truncated = true;
            push_reason(&mut guards.downgrade_reasons, "bfs_error");
            (GapVerdict::UnknownBounded, msg)
        }
    };

    InductiveGapReport {
        verdict,
        proof: false,
        source: candidate.source,
        why,
        cti: Some(gap_cti),
        guards,
        reachability_steps: outcome.steps,
        distinct_states: outcome.distinct_states,
        generated_states: outcome.generated_states,
        max_depth_reached: outcome.max_depth_reached,
        queue_remaining: outcome.queue_remaining,
        elapsed_ms: started.elapsed().as_millis(),
    }
}

enum CandidateStep {
    Refused(String),
    Proved(GapSource, String),
    NoCti {
        source: GapSource,
        why: String,
        opaque: bool,
        domain_reason: &'static str,
    },
    Cti(CandidateCti),
}

fn collect_candidate(
    sema: &mut Sema,
    root_mod: Nid,
    parsed_cfg: &ModelConfig,
    symbolic_depth: usize,
) -> CandidateStep {
    let ind = check_inductive(sema, root_mod, parsed_cfg);
    match ind.status {
        InductiveStatus::Refused => CandidateStep::Refused(ind.why),
        InductiveStatus::Proved => CandidateStep::Proved(GapSource::Inductive4D, ind.why),
        InductiveStatus::Refuted => {
            let opaque_4d = ind
                .obligations
                .iter()
                .any(|o| o.reason.starts_with("opaque formula:"));
            let Some(bad) = ind
                .obligations
                .iter()
                .find(|o| o.status == InductiveStatus::Refuted && o.cti.is_some())
            else {
                return CandidateStep::NoCti {
                    source: GapSource::Inductive4D,
                    why: ind.why,
                    opaque: opaque_4d,
                    domain_reason: "no_cti_synthesized",
                };
            };
            CandidateStep::Cti(CandidateCti {
                source: GapSource::Inductive4D,
                obligation_kind: bad.kind.as_str().to_string(),
                invariant: bad.invariant.clone(),
                witness: bad.cti.clone().expect("checked cti"),
                opaque_4d,
            })
        }
        InductiveStatus::Inconclusive => {
            let sym = check_symbolic(
                sema,
                root_mod,
                parsed_cfg,
                SymbolicConfig {
                    max_depth: symbolic_depth,
                },
            );
            match sym.status {
                SymbolicStatus::Refused => CandidateStep::Refused(sym.why),
                SymbolicStatus::Proved => CandidateStep::Proved(GapSource::Symbolic4F, sym.why),
                SymbolicStatus::Refuted => {
                    let Some(bad) = sym
                        .results
                        .iter()
                        .find(|r| r.status == SymbolicStatus::Refuted && !r.trace.is_empty())
                    else {
                        return CandidateStep::NoCti {
                            source: GapSource::Symbolic4F,
                            why: sym.why,
                            opaque: false,
                            domain_reason: "no_cti_synthesized",
                        };
                    };
                    let n = bad.trace.len();
                    let pre = if n >= 2 {
                        bad.trace[n - 2].clone()
                    } else {
                        bad.trace[0].clone()
                    };
                    let post = bad.trace[n - 1].clone();
                    let wit = CtiWitness {
                        pre_state: pre,
                        post_state: post,
                        consts: BTreeMap::new(),
                    };
                    CandidateStep::Cti(CandidateCti {
                        source: GapSource::Symbolic4F,
                        obligation_kind: if n >= 2 { "step" } else { "init" }.to_string(),
                        invariant: bad.invariant.clone(),
                        witness: wit,
                        opaque_4d: false,
                    })
                }
                SymbolicStatus::Inconclusive => {
                    let opaque_any = ind
                        .obligations
                        .iter()
                        .any(|o| o.reason.starts_with("opaque formula:"))
                        || sym.why.to_ascii_lowercase().contains("opaque");
                    CandidateStep::NoCti {
                        source: GapSource::Symbolic4F,
                        why: sym.why,
                        opaque: opaque_any,
                        domain_reason: if opaque_any {
                            "opaque_4d_formula"
                        } else {
                            "no_cti_synthesized"
                        },
                    }
                }
            }
        }
    }
}

fn convert_witness_slots(
    var_names: &[String],
    pre_state: &BTreeMap<String, ScalarVal>,
) -> Option<Vec<Value>> {
    if var_names.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(var_names.len());
    for name in var_names {
        let sv = pre_state.get(name)?;
        out.push(scalar_to_value(sv)?);
    }
    Some(out)
}

fn scalar_to_value(sv: &ScalarVal) -> Option<Value> {
    match sv {
        ScalarVal::Int(v) => i32::try_from(*v).ok().map(Value::Int),
        ScalarVal::Bool(b) => Some(Value::Bool(*b)),
        ScalarVal::Str(s) => Some(Value::Str(tla_intern::intern(s))),
    }
}

fn constants_match(tool: &Tool, consts: &BTreeMap<String, ScalarVal>) -> bool {
    if consts.is_empty() {
        return true;
    }
    let spec = lock(&tool.spec);
    for (name, sv) in consts {
        let Some(line) = spec.config.constants.iter().find(|c| c.name == *name) else {
            return false;
        };
        if line.values.len() != 1 {
            return false;
        }
        let matched = match (&line.values[0], sv) {
            (tla_sema::audit::ConfigValue::Int(a), ScalarVal::Int(b)) => i128::from(*a) == *b,
            (tla_sema::audit::ConfigValue::Bool(a), ScalarVal::Bool(b)) => a == b,
            (tla_sema::audit::ConfigValue::Str(a), ScalarVal::Str(b)) => a == b,
            _ => false,
        };
        if !matched {
            return false;
        }
    }
    true
}

fn build_gap_cti(c: &CandidateCti) -> GapCti {
    let pre_state: Vec<(String, String)> = c
        .witness
        .pre_state
        .iter()
        .map(|(k, v)| (k.clone(), v.display_value()))
        .collect();
    let post_state: Vec<(String, String)> = c
        .witness
        .post_state
        .iter()
        .map(|(k, v)| (k.clone(), v.display_value()))
        .collect();
    let mut cti_delta = Vec::new();
    for (k, v) in &c.witness.post_state {
        if c.witness.pre_state.get(k) != Some(v) {
            cti_delta.push((format!("{k}'"), v.display_value()));
        }
    }
    if cti_delta.is_empty() {
        for (k, v) in &c.witness.pre_state {
            cti_delta.push((k.clone(), v.display_value()));
        }
    }
    GapCti {
        source: c.source,
        obligation_kind: c.obligation_kind.clone(),
        invariant: c.invariant.clone(),
        pre_state,
        post_state,
        cti_delta,
    }
}

fn push_reason(list: &mut Vec<String>, reason: &str) {
    if !list.iter().any(|r| r == reason) {
        list.push(reason.to_string());
    }
}
