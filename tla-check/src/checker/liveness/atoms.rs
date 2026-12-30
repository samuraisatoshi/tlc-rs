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

impl StateAtomKind {
    pub(super) fn unshared_copy(&self) -> StateAtomKind {
        match self {
            StateAtomKind::EnabledSub {
                nid,
                sub,
                branched_con,
            } => StateAtomKind::EnabledSub {
                nid: *nid,
                sub: *sub,
                branched_con: branched_con.unshared_copy(),
            },
            StateAtomKind::Pred { action } => StateAtomKind::Pred {
                action: action.unshared_copy(),
            },
        }
    }
}

pub(super) struct StateAtom {
    pub(super) expr: LiveExpr,
    pub(super) con: Context,
    pub(super) subscript: Option<Nid>,
    pub(super) kind: StateAtomKind,
}

impl StateAtom {
    pub(super) fn unshared_copy(&self) -> StateAtom {
        StateAtom {
            expr: self.expr.clone(),
            con: self.con.unshared_copy(),
            subscript: self.subscript,
            kind: self.kind.unshared_copy(),
        }
    }
}

pub(super) struct SubscriptAtom {
    pub(super) sub: Nid,
    pub(super) con: Context,
}

impl SubscriptAtom {
    pub(super) fn unshared_copy(&self) -> SubscriptAtom {
        SubscriptAtom {
            sub: self.sub,
            con: self.con.unshared_copy(),
        }
    }
}

pub(super) enum ActionAtomKind {
    Subscripted { sub_id: usize, action: Action },
    Direct { action: Action },
}

impl ActionAtomKind {
    pub(super) fn unshared_copy(&self) -> ActionAtomKind {
        match self {
            ActionAtomKind::Subscripted { sub_id, action } => ActionAtomKind::Subscripted {
                sub_id: *sub_id,
                action: action.unshared_copy(),
            },
            ActionAtomKind::Direct { action } => ActionAtomKind::Direct {
                action: action.unshared_copy(),
            },
        }
    }
}

pub(super) struct ActionAtom {
    pub(super) expr: LiveExpr,
    pub(super) con: Context,
    pub(super) subscript: Option<Nid>,
    pub(super) kind: ActionAtomKind,
}

impl ActionAtom {
    pub(super) fn unshared_copy(&self) -> ActionAtom {
        ActionAtom {
            expr: self.expr.clone(),
            con: self.con.unshared_copy(),
            subscript: self.subscript,
            kind: self.kind.unshared_copy(),
        }
    }
}

#[derive(Clone)]
pub(super) enum CompiledState {
    Bool(bool),
    Atom(usize),
    Neg(Box<CompiledState>),
    Conj(Vec<CompiledState>),
    Disj(Vec<CompiledState>),
    Invalid,
}

#[derive(Clone)]
pub(super) enum CompiledAction {
    Bool(bool),
    OriginState(usize),
    EdgeAtom(usize),
    Neg(Box<CompiledAction>),
    Conj(Vec<CompiledAction>),
    Disj(Vec<CompiledAction>),
    Invalid,
}

#[derive(Clone)]
pub(super) struct TableauPlan {
    pub(super) leaf_ids: Vec<usize>,
    pub(super) init_cnt: usize,
    pub(super) nodes: Vec<Vec<(usize, bool, usize)>>,
}

#[derive(Clone)]
pub(super) struct SolutionPlan {
    pub(super) state_bin: Vec<CompiledState>,
    pub(super) check_state_len: usize,
    pub(super) actions: Vec<CompiledAction>,
    pub(super) tableau: Option<TableauPlan>,
    pub(super) active: bool,
    pub(super) init_matched: bool,
}
