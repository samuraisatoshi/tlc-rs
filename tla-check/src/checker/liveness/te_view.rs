use std::collections::HashSet;

use tla_eval::context::Context;
use tla_eval::lock::lock;
use tla_eval::obj::Obj;
use tla_eval::opcode::*;
use tla_eval::tool::ToolInner;
use tla_eval::values::LazyValue;
use tla_eval::vars;
use tla_msg::ec;
use tla_sema::graph::{Data, Nid};
use tla_value::error::{fail_params, VResult};

use super::te_ast::{resolve_op_with_args, subst_context};
use super::te_domain::{DomainAtom, DomainSpec};
use super::te_extract::TeObligation;

pub(crate) fn is_view_lossless(tool: &ToolInner) -> bool {
    let (view_opt, var_count) = {
        let spec = lock(&tool.spec);
        (spec.view, spec.variables.len())
    };
    let Some(view_nid) = view_opt else {
        return true;
    };
    let con = Context::empty();
    let view_slots = view_identity_var_slots(tool, view_nid, &con, 0);
    (0..var_count).all(|slot| view_slots.contains(&slot))
}

pub(super) fn check_view_soundness(tool: &ToolInner, obs: &[TeObligation]) -> VResult<()> {
    let Some(view_nid) = lock(&tool.spec).view else {
        return Ok(());
    };
    let con = Context::empty();
    let view_slots = view_identity_var_slots(tool, view_nid, &con, 0);
    if view_slots.is_empty() {
        if let Some(ob) = obs.first() {
            return fail_params(
                ec::TLC_LIVE_CANNOT_HANDLE_FORMULA,
                &[format!(
                    "unsound VIEW for \\EE property {}",
                    ob.property_name
                )],
            );
        }
        return Ok(());
    }
    let spec_slots = collect_spec_var_slots(tool)?;
    for ob in obs {
        let mut refs = spec_slots.clone();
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

fn collect_spec_var_slots(tool: &ToolInner) -> VResult<HashSet<usize>> {
    let (
        init_preds,
        next_pred,
        actions,
        model_constraints,
        action_constraints,
        temporals,
        next_subscript,
    ) = {
        let spec = lock(&tool.spec);
        (
            spec.init_preds.clone(),
            spec.next_pred.clone(),
            spec.actions.clone(),
            spec.model_constraints.clone(),
            spec.action_constraints.clone(),
            spec.temporals.clone(),
            spec.next_subscript,
        )
    };
    let hidden = HashSet::new();
    let empty = Context::empty();
    let mut refs = HashSet::new();
    let mut seen = HashSet::new();
    for act in init_preds.iter().chain(actions.iter()) {
        let con = tool.action_context(act, false);
        collect_var_slots(tool, act.pred, &con, &hidden, &mut refs, &mut seen, 0)?;
    }
    if let Some(act) = next_pred.as_ref() {
        let con = tool.action_context(act, false);
        collect_var_slots(tool, act.pred, &con, &hidden, &mut refs, &mut seen, 0)?;
    }
    for &nid in model_constraints.iter().chain(action_constraints.iter()) {
        collect_var_slots(tool, nid, &empty, &hidden, &mut refs, &mut seen, 0)?;
    }
    if let Some(sub) = next_subscript {
        collect_var_slots(tool, sub, &empty, &hidden, &mut refs, &mut seen, 0)?;
    }
    for (act, _) in temporals.iter() {
        let con = tool.action_context(act, false);
        collect_var_slots(tool, act.pred, &con, &hidden, &mut refs, &mut seen, 0)?;
    }
    Ok(refs)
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
