use std::collections::HashSet;

use tla_eval::context::Context;
use tla_eval::obj::Obj;
use tla_eval::opcode::*;
use tla_eval::tool::ToolInner;
use tla_eval::values::LazyValue;
use tla_sema::graph::{Data, Nid};

pub(super) fn resolve_op_with_args(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
) -> (i32, Option<(Nid, Context)>) {
    let Data::OpAppl(appl) = &tool.sema.node(node).data else {
        return (0, None);
    };
    let code = op_code(&tool.sema.name(appl.operator));
    if code != 0 {
        return (code, None);
    }
    match tool.lookup(appl.operator, con, false) {
        Obj::Node(def) if tool.sema.is_op_def(def) => {
            let def_code = op_code(&tool.sema.name(def));
            if def_code != 0 {
                return (def_code, None);
            }
            let op_def = tool.sema.op_def(def);
            if op_def.in_recursive {
                return (0, None);
            }
            let formals = op_def.params.as_deref().unwrap_or(&[]);
            if formals.len() == appl.operands.len() {
                let con1 = if formals.is_empty() {
                    con.clone()
                } else {
                    tool.get_op_context(def, &appl.operands, con, false)
                };
                return (0, Some((op_def.body, con1)));
            }
        }
        Obj::Value(val) if appl.operands.is_empty() => {
            if let Some(lazy) = LazyValue::of(&val) {
                return (0, Some((lazy.expr, lazy.con.clone())));
            }
        }
        _ => {}
    }
    (0, None)
}

pub(super) fn subst_context(tool: &ToolInner, node: Nid, con: &Context) -> (Nid, Context) {
    match &tool.sema.node(node).data {
        Data::SubstIn(subst) | Data::ApSubstIn(subst) => {
            let mut con1 = con.clone();
            for sub in &subst.substs {
                con1.push(sub.op, tool.get_val(sub.expr, con, false));
            }
            (subst.body, con1)
        }
        _ => (node, con.clone()),
    }
}

pub(super) fn refs_any_hidden(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
    hidden: &HashSet<Nid>,
    seen: &mut HashSet<Nid>,
    depth: usize,
) -> bool {
    if depth > 64 {
        return true;
    }
    if node.is_null() {
        return false;
    }
    if hidden.contains(&node) {
        return true;
    }
    if !seen.insert(node) {
        return false;
    }
    let res = match &tool.sema.node(node).data {
        Data::LetIn(let_in) => {
            let_in.op_defs.iter().any(|&d| {
                let Data::OpDef(od) = &tool.sema.node(d).data else {
                    return false;
                };
                refs_any_hidden(tool, od.body, con, hidden, seen, depth + 1)
            }) || refs_any_hidden(tool, let_in.body, con, hidden, seen, depth + 1)
        }
        Data::Label(lb) => refs_any_hidden(tool, lb.body, con, hidden, seen, depth + 1),
        Data::SubstIn(subst) | Data::ApSubstIn(subst) => {
            let (body, con1) = subst_context(tool, node, con);
            subst
                .substs
                .iter()
                .any(|s| refs_any_hidden(tool, s.expr, con, hidden, seen, depth + 1))
                || refs_any_hidden(tool, body, &con1, hidden, seen, depth + 1)
        }
        Data::OpAppl(appl) => {
            if hidden.contains(&appl.operator) {
                true
            } else {
                let arg_hit = appl
                    .ranges
                    .iter()
                    .any(|&r| refs_any_hidden(tool, r, con, hidden, seen, depth + 1))
                    || appl
                        .operands
                        .iter()
                        .any(|&o| refs_any_hidden(tool, o, con, hidden, seen, depth + 1));
                if arg_hit {
                    true
                } else if let (_, Some((body, con1))) = resolve_op_with_args(tool, node, con) {
                    refs_any_hidden(tool, body, &con1, hidden, seen, depth + 1)
                } else if op_code(&tool.sema.name(appl.operator)) == 0 {
                    match tool.lookup(appl.operator, con, false) {
                        Obj::Node(def) if tool.sema.is_op_def(def) => {
                            let od = tool.sema.op_def(def);
                            od.in_recursive
                                || refs_any_hidden(tool, od.body, con, hidden, seen, depth + 1)
                        }
                        Obj::Value(val) => match LazyValue::of(&val) {
                            Some(lazy) => {
                                refs_any_hidden(tool, lazy.expr, &lazy.con, hidden, seen, depth + 1)
                            }
                            None => false,
                        },
                        _ => false,
                    }
                } else {
                    false
                }
            }
        }
        _ => false,
    };
    seen.remove(&node);
    res
}

pub(super) fn is_hidden_ref(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
    h: Nid,
    depth: usize,
) -> bool {
    if depth > 64 || node.is_null() {
        return false;
    }
    if node == h {
        return true;
    }
    match &tool.sema.node(node).data {
        Data::Label(lb) => is_hidden_ref(tool, lb.body, con, h, depth + 1),
        Data::OpAppl(appl) => {
            let (opcode, expanded) = resolve_op_with_args(tool, node, con);
            if opcode == OPCODE_NOP && appl.operands.len() == 1 {
                return is_hidden_ref(tool, appl.operands[0], con, h, depth + 1);
            }
            if appl.operands.is_empty() && appl.ranges.is_empty() && appl.operator == h {
                return true;
            }
            if let Some((body, con1)) = expanded {
                return is_hidden_ref(tool, body, &con1, h, depth + 1);
            }
            false
        }
        _ => false,
    }
}

pub(super) fn is_primed_hidden(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
    h: Nid,
    depth: usize,
) -> bool {
    if depth > 64 || node.is_null() {
        return false;
    }
    match &tool.sema.node(node).data {
        Data::Label(lb) => is_primed_hidden(tool, lb.body, con, h, depth + 1),
        Data::OpAppl(appl) => {
            let (opcode, expanded) = resolve_op_with_args(tool, node, con);
            if opcode == OPCODE_NOP && appl.operands.len() == 1 {
                return is_primed_hidden(tool, appl.operands[0], con, h, depth + 1);
            }
            if opcode == OPCODE_PRIME && appl.operands.len() == 1 {
                return is_hidden_ref(tool, appl.operands[0], con, h, depth + 1);
            }
            if let Some((body, con1)) = expanded {
                return is_primed_hidden(tool, body, &con1, h, depth + 1);
            }
            false
        }
        _ => false,
    }
}

pub(super) fn subscript_preserves_hidden(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
    h: Nid,
    depth: usize,
) -> bool {
    if depth > 64 || node.is_null() {
        return false;
    }
    if is_hidden_ref(tool, node, con, h, depth + 1) {
        return true;
    }
    match &tool.sema.node(node).data {
        Data::Label(lb) => subscript_preserves_hidden(tool, lb.body, con, h, depth + 1),
        Data::SubstIn(_) | Data::ApSubstIn(_) => {
            let (body, con1) = subst_context(tool, node, con);
            subscript_preserves_hidden(tool, body, &con1, h, depth + 1)
        }
        Data::OpAppl(appl) => {
            let (opcode, expanded) = resolve_op_with_args(tool, node, con);
            if opcode == OPCODE_NOP && appl.operands.len() == 1 {
                return subscript_preserves_hidden(tool, appl.operands[0], con, h, depth + 1);
            }
            if opcode == OPCODE_TUP {
                return appl
                    .operands
                    .iter()
                    .any(|&elem| subscript_preserves_hidden(tool, elem, con, h, depth + 1));
            }
            if let Some((body, con1)) = expanded {
                return subscript_preserves_hidden(tool, body, &con1, h, depth + 1);
            }
            false
        }
        _ => false,
    }
}

pub(super) fn temporal_has_safety_assumption(
    tool: &ToolInner,
    node: Nid,
    con: &Context,
    depth: usize,
) -> bool {
    if depth > 64 {
        return true;
    }
    match &tool.sema.node(node).data {
        Data::Label(lb) => temporal_has_safety_assumption(tool, lb.body, con, depth + 1),
        Data::LetIn(li) => temporal_has_safety_assumption(tool, li.body, con, depth + 1),
        Data::SubstIn(_) | Data::ApSubstIn(_) => {
            let (body, con1) = subst_context(tool, node, con);
            temporal_has_safety_assumption(tool, body, &con1, depth + 1)
        }
        Data::OpAppl(appl) => {
            let (mut code, expanded) = resolve_op_with_args(tool, node, con);
            if code == 0 {
                code = op_code(&tool.sema.name(appl.operator));
            }
            if let Some((body, con1)) = expanded {
                return temporal_has_safety_assumption(tool, body, &con1, depth + 1);
            }
            match code {
                OPCODE_WF | OPCODE_SF | OPCODE_DIAMOND | OPCODE_LEADTO => false,
                OPCODE_CL | OPCODE_LAND | OPCODE_NOP => appl
                    .operands
                    .iter()
                    .any(|&arg| temporal_has_safety_assumption(tool, arg, con, depth + 1)),
                OPCODE_BOX => match appl.operands.first() {
                    Some(&inner) => temporal_box_is_safety(tool, inner, con, depth + 1),
                    None => true,
                },
                _ => true,
            }
        }
        _ => true,
    }
}

fn temporal_box_is_safety(tool: &ToolInner, node: Nid, con: &Context, depth: usize) -> bool {
    if depth > 64 {
        return true;
    }
    let (code, expanded) = resolve_op_with_args(tool, node, con);
    if let Some((body, con1)) = expanded {
        return temporal_box_is_safety(tool, body, &con1, depth + 1);
    }
    code != OPCODE_DIAMOND
}
