use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

use tla_eval::lock::lock;
use tla_eval::state::StateMut;
use tla_eval::tool::Tool;
use tla_sema::graph::{Data, Nid};
use tla_sema::sema::Sema;
use tla_value::spin::lock as vlock;
use tla_value::Value;

pub const DEFAULT_MAX_FRONTIER: usize = 1024;
pub const HARD_MAX_FRONTIER: usize = 10_000;
pub const HARD_MAX_SILENT_DEPTH: usize = 4;
pub const HARD_MAX_EXPANSIONS_PER_STEP: usize = 4_096;
pub const HARD_MAX_TOTAL_EXPANSIONS: usize = 100_000;
const MAX_AST_WALK_DEPTH: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceValue {
    Null,
    Bool(bool),
    Int(i128),
    Rational { num: i128, den: i128 },
    Str(String),
    Seq(Vec<TraceValue>),
    Record(Vec<(String, TraceValue)>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceEvent {
    pub line: usize,
    pub seq: Option<i128>,
    pub action: Option<String>,
    pub bindings: Vec<(String, TraceValue)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceValidateConfig {
    pub max_frontier: usize,
    pub max_silent_depth: usize,
    pub max_expansions_per_step: usize,
    pub max_total_expansions: usize,
    pub dropped_fields: Vec<String>,
}

impl Default for TraceValidateConfig {
    fn default() -> Self {
        Self {
            max_frontier: DEFAULT_MAX_FRONTIER,
            max_silent_depth: 0,
            max_expansions_per_step: HARD_MAX_EXPANSIONS_PER_STEP,
            max_total_expansions: HARD_MAX_TOTAL_EXPANSIONS,
            dropped_fields: Vec::new(),
        }
    }
}

impl TraceValidateConfig {
    pub fn clamped(&self) -> Self {
        Self {
            max_frontier: self.max_frontier.clamp(1, HARD_MAX_FRONTIER),
            max_silent_depth: self.max_silent_depth.min(HARD_MAX_SILENT_DEPTH),
            max_expansions_per_step: self
                .max_expansions_per_step
                .clamp(1, HARD_MAX_EXPANSIONS_PER_STEP),
            max_total_expansions: self
                .max_total_expansions
                .clamp(1, HARD_MAX_TOTAL_EXPANSIONS),
            dropped_fields: self.dropped_fields.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraceVerdict {
    ValidPrefix,
    InvalidTrace,
    InconclusiveBounded,
    RefusedUnsoundProjection,
    RefusedVacuousCoverage,
    RefusedTemporalLiveness,
    RefusedReorderedLog,
}

impl TraceVerdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ValidPrefix => "TRACE_VALID_PREFIX",
            Self::InvalidTrace => "TRACE_INVALID",
            Self::InconclusiveBounded => "TRACE_INCONCLUSIVE_BOUNDED",
            Self::RefusedUnsoundProjection => "TRACE_UNSOUND_PROJECTION",
            Self::RefusedVacuousCoverage => "TRACE_VACUOUS_COVERAGE",
            Self::RefusedTemporalLiveness => "TRACE_TEMPORAL_UNSUPPORTED",
            Self::RefusedReorderedLog => "TRACE_REORDERED_LOG",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardFailure {
    pub step: usize,
    pub line: usize,
    pub action: String,
    pub span: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceValidateReport {
    pub verdict: TraceVerdict,
    pub proof: bool,
    pub why: String,
    pub steps_validated: usize,
    pub total_steps: usize,
    pub max_frontier_seen: usize,
    pub total_expansions: usize,
    pub truncated: bool,
    pub truncation_reason: Option<String>,
    pub failed_step: Option<usize>,
    pub failed_line: Option<usize>,
    pub guard_failures: Vec<GuardFailure>,
    pub elapsed_ms: u128,
}

pub fn collect_invariant_vars(tool: &Tool) -> Vec<(String, Vec<String>)> {
    let (var_ids, invariants) = {
        let spec = lock(&tool.spec);
        (spec.variables.clone(), spec.invariants.clone())
    };
    let var_set: HashSet<Nid> = var_ids.iter().copied().collect();
    let mut out = Vec::with_capacity(invariants.len());
    for (act, inv_name) in invariants {
        let mut visited_nodes = HashSet::new();
        let mut found_vars = HashSet::new();
        walk_vars(
            &tool.sema,
            act.pred,
            &var_set,
            &mut visited_nodes,
            &mut found_vars,
            0,
        );
        let mut names: Vec<String> = found_vars
            .into_iter()
            .map(|nid| tool.sema.name(nid).to_string())
            .collect();
        names.sort();
        out.push((inv_name, names));
    }
    out
}

fn walk_vars(
    sema: &Sema,
    node: Nid,
    var_set: &HashSet<Nid>,
    visited: &mut HashSet<Nid>,
    found: &mut HashSet<Nid>,
    depth: usize,
) {
    if node.is_null() || depth > MAX_AST_WALK_DEPTH || !visited.insert(node) {
        return;
    }
    if var_set.contains(&node) {
        found.insert(node);
        return;
    }
    match &sema.node(node).data {
        Data::OpDecl(_) => {}
        Data::OpDef(def) => {
            walk_vars(sema, def.body, var_set, visited, found, depth + 1);
        }
        Data::OpAppl(appl) => {
            walk_vars(sema, appl.operator, var_set, visited, found, depth + 1);
            for &r in &appl.ranges {
                walk_vars(sema, r, var_set, visited, found, depth + 1);
            }
            for &op in &appl.operands {
                walk_vars(sema, op, var_set, visited, found, depth + 1);
            }
        }
        Data::Label(lb) => {
            walk_vars(sema, lb.body, var_set, visited, found, depth + 1);
        }
        Data::LetIn(li) => {
            for &d in &li.op_defs {
                walk_vars(sema, d, var_set, visited, found, depth + 1);
            }
            walk_vars(sema, li.body, var_set, visited, found, depth + 1);
        }
        Data::SubstIn(si) | Data::ApSubstIn(si) => {
            for s in &si.substs {
                walk_vars(sema, s.expr, var_set, visited, found, depth + 1);
            }
            walk_vars(sema, si.body, var_set, visited, found, depth + 1);
        }
        _ => {}
    }
}

pub fn matches_bindings(
    var_names: &[String],
    state: &StateMut,
    bindings: &[(String, TraceValue)],
) -> Result<Option<(String, String, String)>, String> {
    for (name, expected) in bindings {
        let Some(pos) = var_names.iter().position(|v| v == name) else {
            return Err(format!("unknown state variable '{name}' in trace"));
        };
        let Some(actual) = state.value_at(pos) else {
            return Ok(Some((
                name.clone(),
                format_trace_value(expected),
                "null".to_string(),
            )));
        };
        if !value_matches(actual, expected)? {
            let actual_text = actual.text().map_err(|err| err.message.clone())?;
            return Ok(Some((
                name.clone(),
                format_trace_value(expected),
                actual_text,
            )));
        }
    }
    Ok(None)
}

fn value_matches(actual: &Value, expected: &TraceValue) -> Result<bool, String> {
    match expected {
        TraceValue::Null => Ok(matches!(actual, Value::Null | Value::Undef)),
        TraceValue::Bool(b) => Ok(matches!(actual, Value::Bool(v) if v == b)),
        TraceValue::Int(n) => {
            if let Value::Int(v) = actual {
                return Ok(i128::from(*v) == *n);
            }
            let text = actual.text().map_err(|err| err.message.clone())?;
            Ok(text.trim() == n.to_string())
        }
        TraceValue::Rational { num, den } => {
            let text = actual.text().map_err(|err| err.message.clone())?;
            let trimmed = text.trim();
            Ok(trimmed == format!("{num}/{den}"))
        }
        TraceValue::Str(s) => match actual {
            Value::Str(tok) => {
                if tla_intern::text_of(*tok).is_some_and(|t| t.as_ref() == s.as_str()) {
                    return Ok(true);
                }
                let text = actual.text().map_err(|err| err.message.clone())?;
                Ok(text.trim() == s.trim())
            }
            Value::Model(mv) => {
                Ok(tla_intern::text_of(mv.val).is_some_and(|t| t.as_ref() == s.as_str()))
            }
            _ => {
                let text = actual.text().map_err(|err| err.message.clone())?;
                Ok(text.trim() == s.trim())
            }
        },
        TraceValue::Seq(items) => match actual {
            Value::Tuple(tup) => {
                if tup.elems.len() != items.len() {
                    return Ok(false);
                }
                for (a, e) in tup.elems.iter().zip(items.iter()) {
                    if !value_matches(a, e)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Value::Set(set) => {
                let elems = vlock(&set.elems).clone();
                if elems.len() != items.len() {
                    return Ok(false);
                }
                for (a, e) in elems.iter().zip(items.iter()) {
                    if !value_matches(a, e)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            _ => Ok(false),
        },
        TraceValue::Record(fields) => match actual {
            Value::Record(rec) => {
                let names = rec.names_vec();
                let values = vlock(&rec.values);
                if names.len() != fields.len() || values.len() != fields.len() {
                    return Ok(false);
                }
                for (k, exp_v) in fields {
                    let Some(idx) = names
                        .iter()
                        .position(|tok| tla_intern::text_of(*tok).as_deref() == Some(k.as_str()))
                    else {
                        return Ok(false);
                    };
                    if !value_matches(&values[idx], exp_v)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            _ => Ok(false),
        },
    }
}

fn format_trace_value(val: &TraceValue) -> String {
    match val {
        TraceValue::Null => "null".to_string(),
        TraceValue::Bool(b) => {
            if *b {
                "TRUE".to_string()
            } else {
                "FALSE".to_string()
            }
        }
        TraceValue::Int(n) => n.to_string(),
        TraceValue::Rational { num, den } => format!("{num}/{den}"),
        TraceValue::Str(s) => format!("\"{s}\""),
        TraceValue::Seq(items) => {
            let parts: Vec<String> = items.iter().map(format_trace_value).collect();
            format!("<<{}>>", parts.join(", "))
        }
        TraceValue::Record(fields) => {
            let parts: Vec<String> = fields
                .iter()
                .map(|(k, v)| format!("{k} |-> {}", format_trace_value(v)))
                .collect();
            format!("[{}]", parts.join(", "))
        }
    }
}

pub fn states_equal(a: &StateMut, b: &StateMut) -> bool {
    a.with_values(|va| {
        b.with_values(|vb| {
            if va.len() != vb.len() {
                return false;
            }
            for (sa, sb) in va.iter().zip(vb.iter()) {
                match (sa, sb) {
                    (Some(xa), Some(xb)) => match xa.equals(xb) {
                        Ok(true) => {}
                        _ => return false,
                    },
                    (None, None) => {}
                    _ => return false,
                }
            }
            true
        })
    })
}

pub(crate) enum InsertResult {
    Added,
    Duplicate,
    CapExceeded,
}

pub(crate) struct Frontier {
    buckets: HashMap<u64, Vec<Arc<StateMut>>>,
    pub(crate) states: Vec<Arc<StateMut>>,
}

impl Frontier {
    pub(crate) fn new() -> Self {
        Self {
            buckets: HashMap::new(),
            states: Vec::new(),
        }
    }

    pub(crate) fn insert(&mut self, fp: u64, state: Arc<StateMut>, cap: usize) -> InsertResult {
        if self
            .buckets
            .get(&fp)
            .is_some_and(|list| list.iter().any(|existing| states_equal(existing, &state)))
        {
            return InsertResult::Duplicate;
        }
        if self.states.len() >= cap {
            return InsertResult::CapExceeded;
        }
        self.buckets.entry(fp).or_default().push(Arc::clone(&state));
        self.states.push(state);
        InsertResult::Added
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.states.is_empty()
    }

    pub(crate) fn len(&self) -> usize {
        self.states.len()
    }
}

pub(crate) fn early_refusal(
    verdict: TraceVerdict,
    why: String,
    total_steps: usize,
    failed_step: Option<usize>,
    failed_line: Option<usize>,
    started: Instant,
) -> TraceValidateReport {
    TraceValidateReport {
        verdict,
        proof: false,
        why,
        steps_validated: 0,
        total_steps,
        max_frontier_seen: 0,
        total_expansions: 0,
        truncated: false,
        truncation_reason: None,
        failed_step,
        failed_line,
        guard_failures: Vec::new(),
        elapsed_ms: started.elapsed().as_millis(),
    }
}
