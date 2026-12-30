use tla_eval::context::Context;
use tla_eval::lock::lock;
use tla_eval::opcode::*;
use tla_eval::state::State;
use tla_eval::tool::ToolInner;
use tla_sema::graph::{Data, Nid};
use tla_value::error::VResult;

use crate::liveness::compact_graph::{CompactBehaviorGraph, CompactStep};
use crate::liveness::while_plus::{
    check_while_plus_graph_with_mc, CompiledSafetyProp, SafetyProp, WhilePlusObligation,
};
use crate::liveness::{Counterexample, LiveExpr, OrderOfSolution};

use super::plan::EvalPlan;
use super::scratch::{EvalScratch, PreparedLiveStep};
use super::te_ast::{resolve_op_with_args, subst_context};

pub(super) const MAX_QUANT_EXPAND: usize = 128;

pub(super) struct WhilePlusTrack {
    graph: CompactBehaviorGraph,
    solution: OrderOfSolution,
    obligations: Vec<WhilePlusObligation>,
    plan: EvalPlan,
    scratch: EvalScratch,
    multiplier: usize,
}

pub(super) struct Extractor<'a> {
    pub(super) tool: &'a ToolInner,
    state_atoms: Vec<LiveExpr>,
    action_atoms: Vec<LiveExpr>,
}

impl<'a> Extractor<'a> {
    fn new(tool: &'a ToolInner) -> Self {
        Self {
            tool,
            state_atoms: Vec::new(),
            action_atoms: Vec::new(),
        }
    }

    pub(super) fn intern_state(&mut self, node: Nid, con: &Context) -> usize {
        let tag = (self.state_atoms.len() + 1) as u32;
        if let Some(pos) = self.state_atoms.iter().position(
            |e| matches!(e, LiveExpr::State(n, c, _, None) if *n == node && c.same_chain(con)),
        ) {
            return pos;
        }
        let idx = self.state_atoms.len();
        self.state_atoms
            .push(LiveExpr::State(node, con.clone(), tag, None));
        idx
    }

    pub(super) fn intern_action(&mut self, node: Nid, con: &Context) -> usize {
        let (target, sub) = match &self.tool.sema.node(node).data {
            Data::OpAppl(appl) if op_code(&self.tool.sema.name(appl.operator)) == OPCODE_AA => {
                (appl.operands[0], Some(appl.operands[1]))
            }
            _ => (node, None),
        };
        let tag = (self.action_atoms.len() + 1) as u32;
        if let Some(pos) = self.action_atoms.iter().position(|e| {
            matches!(e, LiveExpr::Action(n, c, _, s) if *n == target && *s == sub && c.same_chain(con))
        }) {
            return pos;
        }
        let idx = self.action_atoms.len();
        self.action_atoms
            .push(LiveExpr::Action(target, con.clone(), tag, sub));
        idx
    }

    fn contains_arrow(&self, node: Nid, con: &Context, depth: usize) -> bool {
        if depth > 64 {
            return true;
        }
        match &self.tool.sema.node(node).data {
            Data::Label(lb) => self.contains_arrow(lb.body, con, depth + 1),
            Data::LetIn(let_in) => self.contains_arrow(let_in.body, con, depth + 1),
            Data::SubstIn(_) | Data::ApSubstIn(_) => {
                let (body, con1) = subst_context(self.tool, node, con);
                self.contains_arrow(body, &con1, depth + 1)
            }
            Data::OpAppl(appl) => {
                let (opcode, expanded) = resolve_op_with_args(self.tool, node, con);
                if opcode == OPCODE_ARROW {
                    return true;
                }
                if let Some((body, con1)) = expanded {
                    return self.contains_arrow(body, &con1, depth + 1);
                }
                match opcode {
                    OPCODE_CL | OPCODE_LAND | OPCODE_DL | OPCODE_LOR | OPCODE_BOX
                    | OPCODE_DIAMOND | OPCODE_LNOT | OPCODE_IMPLIES | OPCODE_EQUIV | OPCODE_ITE
                    | OPCODE_NOP | OPCODE_BF | OPCODE_BE | OPCODE_LEADTO => appl
                        .operands
                        .iter()
                        .any(|&arg| self.contains_arrow(arg, con, depth + 1)),
                    _ => false,
                }
            }
            _ => false,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn collect_obligations(
        &mut self,
        node: Nid,
        con: &Context,
        init_guards: &[usize],
        suffix_guards: &[usize],
        always_suffix: bool,
        hyps: &[SafetyProp],
        out: &mut Vec<WhilePlusObligation>,
        depth: usize,
    ) -> VResult<()> {
        if depth > 64 {
            return self.reject_formula(node);
        }
        match &self.tool.sema.node(node).data {
            Data::Label(lb) => self.collect_obligations(
                lb.body,
                con,
                init_guards,
                suffix_guards,
                always_suffix,
                hyps,
                out,
                depth + 1,
            ),
            Data::LetIn(let_in) => self.collect_obligations(
                let_in.body,
                con,
                init_guards,
                suffix_guards,
                always_suffix,
                hyps,
                out,
                depth + 1,
            ),
            Data::SubstIn(_) | Data::ApSubstIn(_) => {
                let (body, con1) = subst_context(self.tool, node, con);
                self.collect_obligations(
                    body,
                    &con1,
                    init_guards,
                    suffix_guards,
                    always_suffix,
                    hyps,
                    out,
                    depth + 1,
                )
            }
            Data::OpAppl(appl) => {
                let (opcode, expanded) = resolve_op_with_args(self.tool, node, con);
                if let Some((body, con1)) = expanded {
                    return self.collect_obligations(
                        body,
                        &con1,
                        init_guards,
                        suffix_guards,
                        always_suffix,
                        hyps,
                        out,
                        depth + 1,
                    );
                }
                match opcode {
                    OPCODE_ARROW => {
                        let env =
                            self.extract_closure(appl.operands[0], con, false, false, depth + 1)?;
                        let sys =
                            self.extract_closure(appl.operands[1], con, false, true, depth + 1)?;
                        let prop = SafetyProp::WhilePlus(Box::new(env), Box::new(sys));
                        let Some(compiled) = CompiledSafetyProp::compile(&prop) else {
                            return self.reject_formula(node);
                        };
                        let hypothesis = if hyps.is_empty() {
                            None
                        } else {
                            let Some(h) = super::while_plus_safety::compile_hyps(hyps) else {
                                return self.reject_formula(node);
                            };
                            Some(h)
                        };
                        out.push(WhilePlusObligation {
                            branch: 0,
                            prop: compiled,
                            hypothesis,
                            init_guards: init_guards.to_vec(),
                            suffix_guards: suffix_guards.to_vec(),
                            always_suffix,
                        });
                        Ok(())
                    }
                    OPCODE_CL | OPCODE_LAND | OPCODE_NOP => {
                        let args = appl.operands.clone();
                        for arg in args {
                            self.collect_obligations(
                                arg,
                                con,
                                init_guards,
                                suffix_guards,
                                always_suffix,
                                hyps,
                                out,
                                depth + 1,
                            )?;
                        }
                        Ok(())
                    }
                    OPCODE_DL | OPCODE_LOR => {
                        if !self.contains_arrow(node, con, depth + 1) {
                            return Ok(());
                        }
                        if !self.is_pure_safety(node, con, depth + 1) {
                            return self.reject_formula(node);
                        }
                        let prop = self.extract_closure(node, con, false, true, depth + 1)?;
                        let Some(compiled) = CompiledSafetyProp::compile(&prop) else {
                            return self.reject_formula(node);
                        };
                        let hypothesis = if hyps.is_empty() {
                            None
                        } else {
                            let Some(h) = super::while_plus_safety::compile_hyps(hyps) else {
                                return self.reject_formula(node);
                            };
                            Some(h)
                        };
                        out.push(WhilePlusObligation {
                            branch: 0,
                            prop: compiled,
                            hypothesis,
                            init_guards: init_guards.to_vec(),
                            suffix_guards: suffix_guards.to_vec(),
                            always_suffix,
                        });
                        Ok(())
                    }
                    OPCODE_BOX => {
                        let inner = appl.operands[0];
                        if !self.contains_arrow(inner, con, depth + 1) {
                            return Ok(());
                        }
                        if always_suffix && !suffix_guards.is_empty() {
                            return self.reject_formula(node);
                        }
                        self.collect_obligations(
                            inner,
                            con,
                            init_guards,
                            suffix_guards,
                            true,
                            hyps,
                            out,
                            depth + 1,
                        )
                    }
                    OPCODE_IMPLIES => {
                        let lhs = appl.operands[0];
                        let rhs = appl.operands[1];
                        let lhs_arrow = self.contains_arrow(lhs, con, depth + 1);
                        let rhs_arrow = self.contains_arrow(rhs, con, depth + 1);
                        if !lhs_arrow && !rhs_arrow {
                            return Ok(());
                        }
                        if !lhs_arrow && self.tool.get_level_bound(lhs, con) <= 1 {
                            let guard = self.intern_state(lhs, con);
                            return if always_suffix {
                                let mut next_suffix = suffix_guards.to_vec();
                                next_suffix.push(guard);
                                self.collect_obligations(
                                    rhs,
                                    con,
                                    init_guards,
                                    &next_suffix,
                                    true,
                                    hyps,
                                    out,
                                    depth + 1,
                                )
                            } else {
                                let mut next_init = init_guards.to_vec();
                                next_init.push(guard);
                                self.collect_obligations(
                                    rhs,
                                    con,
                                    &next_init,
                                    suffix_guards,
                                    false,
                                    hyps,
                                    out,
                                    depth + 1,
                                )
                            };
                        }
                        if !self.is_pure_safety(lhs, con, depth + 1) {
                            return self.reject_formula(node);
                        }
                        let lhs_prop = self.extract_closure(lhs, con, false, true, depth + 1)?;
                        let mut next_hyps = hyps.to_vec();
                        next_hyps.push(lhs_prop);
                        if rhs_arrow {
                            return self.collect_obligations(
                                rhs,
                                con,
                                init_guards,
                                suffix_guards,
                                always_suffix,
                                &next_hyps,
                                out,
                                depth + 1,
                            );
                        }
                        if !self.is_pure_safety(rhs, con, depth + 1) {
                            return self.reject_formula(node);
                        }
                        let rhs_prop = self.extract_closure(rhs, con, false, true, depth + 1)?;
                        let Some(compiled) = CompiledSafetyProp::compile(&rhs_prop) else {
                            return self.reject_formula(node);
                        };
                        let Some(hypothesis) = super::while_plus_safety::compile_hyps(&next_hyps)
                        else {
                            return self.reject_formula(node);
                        };
                        out.push(WhilePlusObligation {
                            branch: 0,
                            prop: compiled,
                            hypothesis: Some(hypothesis),
                            init_guards: init_guards.to_vec(),
                            suffix_guards: suffix_guards.to_vec(),
                            always_suffix,
                        });
                        Ok(())
                    }
                    OPCODE_BF => {
                        let body = appl.operands[0];
                        if !self.contains_arrow(body, con, depth + 1) {
                            return Ok(());
                        }
                        let empty = self.tool.empty_state();
                        let Ok(mut contexts) = self.tool.contexts(
                            node,
                            con,
                            &empty,
                            Some(&empty),
                            eval_control::CLEAR,
                        ) else {
                            return self.reject_formula(node);
                        };
                        let mut count = 0usize;
                        while let Some(con1) = contexts.next_context()? {
                            if count >= MAX_QUANT_EXPAND {
                                return self.reject_formula(node);
                            }
                            count += 1;
                            self.collect_obligations(
                                body,
                                &con1,
                                init_guards,
                                suffix_guards,
                                always_suffix,
                                hyps,
                                out,
                                depth + 1,
                            )?;
                        }
                        Ok(())
                    }
                    _ => {
                        if self.contains_arrow(node, con, depth + 1) {
                            self.reject_formula(node)
                        } else {
                            Ok(())
                        }
                    }
                }
            }
            _ => Ok(()),
        }
    }
}

impl WhilePlusTrack {
    pub(super) fn new(tool: &ToolInner, has_dup_fps: bool) -> VResult<Option<Self>> {
        if !tool.ext_mode() {
            return Ok(None);
        }
        let checks = lock(&tool.spec).implied_temporals.clone();
        if checks.is_empty() {
            return Ok(None);
        }
        let mut extractor = Extractor::new(tool);
        let mut has_any = false;
        for (action, _) in &checks {
            let con = tool.action_context(action, false);
            if extractor.contains_arrow(action.pred, &con, 0) {
                has_any = true;
                break;
            }
        }
        if !has_any {
            return Ok(None);
        }
        let mut obligations = Vec::new();
        for (action, _) in &checks {
            let con = tool.action_context(action, false);
            extractor.collect_obligations(
                action.pred,
                &con,
                &[],
                &[],
                false,
                &[],
                &mut obligations,
                0,
            )?;
        }
        if obligations.is_empty() {
            return Ok(None);
        }
        let solution = OrderOfSolution::from_bins(extractor.state_atoms, extractor.action_atoms);
        let graph =
            CompactBehaviorGraph::from_solutions(std::slice::from_ref(&solution), has_dup_fps);
        let plan = EvalPlan::new(std::slice::from_ref(&solution));
        Ok(Some(Self {
            graph,
            solution,
            obligations,
            plan,
            scratch: EvalScratch::default(),
            multiplier: 1,
        }))
    }

    pub(super) fn solution(&self) -> &OrderOfSolution {
        &self.solution
    }

    pub(super) fn plan(&self) -> &EvalPlan {
        &self.plan
    }

    pub(super) fn obligations(&self) -> &[WhilePlusObligation] {
        &self.obligations
    }

    pub(super) fn plan_unshared_copy(&self) -> EvalPlan {
        self.plan.unshared_copy()
    }

    pub(super) fn add_init_state(
        &mut self,
        tool: &ToolInner,
        state: &State,
        fingerprint: u64,
    ) -> VResult<()> {
        let bits = self.plan.eval_init_bits(tool, state)?;
        self.graph.add_init(fingerprint, &bits);
        Ok(())
    }

    pub(super) fn record_prepared_step(&mut self, step: PreparedLiveStep) {
        self.graph.record_step(CompactStep {
            current_fp: step.current_fp,
            state_bits: &step.state_bits,
            target_fps: &step.target_fps,
            per_solution_actions: &step.per_solution_actions,
            per_solution_consistent: &step.per_solution_consistent,
            generation: &step.generation,
            has_dup_fp: step.has_dup_fp,
        });
    }

    pub(super) fn reset_scratch(&mut self) {
        self.graph.clear();
        self.scratch = EvalScratch::default();
        self.multiplier = 1;
    }

    pub(super) fn check(
        &self,
        fair_fps: Option<&std::collections::HashSet<u64>>,
        mc_ctx: Option<(&[OrderOfSolution], &CompactBehaviorGraph)>,
    ) -> Option<Counterexample> {
        let fair_mask = fair_fps.map(|fps| {
            (0..self.graph.node_count())
                .map(|idx| fps.contains(&self.graph.node_fp(idx)))
                .collect::<Vec<bool>>()
        });
        check_while_plus_graph_with_mc(&self.obligations, &self.graph, fair_mask.as_deref(), mc_ctx)
    }
}
