use std::collections::HashSet;
use std::sync::Arc;

use tla_eval::context::Context;
use tla_eval::lock::lock;
use tla_eval::opcode::*;
use tla_eval::state::{State, StateMut};
use tla_eval::tool::ToolInner;
use tla_sema::graph::{Data, Nid};
use tla_value::error::{fail, VResult};

use crate::liveness::te_liveness::{TeLiveKind, TeLiveTable, TeLivenessTables};
use crate::liveness::temporal_exists::{WitnessGraph, WitnessTables};

use super::te_ast::{refs_any_hidden, resolve_op_with_args, subst_context};
use super::te_domain::eval_bool_preds;
use super::te_extract::TeObligation;
use super::te_track::{reverify_mapping_in_eval, state_with_hidden};

pub(super) fn build_live_tables(
    tool: &ToolInner,
    ob: &TeObligation,
    graph: &WitnessGraph,
    concrete: &[Arc<StateMut>],
    tuples: &[Vec<tla_value::Value>],
    tables: &WitnessTables,
    reach: &[bool],
) -> VResult<TeLivenessTables> {
    let n = graph.node_fps.len();
    let d = tables.domain_len;
    let hidden: HashSet<Nid> = ob.hidden_vars.iter().copied().collect();
    let mut obligations = Vec::with_capacity(ob.live_obligations.len());
    for expr in &ob.live_obligations {
        let mut state_p = Vec::new();
        let mut state_q = Vec::new();
        let mut edge_p = Vec::new();
        let need_edge =
            expr.is_action || matches!(expr.kind, TeLiveKind::WeakFair | TeLiveKind::StrongFair);
        if need_edge {
            edge_p = Vec::with_capacity(n);
            for (u, out_edges) in graph.edges.iter().enumerate() {
                let mut per_edge = Vec::with_capacity(out_edges.len());
                for &w in out_edges {
                    let mut matrix = vec![false; d * d];
                    if reach[u] {
                        for (d1, t1) in tuples.iter().enumerate() {
                            if !tables.state_ok[u][d1] {
                                continue;
                            }
                            let s0 = state_with_hidden(&concrete[u], &ob.hidden_vars, t1);
                            for (d2, t2) in tuples.iter().enumerate() {
                                if !tables.state_ok[w][d2] {
                                    continue;
                                }
                                let s1 = state_with_hidden(&concrete[w], &ob.hidden_vars, t2);
                                let act_ok = eval_bool_preds(
                                    tool,
                                    std::slice::from_ref(&expr.pred_p),
                                    &s0,
                                    Some(&s1),
                                )?;
                                if !act_ok {
                                    continue;
                                }
                                if let Some((sub, ref scon)) = expr.subscript {
                                    let v0 =
                                        tool.eval(sub, scon, &s0, None, eval_control::CLEAR)?;
                                    let v1 =
                                        tool.eval(sub, scon, &s1, None, eval_control::CLEAR)?;
                                    matrix[d1 * d + d2] = !v0.equals(&v1)?;
                                } else {
                                    matrix[d1 * d + d2] = true;
                                }
                            }
                        }
                    }
                    per_edge.push(matrix);
                }
                edge_p.push(per_edge);
            }
        }
        if matches!(expr.kind, TeLiveKind::WeakFair | TeLiveKind::StrongFair) {
            let (sub, ref scon) = expr
                .subscript
                .as_ref()
                .expect("fairness obligation requires subscript");
            let mut seen_h = HashSet::new();
            let uses_hidden =
                refs_any_hidden(tool, expr.pred_p.0, &expr.pred_p.1, &hidden, &mut seen_h, 0)
                    || refs_any_hidden(tool, *sub, scon, &hidden, &mut seen_h, 0);
            state_p = vec![vec![false; d]; n];
            for (u, state) in concrete.iter().enumerate() {
                if !reach[u] {
                    continue;
                }
                for d1 in 0..d {
                    if !tables.state_ok[u][d1] {
                        continue;
                    }
                    if !uses_hidden {
                        let s0 = State::Mut(Arc::clone(state));
                        state_p[u][d1] =
                            tool.is_enabled_action(expr.pred_p.0, Some(*sub), &expr.pred_p.1, &s0)?;
                    } else {
                        let mut en = false;
                        for (ei, &w) in graph.edges[u].iter().enumerate() {
                            for d2 in 0..d {
                                if tables.state_ok[w][d2]
                                    && tables.edge_ok[u][ei][d1 * d + d2]
                                    && edge_p[u][ei][d1 * d + d2]
                                {
                                    en = true;
                                    break;
                                }
                            }
                            if en {
                                break;
                            }
                        }
                        state_p[u][d1] = en;
                    }
                }
            }
        } else if !expr.is_action {
            state_p = vec![vec![false; d]; n];
            for (u, state) in concrete.iter().enumerate() {
                if !reach[u] {
                    continue;
                }
                for (d1, t1) in tuples.iter().enumerate() {
                    if !tables.state_ok[u][d1] {
                        continue;
                    }
                    let s0 = state_with_hidden(state, &ob.hidden_vars, t1);
                    state_p[u][d1] =
                        eval_bool_preds(tool, std::slice::from_ref(&expr.pred_p), &s0, None)?;
                }
            }
        }
        if let Some(ref pred_q) = expr.pred_q {
            state_q = vec![vec![false; d]; n];
            for (u, state) in concrete.iter().enumerate() {
                if !reach[u] {
                    continue;
                }
                for (d1, t1) in tuples.iter().enumerate() {
                    if !tables.state_ok[u][d1] {
                        continue;
                    }
                    let s0 = state_with_hidden(state, &ob.hidden_vars, t1);
                    state_q[u][d1] =
                        eval_bool_preds(tool, std::slice::from_ref(pred_q), &s0, None)?;
                }
            }
        }
        obligations.push(TeLiveTable {
            kind: expr.kind,
            is_action: expr.is_action,
            state_p,
            state_q,
            edge_p,
        });
    }
    Ok(TeLivenessTables { obligations })
}

pub(super) fn extract_spec_fair_tables(
    tool: &ToolInner,
    graph: &WitnessGraph,
    concrete: &[Arc<StateMut>],
    d: usize,
    reach: &[bool],
) -> VResult<Vec<TeLiveTable>> {
    let temps = lock(&tool.spec).temporals.clone();
    let mut exprs: Vec<(TeLiveKind, Nid, Nid, Context)> = Vec::new();
    for (action, _) in &temps {
        let con = tool.action_context(action, false);
        collect_fair_conjuncts(tool, action.pred, &con, &mut exprs, 0);
    }
    let n = graph.node_fps.len();
    let mut out = Vec::with_capacity(exprs.len());
    for (kind, sub, act, con) in exprs {
        let mut state_p = vec![vec![false; d]; n];
        let mut edge_p = Vec::with_capacity(n);
        for (u, state) in concrete.iter().enumerate() {
            if !reach[u] {
                continue;
            }
            let s0 = State::Mut(Arc::clone(state));
            let en = tool.is_enabled_action(act, Some(sub), &con, &s0)?;
            state_p[u].fill(en);
        }
        for (u, out_edges) in graph.edges.iter().enumerate() {
            let mut per_edge = Vec::with_capacity(out_edges.len());
            for &w in out_edges {
                let taken = if reach[u] {
                    let s0 = State::Mut(Arc::clone(&concrete[u]));
                    let s1 = State::Mut(Arc::clone(&concrete[w]));
                    let act_ok = eval_bool_preds(
                        tool,
                        std::slice::from_ref(&(act, con.clone())),
                        &s0,
                        Some(&s1),
                    )?;
                    if act_ok {
                        let v0 = tool.eval(sub, &con, &s0, None, eval_control::CLEAR)?;
                        let v1 = tool.eval(sub, &con, &s1, None, eval_control::CLEAR)?;
                        !v0.equals(&v1)?
                    } else {
                        false
                    }
                } else {
                    false
                };
                per_edge.push(vec![taken; d * d]);
            }
            edge_p.push(per_edge);
        }
        out.push(TeLiveTable {
            kind,
            is_action: true,
            state_p,
            state_q: Vec::new(),
            edge_p,
        });
    }
    Ok(out)
}

fn collect_fair_conjuncts(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
    out: &mut Vec<(TeLiveKind, Nid, Nid, Context)>,
    depth: usize,
) {
    if depth > 64 || node.is_null() {
        return;
    }
    match &tool.sema.node(node).data {
        Data::Label(lb) => collect_fair_conjuncts(tool, lb.body, con, out, depth + 1),
        Data::SubstIn(_) | Data::ApSubstIn(_) => {
            let (body, con1) = subst_context(tool, node, con);
            collect_fair_conjuncts(tool, body, &con1, out, depth + 1);
        }
        Data::OpAppl(appl) => {
            let (opcode, expanded) = resolve_op_with_args(tool, node, con);
            if let Some((body, con1)) = expanded {
                collect_fair_conjuncts(tool, body, &con1, out, depth + 1);
                return;
            }
            match opcode {
                OPCODE_CL | OPCODE_LAND | OPCODE_NOP | OPCODE_BOX => {
                    for &arg in &appl.operands {
                        collect_fair_conjuncts(tool, arg, con, out, depth + 1);
                    }
                }
                OPCODE_WF if appl.operands.len() == 2 => {
                    out.push((
                        TeLiveKind::WeakFair,
                        appl.operands[0],
                        appl.operands[1],
                        con.clone(),
                    ));
                }
                OPCODE_SF if appl.operands.len() == 2 => {
                    out.push((
                        TeLiveKind::StrongFair,
                        appl.operands[0],
                        appl.operands[1],
                        con.clone(),
                    ));
                }
                _ => {}
            }
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn reverify_liveness_mapping(
    tool: &ToolInner,
    ob: &TeObligation,
    graph: &WitnessGraph,
    concrete: &[Arc<StateMut>],
    tuples: &[Vec<tla_value::Value>],
    tables: &WitnessTables,
    live: &TeLivenessTables,
    spec_fair: &[TeLiveTable],
    mapping: &[usize],
    reach: &[bool],
) -> VResult<()> {
    reverify_mapping_in_eval(tool, ob, graph, concrete, tuples, mapping, reach)?;
    if crate::liveness::te_liveness::check_mapping_liveness_with_fair(
        graph, tables, live, spec_fair, mapping,
    )
    .is_some()
    {
        return fail("Temporal liveness witness failed independent re-verification.");
    }
    Ok(())
}
