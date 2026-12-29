use std::collections::HashSet;

use tla_eval::context::Context;
use tla_eval::lock::lock;
use tla_eval::opcode::*;
use tla_eval::tool::ToolInner;
use tla_msg::ec;
use tla_sema::graph::{Data, Nid};
use tla_value::error::{fail_params, VResult};

use super::te_ast::{resolve_op_with_args, subst_context};
use super::te_domain::{certify_domains, DomainSpec};

#[derive(Clone)]
pub(super) struct TeObligation {
    pub(super) property_name: String,
    pub(super) hidden_vars: Vec<Nid>,
    pub(super) domains: Vec<DomainSpec>,
    pub(super) init_preds: Vec<(Nid, Context)>,
    pub(super) always_state_preds: Vec<(Nid, Context)>,
    pub(super) always_action_preds: Vec<(Nid, Context)>,
}

pub(super) fn extract_te_obligations(tool: &ToolInner) -> VResult<Vec<TeObligation>> {
    let checks = lock(&tool.spec).implied_temporals.clone();
    if checks.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for (action, name) in &checks {
        let con = tool.action_context(action, false);
        scan_top_level(tool, action.pred, &con, name, true, &mut out, 0)?;
    }
    Ok(out)
}

fn reject_formula(tool: &ToolInner, node: Nid) -> VResult<()> {
    fail_params(ec::TLC_LIVE_CANNOT_HANDLE_FORMULA, &[tool.node_text(node)])
}

fn scan_top_level(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
    prop_name: &str,
    positive: bool,
    out: &mut Vec<TeObligation>,
    depth: usize,
) -> VResult<()> {
    if depth > 64 {
        return reject_formula(tool, node);
    }
    match &tool.sema.node(node).data {
        Data::LetIn(let_in) => {
            scan_top_level(tool, let_in.body, con, prop_name, positive, out, depth + 1)
        }
        Data::Label(lb) => scan_top_level(tool, lb.body, con, prop_name, positive, out, depth + 1),
        Data::SubstIn(_) | Data::ApSubstIn(_) => {
            let (body, con1) = subst_context(tool, node, con);
            scan_top_level(tool, body, &con1, prop_name, positive, out, depth + 1)
        }
        Data::OpAppl(appl) => {
            let (opcode, expanded) = resolve_op_with_args(tool, node, con);
            if let Some((body, con1)) = expanded {
                let next_pos = positive && appl.operands.is_empty();
                return scan_top_level(tool, body, &con1, prop_name, next_pos, out, depth + 1);
            }
            match opcode {
                OPCODE_TE => {
                    if !tool.ext_mode() || !positive {
                        return reject_formula(tool, node);
                    }
                    let mut ob = parse_te_node(tool, node, con, prop_name)?;
                    ob.domains = certify_domains(tool, &ob)?;
                    out.push(ob);
                    Ok(())
                }
                OPCODE_CL | OPCODE_LAND | OPCODE_NOP => {
                    for &arg in &appl.operands {
                        scan_top_level(tool, arg, con, prop_name, positive, out, depth + 1)?;
                    }
                    Ok(())
                }
                OPCODE_IMPLIES if appl.operands.len() == 2 => {
                    if positive
                        && tool.ext_mode()
                        && crate::liveness::ast_to_live::is_spec_root_ref(
                            tool,
                            appl.operands[0],
                            con,
                        )
                    {
                        return scan_top_level(
                            tool,
                            appl.operands[1],
                            con,
                            prop_name,
                            true,
                            out,
                            depth + 1,
                        );
                    }
                    for &arg in &appl.operands {
                        scan_top_level(tool, arg, con, prop_name, false, out, depth + 1)?;
                    }
                    Ok(())
                }
                OPCODE_BOX | OPCODE_EQUIV | OPCODE_CASE | OPCODE_DL | OPCODE_LOR | OPCODE_LNOT
                | OPCODE_DIAMOND | OPCODE_LEADTO | OPCODE_WF | OPCODE_SF | OPCODE_TF
                | OPCODE_ARROW | OPCODE_ITE | OPCODE_BE | OPCODE_BF => {
                    for &arg in &appl.operands {
                        scan_top_level(tool, arg, con, prop_name, false, out, depth + 1)?;
                    }
                    Ok(())
                }
                _ => Ok(()),
            }
        }
        _ => Ok(()),
    }
}

struct BodyAcc {
    hidden_vars: Vec<Nid>,
    init_preds: Vec<(Nid, Context)>,
    always_state_preds: Vec<(Nid, Context)>,
    always_action_preds: Vec<(Nid, Context)>,
}

fn parse_te_node(
    tool: &ToolInner,
    root: Nid,
    con: &Context,
    prop_name: &str,
) -> VResult<TeObligation> {
    let mut acc = BodyAcc {
        hidden_vars: Vec::new(),
        init_preds: Vec::new(),
        always_state_preds: Vec::new(),
        always_action_preds: Vec::new(),
    };
    collect_te_body(tool, root, con, false, &mut acc, 0)?;
    if acc.hidden_vars.is_empty() {
        return fail_params(ec::TLC_LIVE_CANNOT_HANDLE_FORMULA, &[tool.node_text(root)]);
    }
    for &(pred, ref pcon) in &acc.init_preds {
        if contains_temporal_or_enabled(tool, pred, pcon, 0) || is_action_expr(tool, pred, pcon) {
            return fail_params(ec::TLC_LIVE_CANNOT_HANDLE_FORMULA, &[tool.node_text(pred)]);
        }
    }
    for &(pred, ref pcon) in acc
        .always_state_preds
        .iter()
        .chain(acc.always_action_preds.iter())
    {
        if contains_temporal_or_enabled(tool, pred, pcon, 0) {
            return fail_params(ec::TLC_LIVE_CANNOT_HANDLE_FORMULA, &[tool.node_text(pred)]);
        }
    }
    Ok(TeObligation {
        property_name: prop_name.to_string(),
        hidden_vars: acc.hidden_vars,
        domains: Vec::new(),
        init_preds: acc.init_preds,
        always_state_preds: acc.always_state_preds,
        always_action_preds: acc.always_action_preds,
    })
}

fn collect_te_body(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
    in_box: bool,
    acc: &mut BodyAcc,
    depth: usize,
) -> VResult<()> {
    if depth > 64 {
        return reject_formula(tool, node);
    }
    match &tool.sema.node(node).data {
        Data::LetIn(li) => collect_te_body(tool, li.body, con, in_box, acc, depth + 1),
        Data::Label(lb) => collect_te_body(tool, lb.body, con, in_box, acc, depth + 1),
        Data::SubstIn(_) | Data::ApSubstIn(_) => {
            let (body, con1) = subst_context(tool, node, con);
            collect_te_body(tool, body, &con1, in_box, acc, depth + 1)
        }
        Data::OpAppl(appl) => {
            let (opcode, expanded) = resolve_op_with_args(tool, node, con);
            if let Some((body, con1)) = expanded {
                return collect_te_body(tool, body, &con1, in_box, acc, depth + 1);
            }
            match opcode {
                OPCODE_TE if !in_box => {
                    if let Some(syms) = &appl.unbounded_bound_symbols {
                        for &sym in syms {
                            if acc.hidden_vars.contains(&sym) {
                                return reject_formula(tool, node);
                            }
                            acc.hidden_vars.push(sym);
                        }
                    }
                    collect_te_body(tool, appl.operands[0], con, false, acc, depth + 1)
                }
                OPCODE_CL | OPCODE_LAND | OPCODE_NOP => {
                    for &arg in &appl.operands {
                        collect_te_body(tool, arg, con, in_box, acc, depth + 1)?;
                    }
                    Ok(())
                }
                OPCODE_BOX => collect_te_body(tool, appl.operands[0], con, true, acc, depth + 1),
                OPCODE_DIAMOND | OPCODE_WF | OPCODE_SF | OPCODE_LEADTO | OPCODE_ARROW
                | OPCODE_TF | OPCODE_TE | OPCODE_ENABLED => reject_formula(tool, node),
                _ => {
                    if in_box {
                        if is_action_expr(tool, node, con) {
                            acc.always_action_preds.push((node, con.clone()));
                        } else {
                            acc.always_state_preds.push((node, con.clone()));
                        }
                    } else {
                        acc.init_preds.push((node, con.clone()));
                    }
                    Ok(())
                }
            }
        }
        _ => {
            if in_box {
                acc.always_state_preds.push((node, con.clone()));
            } else {
                acc.init_preds.push((node, con.clone()));
            }
            Ok(())
        }
    }
}

fn contains_temporal_or_enabled(tool: &ToolInner, node: Nid, con: &Context, depth: usize) -> bool {
    if depth > 64 {
        return true;
    }
    if node.is_null() {
        return false;
    }
    match &tool.sema.node(node).data {
        Data::LetIn(li) => {
            li.op_defs.iter().any(|&d| {
                let Data::OpDef(od) = &tool.sema.node(d).data else {
                    return false;
                };
                contains_temporal_or_enabled(tool, od.body, con, depth + 1)
            }) || contains_temporal_or_enabled(tool, li.body, con, depth + 1)
        }
        Data::Label(lb) => contains_temporal_or_enabled(tool, lb.body, con, depth + 1),
        Data::SubstIn(subst) | Data::ApSubstIn(subst) => {
            let (body, con1) = subst_context(tool, node, con);
            subst
                .substs
                .iter()
                .any(|s| contains_temporal_or_enabled(tool, s.expr, con, depth + 1))
                || contains_temporal_or_enabled(tool, body, &con1, depth + 1)
        }
        Data::OpAppl(appl) => {
            let (opcode, expanded) = resolve_op_with_args(tool, node, con);
            if is_temporal(opcode) || opcode == OPCODE_ENABLED {
                return true;
            }
            if appl
                .ranges
                .iter()
                .chain(appl.operands.iter())
                .any(|&arg| contains_temporal_or_enabled(tool, arg, con, depth + 1))
            {
                return true;
            }
            if let Some((body, con1)) = expanded {
                contains_temporal_or_enabled(tool, body, &con1, depth + 1)
            } else if op_code(&tool.sema.name(appl.operator)) == 0 {
                match tool.lookup(appl.operator, con, false) {
                    tla_eval::obj::Obj::Node(def) if tool.sema.is_op_def(def) => {
                        let od = tool.sema.op_def(def);
                        od.in_recursive
                            || contains_temporal_or_enabled(tool, od.body, con, depth + 1)
                    }
                    tla_eval::obj::Obj::Value(val) => tla_eval::values::LazyValue::of(&val)
                        .is_some_and(|lazy| {
                            contains_temporal_or_enabled(tool, lazy.expr, &lazy.con, depth + 1)
                        }),
                    _ => false,
                }
            } else {
                false
            }
        }
        _ => false,
    }
}

fn is_action_expr(tool: &ToolInner, node: Nid, con: &Context) -> bool {
    if tool.get_level_bound(node, con) >= 2 {
        return true;
    }
    let mut seen = HashSet::new();
    contains_action_op(tool, node, con, &mut seen, 0)
}

fn contains_action_op(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
    seen: &mut HashSet<Nid>,
    depth: usize,
) -> bool {
    if depth > 64 {
        return true;
    }
    if node.is_null() || !seen.insert(node) {
        return false;
    }
    let res = match &tool.sema.node(node).data {
        Data::LetIn(li) => {
            li.op_defs.iter().any(|&d| {
                let Data::OpDef(od) = &tool.sema.node(d).data else {
                    return false;
                };
                contains_action_op(tool, od.body, con, seen, depth + 1)
            }) || contains_action_op(tool, li.body, con, seen, depth + 1)
        }
        Data::Label(lb) => contains_action_op(tool, lb.body, con, seen, depth + 1),
        Data::SubstIn(subst) | Data::ApSubstIn(subst) => {
            let (body, con1) = subst_context(tool, node, con);
            subst
                .substs
                .iter()
                .any(|s| contains_action_op(tool, s.expr, con, seen, depth + 1))
                || contains_action_op(tool, body, &con1, seen, depth + 1)
        }
        Data::OpAppl(appl) => {
            let (opcode, expanded) = resolve_op_with_args(tool, node, con);
            if is_action(opcode)
                || appl
                    .ranges
                    .iter()
                    .chain(appl.operands.iter())
                    .any(|&arg| contains_action_op(tool, arg, con, seen, depth + 1))
            {
                true
            } else if let Some((body, con1)) = expanded {
                contains_action_op(tool, body, &con1, seen, depth + 1)
            } else if op_code(&tool.sema.name(appl.operator)) == 0 {
                match tool.lookup(appl.operator, con, false) {
                    tla_eval::obj::Obj::Node(def) if tool.sema.is_op_def(def) => {
                        let od = tool.sema.op_def(def);
                        od.in_recursive || contains_action_op(tool, od.body, con, seen, depth + 1)
                    }
                    tla_eval::obj::Obj::Value(val) => tla_eval::values::LazyValue::of(&val)
                        .is_some_and(|lazy| {
                            contains_action_op(tool, lazy.expr, &lazy.con, seen, depth + 1)
                        }),
                    _ => false,
                }
            } else {
                false
            }
        }
        _ => false,
    };
    seen.remove(&node);
    res
}
