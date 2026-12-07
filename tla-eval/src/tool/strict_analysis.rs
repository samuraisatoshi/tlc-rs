use tla_sema::ast::*;
use tla_sema::graph::{Data, Nid};

use super::ToolInner;

pub(super) fn detect_strict_params(tool: &ToolInner, op_def: Nid) -> Option<(u8, [Nid; 4], u8)> {
    let def = tool.sema.op_def(op_def);
    let params = def.params.as_deref()?;
    if params.is_empty() || params.len() > 4 {
        return None;
    }
    if params.iter().any(|&p| tool.sema.arity(p) != 0) {
        return None;
    }
    if !is_pure_state_subtree(tool, def.body, 0) {
        return None;
    }
    let mut arr = [Nid::NULL; 4];
    for (i, &p) in params.iter().enumerate() {
        arr[i] = p;
    }
    let mut mask = 0u8;
    let _ = scan_infallible_prefix(tool, def.body, params, &mut mask);
    Some((params.len() as u8, arr, mask))
}

pub(super) fn detect_let_strict_mask(tool: &ToolInner, let_node: Nid) -> u8 {
    let Data::LetIn(let_in) = &tool.sema.node(let_node).data else {
        return 0;
    };
    if let_in.op_defs.is_empty() || let_in.op_defs.len() > 8 {
        return 0;
    }
    if !is_pure_state_subtree(tool, let_in.body, 0) {
        return 0;
    }
    let mut eligible = Vec::with_capacity(let_in.op_defs.len());
    let mut orig_idx = Vec::with_capacity(let_in.op_defs.len());
    for (idx, &op_def) in let_in.op_defs.iter().enumerate() {
        if tool.sema.arity(op_def) == 0
            && is_pure_state_subtree(tool, tool.sema.op_def(op_def).body, 0)
        {
            eligible.push(op_def);
            orig_idx.push(idx);
        }
    }
    if eligible.is_empty() {
        return 0;
    }
    let mut sub_mask = 0u8;
    let _ = scan_infallible_prefix(tool, let_in.body, &eligible, &mut sub_mask);
    let mut out_mask = 0u8;
    for (sub_i, &real_i) in orig_idx.iter().enumerate() {
        if (sub_mask & (1u8 << sub_i)) != 0 {
            out_mask |= 1u8 << real_i;
        }
    }
    out_mask
}

fn is_pure_state_subtree(tool: &ToolInner, node: Nid, depth: usize) -> bool {
    if node.is_null() || depth > 24 {
        return false;
    }
    match tool.sema.kind(node) {
        NUMERAL_KIND | DECIMAL_KIND | STRING_KIND => true,
        LABEL_KIND => is_pure_state_subtree(tool, tool.sema.label_body(node), depth + 1),
        LET_IN_KIND => match &tool.sema.node(node).data {
            Data::LetIn(let_in) => {
                is_pure_state_subtree(tool, let_in.body, depth + 1)
                    && let_in
                        .op_defs
                        .iter()
                        .all(|&d| is_pure_state_subtree(tool, tool.sema.op_def(d).body, depth + 1))
            }
            _ => false,
        },
        OP_APPL_KIND => {
            let appl = tool.sema.op_appl(node);
            let opcode = tool.op_code_of(appl.operator);
            match opcode {
                crate::opcode::OPCODE_PRIME
                | crate::opcode::OPCODE_UNCHANGED
                | crate::opcode::OPCODE_ENABLED
                | crate::opcode::OPCODE_AA
                | crate::opcode::OPCODE_SA
                | crate::opcode::OPCODE_SF
                | crate::opcode::OPCODE_WF
                | crate::opcode::OPCODE_TE
                | crate::opcode::OPCODE_TF
                | crate::opcode::OPCODE_LEADTO
                | crate::opcode::OPCODE_ARROW
                | crate::opcode::OPCODE_BOX
                | crate::opcode::OPCODE_DIAMOND => return false,
                0 => {
                    let op_kind = tool.sema.kind(appl.operator);
                    if op_kind == USER_DEFINED_OP_KIND {
                        let body = tool.sema.op_def(appl.operator).body;
                        if !is_pure_state_subtree(tool, body, depth + 1) {
                            return false;
                        }
                    } else if op_kind != FORMAL_PARAM_KIND
                        && op_kind != VARIABLE_DECL_KIND
                        && op_kind != CONSTANT_DECL_KIND
                    {
                        return false;
                    }
                }
                _ => {}
            }
            appl.ranges
                .iter()
                .all(|&r| is_pure_state_subtree(tool, r, depth + 1))
                && appl
                    .operands
                    .iter()
                    .all(|&o| is_pure_state_subtree(tool, o, depth + 1))
        }
        _ => false,
    }
}

fn scan_infallible_prefix(tool: &ToolInner, expr: Nid, targets: &[Nid], mask: &mut u8) -> bool {
    if expr.is_null() {
        return false;
    }
    match tool.sema.kind(expr) {
        NUMERAL_KIND | DECIMAL_KIND | STRING_KIND => true,
        LABEL_KIND => scan_infallible_prefix(tool, tool.sema.label_body(expr), targets, mask),
        OP_APPL_KIND => {
            let appl = tool.sema.op_appl(expr);
            let opcode = tool.op_code_of(appl.operator);
            if opcode == 0 && appl.operands.is_empty() {
                if let Some(pos) = targets.iter().position(|&t| t == appl.operator) {
                    *mask |= 1u8 << pos;
                    return true;
                }
                let okind = tool.sema.kind(appl.operator);
                return okind == VARIABLE_DECL_KIND
                    || okind == CONSTANT_DECL_KIND
                    || okind == FORMAL_PARAM_KIND;
            }
            match opcode {
                crate::opcode::OPCODE_CL
                | crate::opcode::OPCODE_DL
                | crate::opcode::OPCODE_LAND
                | crate::opcode::OPCODE_LOR
                | crate::opcode::OPCODE_IMPLIES
                | crate::opcode::OPCODE_ITE
                | crate::opcode::OPCODE_LNOT
                | crate::opcode::OPCODE_DOMAIN
                | crate::opcode::OPCODE_SUBSET
                | crate::opcode::OPCODE_RS => {
                    if let Some(&first) = appl.operands.first() {
                        let _ = scan_infallible_prefix(tool, first, targets, mask);
                    }
                    false
                }
                crate::opcode::OPCODE_EQ
                | crate::opcode::OPCODE_NOTEQ
                | crate::opcode::OPCODE_IN
                | crate::opcode::OPCODE_NOTIN
                | crate::opcode::OPCODE_EQUIV
                | crate::opcode::OPCODE_FA => {
                    if let Some(&first) = appl.operands.first() {
                        if scan_infallible_prefix(tool, first, targets, mask) {
                            if let Some(&second) = appl.operands.get(1) {
                                let _ = scan_infallible_prefix(tool, second, targets, mask);
                            }
                        }
                    }
                    false
                }
                crate::opcode::OPCODE_TUP | crate::opcode::OPCODE_SE => {
                    for &elem in &appl.operands {
                        if !scan_infallible_prefix(tool, elem, targets, mask) {
                            return false;
                        }
                    }
                    true
                }
                crate::opcode::OPCODE_RC => {
                    for &pair_node in &appl.operands {
                        if tool.sema.kind(pair_node) != OP_APPL_KIND {
                            return false;
                        }
                        let pair = &tool.sema.op_appl(pair_node).operands;
                        if pair.len() != 2 || !scan_infallible_prefix(tool, pair[1], targets, mask)
                        {
                            return false;
                        }
                    }
                    true
                }
                _ => {
                    if opcode == 0 && appl.operands.len() <= 2 {
                        if let Some(&first) = appl.operands.first() {
                            if scan_infallible_prefix(tool, first, targets, mask)
                                && appl.operands.len() == 2
                                && tool.tool_object(appl.operator).is_some()
                            {
                                let _ =
                                    scan_infallible_prefix(tool, appl.operands[1], targets, mask);
                            }
                        }
                    }
                    false
                }
            }
        }
        _ => false,
    }
}
