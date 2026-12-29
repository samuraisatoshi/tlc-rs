use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use tla_eval::context::Context;
use tla_eval::opcode::eval_control;
use tla_eval::state::State;
use tla_eval::tool::ToolInner;
use tla_sema::graph::{Data, Nid};
use tla_value::error::VResult;
use tla_value::Value;

use crate::options::VacuityMode;

#[path = "vacuity_extract.rs"]
mod extract;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VacuityKind {
    InvariantAntecedent,
    LeadstoAntecedent,
    FairnessNeverEnabled,
}

impl VacuityKind {
    pub fn as_code(self) -> &'static str {
        match self {
            VacuityKind::InvariantAntecedent => "VACUOUS_INVARIANT_ANTECEDENT",
            VacuityKind::LeadstoAntecedent => "VACUOUS_LEADSTO_ANTECEDENT",
            VacuityKind::FairnessNeverEnabled => "VACUOUS_FAIRNESS_NEVER_ENABLED",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VacuityFinding {
    pub kind: VacuityKind,
    pub symbol: String,
    pub formula: String,
}

struct VacuityMeta {
    kind: VacuityKind,
    symbol: String,
    formula: String,
    witnessed: AtomicBool,
}

pub(super) struct VacuityState {
    metas: Vec<VacuityMeta>,
    remaining: AtomicUsize,
}

impl VacuityState {
    fn new(raw: Vec<(VacuityKind, String, String)>) -> Self {
        let count = raw.len();
        let metas = raw
            .into_iter()
            .map(|(kind, symbol, formula)| VacuityMeta {
                kind,
                symbol,
                formula,
                witnessed: AtomicBool::new(false),
            })
            .collect();
        Self {
            metas,
            remaining: AtomicUsize::new(count),
        }
    }

    #[inline]
    pub(super) fn is_done(&self) -> bool {
        self.remaining.load(Ordering::Relaxed) == 0
    }

    #[inline]
    pub(super) fn is_witnessed(&self, idx: usize) -> bool {
        self.metas[idx].witnessed.load(Ordering::Relaxed)
    }

    pub(super) fn mark_witnessed(&self, idx: usize) {
        if !self.metas[idx].witnessed.swap(true, Ordering::AcqRel) {
            self.remaining.fetch_sub(1, Ordering::AcqRel);
        }
    }

    pub(super) fn unwitnessed(&self) -> Vec<VacuityFinding> {
        self.metas
            .iter()
            .filter(|m| !m.witnessed.load(Ordering::Acquire))
            .map(|m| VacuityFinding {
                kind: m.kind,
                symbol: m.symbol.clone(),
                formula: m.formula.clone(),
            })
            .collect()
    }
}

#[derive(Clone)]
pub(super) enum EvalStep {
    Subst(Nid),
    OpCall { def: Nid, args: Vec<Nid> },
    Quant(Nid),
    Guard(Nid),
}

#[derive(Clone)]
pub(super) enum LeafProbe {
    EvalTrue(Nid),
    Enabled { action: Nid, subscript: Nid },
}

pub(super) struct Probe {
    pub(super) root_con: Context,
    pub(super) steps: Vec<EvalStep>,
    pub(super) leaf: LeafProbe,
}

pub(super) struct Extracted {
    pub(super) probes: Vec<Probe>,
    pub(super) metas: Vec<(VacuityKind, String, String)>,
}

pub(super) struct VacuityPlan {
    probes: Vec<Probe>,
    state: Arc<VacuityState>,
}

pub(crate) struct VacuityHandle {
    pub(super) mode: VacuityMode,
    pub(super) state: Arc<VacuityState>,
    pub(super) plan: VacuityPlan,
    pub(super) failed: bool,
}

impl VacuityHandle {
    pub(crate) fn new(tool: &ToolInner, mode: VacuityMode) -> Option<Self> {
        if mode == VacuityMode::Off {
            return None;
        }
        let (plan, state) = VacuityPlan::extract(tool);
        Some(Self {
            mode,
            state,
            plan,
            failed: false,
        })
    }

    pub(super) fn observe(&self, tool: &ToolInner, state: &State) {
        self.plan.observe_state(tool, state);
    }

    pub(super) fn is_failed(&self) -> bool {
        self.failed
    }
}

impl VacuityPlan {
    pub(super) fn extract(tool: &ToolInner) -> (Self, Arc<VacuityState>) {
        let extracted = extract::collect_all(tool);
        let state = Arc::new(VacuityState::new(extracted.metas));
        let plan = Self {
            probes: extracted.probes,
            state: Arc::clone(&state),
        };
        (plan, state)
    }

    pub(super) fn unshared_copy(&self) -> Self {
        Self {
            probes: self
                .probes
                .iter()
                .map(|p| Probe {
                    root_con: p.root_con.unshared_copy(),
                    steps: p.steps.clone(),
                    leaf: p.leaf.clone(),
                })
                .collect(),
            state: Arc::clone(&self.state),
        }
    }

    pub(super) fn observe_state(&self, tool: &ToolInner, state: &State) {
        if self.state.is_done() {
            return;
        }
        tla_msg::sink::silenced(|| {
            tla_eval::coverage::paused(|| {
                for (idx, probe) in self.probes.iter().enumerate() {
                    if self.state.is_witnessed(idx) {
                        continue;
                    }
                    if eval_steps(tool, state, &probe.root_con, &probe.steps, &probe.leaf)
                        .unwrap_or(false)
                    {
                        self.state.mark_witnessed(idx);
                    }
                }
            });
        });
    }
}

fn eval_steps(
    tool: &ToolInner,
    state: &State,
    con: &Context,
    steps: &[EvalStep],
    leaf: &LeafProbe,
) -> VResult<bool> {
    let Some((first, rest)) = steps.split_first() else {
        return match leaf {
            LeafProbe::EvalTrue(node) => Ok(matches!(
                tool.eval(*node, con, state, None, eval_control::CLEAR)?,
                Value::Bool(true)
            )),
            LeafProbe::Enabled { action, subscript } => {
                tool.is_enabled_action(*action, Some(*subscript), con, state)
            }
        };
    };
    match first {
        EvalStep::Subst(node) => {
            let mut con1 = con.clone();
            if let Data::SubstIn(subst) | Data::ApSubstIn(subst) = &tool.sema.node(*node).data {
                for sub in &subst.substs {
                    con1.push(sub.op, tool.get_val(sub.expr, con, false));
                }
            }
            eval_steps(tool, state, &con1, rest, leaf)
        }
        EvalStep::OpCall { def, args } => {
            let con1 = if args.is_empty() {
                con.clone()
            } else {
                tool.get_op_context(*def, args, con, false)
            };
            eval_steps(tool, state, &con1, rest, leaf)
        }
        EvalStep::Quant(node) => {
            let mut iter = tool.contexts(*node, con, state, None, eval_control::CLEAR)?;
            while let Some(con1) = iter.next_context()? {
                if eval_steps(tool, state, &con1, rest, leaf)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        EvalStep::Guard(node) => {
            if !matches!(
                tool.eval(*node, con, state, None, eval_control::CLEAR)?,
                Value::Bool(true)
            ) {
                return Ok(false);
            }
            eval_steps(tool, state, con, rest, leaf)
        }
    }
}
