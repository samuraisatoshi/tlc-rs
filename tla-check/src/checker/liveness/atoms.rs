use tla_eval::action::Action;
use tla_eval::context::Context;
use tla_sema::graph::Nid;

use crate::liveness::LiveExpr;

pub(super) enum StateAtomKind {
    EnabledSub {
        nid: Nid,
        sub: Nid,
        branched_con: Context,
    },
    Pred {
        action: Action,
    },
}

pub(super) struct StateAtom {
    pub(super) expr: LiveExpr,
    pub(super) con: Context,
    pub(super) subscript: Option<Nid>,
    pub(super) kind: StateAtomKind,
}

pub(super) struct SubscriptAtom {
    pub(super) sub: Nid,
    pub(super) con: Context,
}

pub(super) enum ActionAtomKind {
    Subscripted { sub_id: usize, action: Action },
    Direct { action: Action },
}

pub(super) struct ActionAtom {
    pub(super) expr: LiveExpr,
    pub(super) con: Context,
    pub(super) subscript: Option<Nid>,
    pub(super) kind: ActionAtomKind,
}

pub(super) enum CompiledState {
    Bool(bool),
    Atom(usize),
    Neg(Box<CompiledState>),
    Conj(Vec<CompiledState>),
    Disj(Vec<CompiledState>),
    Invalid,
}

pub(super) enum CompiledAction {
    Bool(bool),
    OriginState(usize),
    EdgeAtom(usize),
    Neg(Box<CompiledAction>),
    Conj(Vec<CompiledAction>),
    Disj(Vec<CompiledAction>),
    Invalid,
}

pub(super) struct TableauPlan {
    pub(super) leaf_ids: Vec<usize>,
    pub(super) nodes: Vec<Vec<(usize, bool)>>,
}

pub(super) struct SolutionPlan {
    pub(super) state_bin: Vec<CompiledState>,
    pub(super) actions: Vec<CompiledAction>,
    pub(super) tableau: Option<TableauPlan>,
}
