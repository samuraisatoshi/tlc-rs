use std::sync::Arc;

use tla_eval::action::Action;
use tla_eval::context::Context;
use tla_eval::modules::{clear_impure, take_impure};
use tla_eval::opcode::eval_control;
use tla_eval::state::{State, StateMut};
use tla_eval::tool::ToolInner;
use tla_msg::ec;
use tla_sema::graph::Nid;
use tla_value::error::{VResult, ValueError};
use tla_value::Value;

use crate::liveness::tb_graph::TBGraph;
use crate::liveness::{LiveExpr, OrderOfSolution};

use super::atoms::{
    ActionAtom, ActionAtomKind, CompiledAction, CompiledState, SolutionPlan, StateAtom,
    StateAtomKind, SubscriptAtom, TableauPlan,
};

pub(super) type SolutionLinks = Vec<(u64, Vec<bool>, Vec<bool>)>;

pub(super) struct EvalPlan {
    state_atoms: Vec<StateAtom>,
    subscripts: Vec<SubscriptAtom>,
    action_atoms: Vec<ActionAtom>,
    solutions: Vec<SolutionPlan>,
}

impl EvalPlan {
    pub(super) fn new(solutions: &[OrderOfSolution]) -> EvalPlan {
        let mut plan = EvalPlan {
            state_atoms: Vec::new(),
            subscripts: Vec::new(),
            action_atoms: Vec::new(),
            solutions: Vec::with_capacity(solutions.len()),
        };
        for solution in solutions {
            let state_bin = solution
                .state_bin()
                .iter()
                .map(|expr| plan.compile_state(expr))
                .collect();
            let actions = solution
                .check_action()
                .iter()
                .map(|expr| plan.compile_action(expr))
                .collect();
            let tableau = solution.tableau().map(|tb| plan.compile_tableau(tb));
            plan.solutions.push(SolutionPlan {
                state_bin,
                actions,
                tableau,
            });
        }
        plan
    }

    fn intern_state_atom(
        &mut self,
        expr: &LiveExpr,
        nid: Nid,
        con: &Context,
        subscript: Option<Nid>,
    ) -> usize {
        if let Some(index) = self.state_atoms.iter().position(|atom| {
            atom.expr == *expr && atom.subscript == subscript && atom.con.same_chain(con)
        }) {
            return index;
        }
        let kind = match subscript {
            Some(sub) => StateAtomKind::EnabledSub {
                nid,
                sub,
                branched_con: Context::branch(con),
            },
            None => StateAtomKind::Pred {
                action: Action::unnamed(nid, con.clone()),
            },
        };
        let index = self.state_atoms.len();
        self.state_atoms.push(StateAtom {
            expr: expr.clone(),
            con: con.clone(),
            subscript,
            kind,
        });
        index
    }

    fn intern_subscript(&mut self, sub: Nid, con: &Context) -> usize {
        if let Some(index) = self
            .subscripts
            .iter()
            .position(|atom| atom.sub == sub && atom.con.same_chain(con))
        {
            return index;
        }
        let index = self.subscripts.len();
        self.subscripts.push(SubscriptAtom {
            sub,
            con: con.clone(),
        });
        index
    }

    fn intern_action_atom(
        &mut self,
        expr: &LiveExpr,
        nid: Nid,
        con: &Context,
        subscript: Option<Nid>,
    ) -> usize {
        if let Some(index) = self.action_atoms.iter().position(|atom| {
            atom.expr == *expr && atom.subscript == subscript && atom.con.same_chain(con)
        }) {
            return index;
        }
        let action = Action::unnamed(nid, con.clone());
        let kind = match subscript {
            Some(sub) => ActionAtomKind::Subscripted {
                sub_id: self.intern_subscript(sub, con),
                action,
            },
            None => ActionAtomKind::Direct { action },
        };
        let index = self.action_atoms.len();
        self.action_atoms.push(ActionAtom {
            expr: expr.clone(),
            con: con.clone(),
            subscript,
            kind,
        });
        index
    }

    fn compile_state(&mut self, expr: &LiveExpr) -> CompiledState {
        match expr {
            LiveExpr::State(nid, con, _, sub) | LiveExpr::StateEnabled(nid, con, _, sub) => {
                CompiledState::Atom(self.intern_state_atom(expr, *nid, con, *sub))
            }
            LiveExpr::Bool(value) => CompiledState::Bool(*value),
            LiveExpr::Conj(items) => {
                CompiledState::Conj(items.iter().map(|item| self.compile_state(item)).collect())
            }
            LiveExpr::Disj(items) => {
                CompiledState::Disj(items.iter().map(|item| self.compile_state(item)).collect())
            }
            LiveExpr::Neg(body) => CompiledState::Neg(Box::new(self.compile_state(body))),
            _ => CompiledState::Invalid,
        }
    }

    fn compile_action(&mut self, expr: &LiveExpr) -> CompiledAction {
        match expr {
            LiveExpr::Action(nid, con, _, sub) => {
                CompiledAction::EdgeAtom(self.intern_action_atom(expr, *nid, con, *sub))
            }
            LiveExpr::StateEnabled(nid, con, _, Some(sub)) => {
                CompiledAction::OriginState(self.intern_state_atom(expr, *nid, con, Some(*sub)))
            }
            LiveExpr::State(nid, con, _, _) | LiveExpr::StateEnabled(nid, con, _, _) => {
                CompiledAction::EdgeAtom(self.intern_action_atom(expr, *nid, con, None))
            }
            LiveExpr::Bool(value) => CompiledAction::Bool(*value),
            LiveExpr::Conj(items) => {
                CompiledAction::Conj(items.iter().map(|item| self.compile_action(item)).collect())
            }
            LiveExpr::Disj(items) => {
                CompiledAction::Disj(items.iter().map(|item| self.compile_action(item)).collect())
            }
            LiveExpr::Neg(body) => CompiledAction::Neg(Box::new(self.compile_action(body))),
            _ => CompiledAction::Invalid,
        }
    }

    fn compile_tableau(&mut self, tableau: &TBGraph) -> TableauPlan {
        let mut leaf_ids = Vec::with_capacity(tableau.state_leaves().len());
        for leaf in tableau.state_leaves() {
            if let LiveExpr::State(nid, con, _, sub) | LiveExpr::StateEnabled(nid, con, _, sub) =
                leaf
            {
                leaf_ids.push(self.intern_state_atom(leaf, *nid, con, *sub));
            }
        }
        let mut nodes = Vec::with_capacity(tableau.len());
        for index in 0..tableau.len() {
            let mut preds = Vec::new();
            for predicate in tableau.get_node(index).state_preds() {
                match predicate {
                    LiveExpr::State(nid, con, _, sub)
                    | LiveExpr::StateEnabled(nid, con, _, sub) => {
                        let id = self.intern_state_atom(predicate, *nid, con, *sub);
                        let local = leaf_ids.iter().position(|&cand| cand == id).unwrap();
                        preds.push((local, true));
                    }
                    LiveExpr::Neg(body) => match body.as_ref() {
                        LiveExpr::State(nid, con, _, sub)
                        | LiveExpr::StateEnabled(nid, con, _, sub) => {
                            let id = self.intern_state_atom(body, *nid, con, *sub);
                            let local = leaf_ids.iter().position(|&cand| cand == id).unwrap();
                            preds.push((local, false));
                        }
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }
            }
            nodes.push(preds);
        }
        TableauPlan { leaf_ids, nodes }
    }

    pub(super) fn eval_init_bits(
        &self,
        tool: &ToolInner,
        state: &State,
    ) -> VResult<Vec<Vec<bool>>> {
        let memoize = !tla_eval::coverage::enabled();
        let mut s0_memo = vec![None; self.state_atoms.len()];
        self.eval_state_bins(tool, state, &mut s0_memo, memoize)
    }

    pub(super) fn eval_transition_step(
        &self,
        tool: &ToolInner,
        current: &State,
        ordered: &[usize],
        successors: &[(Arc<StateMut>, u64)],
    ) -> VResult<(Vec<Vec<bool>>, Vec<SolutionLinks>)> {
        let memoize = !tla_eval::coverage::enabled();
        let mut s0_memo = vec![None; self.state_atoms.len()];
        let state_bits = self.eval_state_bins(tool, current, &mut s0_memo, memoize)?;
        let slots_len = ordered.len();
        let mut s0_subs: Vec<Option<Value>> = vec![None; self.subscripts.len()];
        let mut slot_edge_memo = vec![vec![None; self.action_atoms.len()]; slots_len];
        let mut slot_sub_changed = vec![vec![None; self.subscripts.len()]; slots_len];
        let mut slot_next_state = vec![vec![None; self.state_atoms.len()]; slots_len];
        let next_states: Vec<(State, u64)> = ordered
            .iter()
            .map(|&slot| {
                let (succ, fp) = &successors[slot];
                (State::Mut(Arc::clone(succ)), *fp)
            })
            .collect();

        let mut per_solution = Vec::with_capacity(self.solutions.len());
        for solution in &self.solutions {
            let mut links = Vec::with_capacity(slots_len);
            for (pos, (next, fingerprint)) in next_states.iter().enumerate() {
                let mut ctx = EdgeEvalCtx {
                    s0_memo: &mut s0_memo,
                    s0_subs: &mut s0_subs,
                    edge_memo: &mut slot_edge_memo[pos],
                    edge_sub_changed: &mut slot_sub_changed[pos],
                    memoize,
                };
                let mut checks = Vec::with_capacity(solution.actions.len());
                for action_expr in &solution.actions {
                    checks.push(self.eval_compiled_action(
                        tool,
                        action_expr,
                        current,
                        next,
                        &mut ctx,
                    )?);
                }
                let consistent = match &solution.tableau {
                    Some(tab) => self.eval_tableau_nodes(
                        tool,
                        tab,
                        next,
                        &mut slot_next_state[pos],
                        memoize,
                    )?,
                    None => Vec::new(),
                };
                links.push((*fingerprint, checks, consistent));
            }
            per_solution.push(links);
        }
        Ok((state_bits, per_solution))
    }

    fn eval_state_bins(
        &self,
        tool: &ToolInner,
        state: &State,
        memo: &mut [Option<bool>],
        memoize: bool,
    ) -> VResult<Vec<Vec<bool>>> {
        let mut out = Vec::with_capacity(self.solutions.len());
        for solution in &self.solutions {
            let mut bits = Vec::with_capacity(solution.state_bin.len());
            for item in &solution.state_bin {
                bits.push(self.eval_compiled_state(tool, item, state, memo, memoize)?);
            }
            out.push(bits);
        }
        Ok(out)
    }

    fn eval_tableau_nodes(
        &self,
        tool: &ToolInner,
        tableau: &TableauPlan,
        next: &State,
        memo: &mut [Option<bool>],
        memoize: bool,
    ) -> VResult<Vec<bool>> {
        let mut leaf_vals = Vec::with_capacity(tableau.leaf_ids.len());
        for &atom_id in &tableau.leaf_ids {
            leaf_vals.push(self.eval_state_atom(tool, atom_id, next, memo, memoize)?);
        }
        let mut consistent = Vec::with_capacity(tableau.nodes.len());
        for preds in &tableau.nodes {
            let holds = preds
                .iter()
                .all(|&(local_idx, expected)| leaf_vals[local_idx] == expected);
            consistent.push(holds);
        }
        Ok(consistent)
    }

    fn eval_compiled_state(
        &self,
        tool: &ToolInner,
        expr: &CompiledState,
        state: &State,
        memo: &mut [Option<bool>],
        memoize: bool,
    ) -> VResult<bool> {
        match expr {
            CompiledState::Bool(value) => Ok(*value),
            CompiledState::Atom(id) => self.eval_state_atom(tool, *id, state, memo, memoize),
            CompiledState::Neg(body) => {
                Ok(!self.eval_compiled_state(tool, body, state, memo, memoize)?)
            }
            CompiledState::Conj(items) => {
                for item in items {
                    if !self.eval_compiled_state(tool, item, state, memo, memoize)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            CompiledState::Disj(items) => {
                for item in items {
                    if self.eval_compiled_state(tool, item, state, memo, memoize)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            CompiledState::Invalid => Err(ValueError::fail_params(
                ec::TLC_LIVE_CANNOT_EVAL_FORMULA,
                &[],
            )),
        }
    }

    fn eval_state_atom(
        &self,
        tool: &ToolInner,
        id: usize,
        state: &State,
        memo: &mut [Option<bool>],
        memoize: bool,
    ) -> VResult<bool> {
        if memoize {
            if let Some(cached) = memo[id] {
                return Ok(cached);
            }
        }
        clear_impure();
        let value = match &self.state_atoms[id].kind {
            StateAtomKind::EnabledSub {
                nid,
                sub,
                branched_con,
            } => tool.is_enabled_action(*nid, Some(*sub), branched_con, state)?,
            StateAtomKind::Pred { action } => tool.is_valid_in(action, state)?,
        };
        if memoize && !take_impure() {
            memo[id] = Some(value);
        }
        Ok(value)
    }

    fn eval_compiled_action(
        &self,
        tool: &ToolInner,
        expr: &CompiledAction,
        s0: &State,
        s1: &State,
        ctx: &mut EdgeEvalCtx<'_>,
    ) -> VResult<bool> {
        match expr {
            CompiledAction::Bool(value) => Ok(*value),
            CompiledAction::OriginState(id) => {
                self.eval_state_atom(tool, *id, s0, ctx.s0_memo, ctx.memoize)
            }
            CompiledAction::EdgeAtom(id) => self.eval_action_atom(tool, *id, s0, s1, ctx),
            CompiledAction::Neg(body) => Ok(!self.eval_compiled_action(tool, body, s0, s1, ctx)?),
            CompiledAction::Conj(items) => {
                for item in items {
                    if !self.eval_compiled_action(tool, item, s0, s1, ctx)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            CompiledAction::Disj(items) => {
                for item in items {
                    if self.eval_compiled_action(tool, item, s0, s1, ctx)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            CompiledAction::Invalid => Err(ValueError::fail_params(
                ec::TLC_LIVE_CANNOT_EVAL_FORMULA,
                &[],
            )),
        }
    }

    fn eval_action_atom(
        &self,
        tool: &ToolInner,
        id: usize,
        s0: &State,
        s1: &State,
        ctx: &mut EdgeEvalCtx<'_>,
    ) -> VResult<bool> {
        if ctx.memoize {
            if let Some(cached) = ctx.edge_memo[id] {
                return Ok(cached);
            }
        }
        let (value, impure) = match &self.action_atoms[id].kind {
            ActionAtomKind::Subscripted { sub_id, action } => {
                let (changed, sub_impure) = self.eval_sub_changed(tool, *sub_id, s0, s1, ctx)?;
                if !changed {
                    (false, sub_impure)
                } else {
                    clear_impure();
                    let valid = tool.is_valid(action, s0, s1)?;
                    (valid, sub_impure || take_impure())
                }
            }
            ActionAtomKind::Direct { action } => {
                clear_impure();
                let valid = tool.is_valid(action, s0, s1)?;
                (valid, take_impure())
            }
        };
        if ctx.memoize && !impure {
            ctx.edge_memo[id] = Some(value);
        }
        Ok(value)
    }

    fn eval_sub_changed(
        &self,
        tool: &ToolInner,
        sub_id: usize,
        s0: &State,
        s1: &State,
        ctx: &mut EdgeEvalCtx<'_>,
    ) -> VResult<(bool, bool)> {
        if ctx.memoize {
            if let Some(cached) = ctx.edge_sub_changed[sub_id] {
                return Ok((cached, false));
            }
        }
        let atom = &self.subscripts[sub_id];
        if ctx.memoize {
            let mut s0_impure = false;
            let first = match &ctx.s0_subs[sub_id] {
                Some(cached) => cached.clone(),
                None => {
                    clear_impure();
                    let val = tool.eval(atom.sub, &atom.con, s0, None, eval_control::CLEAR)?;
                    if take_impure() {
                        s0_impure = true;
                    } else {
                        ctx.s0_subs[sub_id] = Some(val.clone());
                    }
                    val
                }
            };
            clear_impure();
            let second = tool.eval(atom.sub, &atom.con, s1, None, eval_control::CLEAR)?;
            let s1_impure = take_impure();
            let changed = !first.equals(&second)?;
            let impure = s0_impure || s1_impure;
            if !impure {
                ctx.edge_sub_changed[sub_id] = Some(changed);
            }
            Ok((changed, impure))
        } else {
            let first = tool.eval(atom.sub, &atom.con, s0, None, eval_control::CLEAR)?;
            let second = tool.eval(atom.sub, &atom.con, s1, None, eval_control::CLEAR)?;
            Ok((!first.equals(&second)?, true))
        }
    }
}

struct EdgeEvalCtx<'a> {
    s0_memo: &'a mut [Option<bool>],
    s0_subs: &'a mut [Option<Value>],
    edge_memo: &'a mut [Option<bool>],
    edge_sub_changed: &'a mut [Option<bool>],
    memoize: bool,
}
