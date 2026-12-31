use std::collections::HashSet;
use std::sync::Arc;

use tla_eval::context::Context;
use tla_eval::lock::lock;
use tla_eval::obj::Obj;
use tla_eval::opcode::*;
use tla_eval::state::{State, StateMut};
use tla_eval::tool::ToolInner;
use tla_eval::values::LazyValue;
use tla_eval::vars;
use tla_msg::ec;
use tla_sema::graph::{Data, Nid};
use tla_value::error::{fail, fail_params, VResult};

use crate::liveness::te_liveness::{TeLiveKind, TeLiveTable, TeLivenessTables};
use crate::liveness::temporal_exists::{WitnessGraph, WitnessTables};

use super::te_ast::{refs_any_hidden, resolve_op_with_args, subst_context};
use super::te_domain::{eval_bool_preds, DomainAtom, DomainSpec};
use super::te_extract::TeObligation;
use super::te_track::{reverify_mapping_in_eval, state_with_hidden};

pub(super) fn check_view_soundness(tool: &ToolInner, obs: &[TeObligation]) -> VResult<()> {
    let Some(view_nid) = lock(&tool.spec).view else {
        return Ok(());
    };
    let con = Context::empty();
    let view_slots = view_identity_var_slots(tool, view_nid, &con, 0);
    for ob in obs {
        let mut refs = HashSet::new();
        let mut seen = HashSet::new();
        let hidden: HashSet<Nid> = ob.hidden_vars.iter().copied().collect();
        for &(expr, ref pcon) in ob
            .init_preds
            .iter()
            .chain(ob.always_state_preds.iter())
            .chain(ob.always_action_preds.iter())
        {
            collect_var_slots(tool, expr, pcon, &hidden, &mut refs, &mut seen, 0)?;
        }
        for live in &ob.live_obligations {
            collect_var_slots(
                tool,
                live.pred_p.0,
                &live.pred_p.1,
                &hidden,
                &mut refs,
                &mut seen,
                0,
            )?;
            if let Some((q, ref qcon)) = live.pred_q {
                collect_var_slots(tool, q, qcon, &hidden, &mut refs, &mut seen, 0)?;
            }
            if let Some((s, ref scon)) = live.subscript {
                collect_var_slots(tool, s, scon, &hidden, &mut refs, &mut seen, 0)?;
            }
        }
        for dom in &ob.domains {
            match dom {
                DomainSpec::AlwaysSets(sets) => {
                    for &(expr, ref dcon) in sets {
                        collect_var_slots(tool, expr, dcon, &hidden, &mut refs, &mut seen, 0)?;
                    }
                }
                DomainSpec::InitAndNext {
                    init_sets,
                    next_sets,
                } => {
                    for atom in init_sets.iter().chain(next_sets.iter()) {
                        let (expr, dcon, guards) = match atom {
                            DomainAtom::Set { expr, con, guards }
                            | DomainAtom::Singleton { expr, con, guards } => (*expr, con, guards),
                        };
                        collect_var_slots(tool, expr, dcon, &hidden, &mut refs, &mut seen, 0)?;
                        for &(g, ref gcon) in guards {
                            collect_var_slots(tool, g, gcon, &hidden, &mut refs, &mut seen, 0)?;
                        }
                    }
                }
            }
        }
        if !refs.is_subset(&view_slots) {
            return fail_params(
                ec::TLC_LIVE_CANNOT_HANDLE_FORMULA,
                &[format!(
                    "unsound VIEW for \\EE property {}",
                    ob.property_name
                )],
            );
        }
    }
    Ok(())
}

fn view_identity_var_slots(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
    depth: usize,
) -> HashSet<usize> {
    if depth > 64 || node.is_null() {
        return HashSet::new();
    }
    match &tool.sema.node(node).data {
        Data::Label(lb) => view_identity_var_slots(tool, lb.body, con, depth + 1),
        Data::SubstIn(_) | Data::ApSubstIn(_) => {
            let (body, con1) = subst_context(tool, node, con);
            view_identity_var_slots(tool, body, &con1, depth + 1)
        }
        Data::OpAppl(appl) => {
            let (opcode, expanded) = resolve_op_with_args(tool, node, con);
            if opcode == OPCODE_NOP && appl.operands.len() == 1 {
                return view_identity_var_slots(tool, appl.operands[0], con, depth + 1);
            }
            if opcode == OPCODE_TUP {
                let mut slots = HashSet::new();
                for &elem in &appl.operands {
                    let Some(slot) = single_var_slot(tool, elem, con, depth + 1) else {
                        return HashSet::new();
                    };
                    slots.insert(slot);
                }
                return slots;
            }
            if let Some((body, con1)) = expanded {
                if appl.operands.is_empty() {
                    return view_identity_var_slots(tool, body, &con1, depth + 1);
                }
            }
            if let Some(slot) = single_var_slot(tool, node, con, depth + 1) {
                let mut slots = HashSet::new();
                slots.insert(slot);
                return slots;
            }
            HashSet::new()
        }
        _ => HashSet::new(),
    }
}

fn single_var_slot(tool: &ToolInner, node: Nid, con: &Context, depth: usize) -> Option<usize> {
    if depth > 64 || node.is_null() {
        return None;
    }
    match &tool.sema.node(node).data {
        Data::Label(lb) => single_var_slot(tool, lb.body, con, depth + 1),
        Data::OpAppl(appl) => {
            let (opcode, expanded) = resolve_op_with_args(tool, node, con);
            if opcode == OPCODE_NOP && appl.operands.len() == 1 {
                return single_var_slot(tool, appl.operands[0], con, depth + 1);
            }
            if appl.operands.is_empty() && appl.ranges.is_empty() {
                if let Some((body, con1)) = expanded {
                    return single_var_slot(tool, body, &con1, depth + 1);
                }
                return vars::var_loc(tool.name_tok(appl.operator));
            }
            None
        }
        _ => None,
    }
}

fn collect_var_slots(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
    hidden: &HashSet<Nid>,
    out: &mut HashSet<usize>,
    seen: &mut HashSet<Nid>,
    depth: usize,
) -> VResult<()> {
    if depth > 64 {
        return fail_params(ec::TLC_LIVE_CANNOT_HANDLE_FORMULA, &[tool.node_text(node)]);
    }
    if node.is_null() || hidden.contains(&node) || !seen.insert(node) {
        return Ok(());
    }
    match &tool.sema.node(node).data {
        Data::LetIn(li) => {
            for &def in &li.op_defs {
                if let Data::OpDef(od) = &tool.sema.node(def).data {
                    collect_var_slots(tool, od.body, con, hidden, out, seen, depth + 1)?;
                }
            }
            collect_var_slots(tool, li.body, con, hidden, out, seen, depth + 1)?;
        }
        Data::Label(lb) => {
            collect_var_slots(tool, lb.body, con, hidden, out, seen, depth + 1)?;
        }
        Data::SubstIn(subst) | Data::ApSubstIn(subst) => {
            let (body, con1) = subst_context(tool, node, con);
            for s in &subst.substs {
                collect_var_slots(tool, s.expr, con, hidden, out, seen, depth + 1)?;
            }
            collect_var_slots(tool, body, &con1, hidden, out, seen, depth + 1)?;
        }
        Data::OpAppl(appl) => {
            if let Some(slot) = vars::var_loc(tool.name_tok(appl.operator)) {
                out.insert(slot);
            }
            for &arg in appl.ranges.iter().chain(appl.operands.iter()) {
                collect_var_slots(tool, arg, con, hidden, out, seen, depth + 1)?;
            }
            let (_, expanded) = resolve_op_with_args(tool, node, con);
            if let Some((body, con1)) = expanded {
                collect_var_slots(tool, body, &con1, hidden, out, seen, depth + 1)?;
            } else if op_code(&tool.sema.name(appl.operator)) == 0 {
                match tool.lookup(appl.operator, con, false) {
                    Obj::Node(def) if tool.sema.is_op_def(def) => {
                        let od = tool.sema.op_def(def);
                        if od.in_recursive {
                            return fail_params(
                                ec::TLC_LIVE_CANNOT_HANDLE_FORMULA,
                                &[tool.node_text(node)],
                            );
                        }
                        collect_var_slots(tool, od.body, con, hidden, out, seen, depth + 1)?;
                    }
                    Obj::Value(val) => {
                        if let Some(lazy) = LazyValue::of(&val) {
                            collect_var_slots(
                                tool,
                                lazy.expr,
                                &lazy.con,
                                hidden,
                                out,
                                seen,
                                depth + 1,
                            )?;
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    seen.remove(&node);
    Ok(())
}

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
