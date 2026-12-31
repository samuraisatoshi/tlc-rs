use std::collections::HashSet;

use tla_sema::ast::{CONSTANT_DECL_KIND, USER_DEFINED_OP_KIND};
use tla_sema::graph::{Data, Nid};

use crate::context::Context;
use crate::obj::Obj;
use crate::opcode::{
    OPCODE_CP, OPCODE_CUP, OPCODE_EXC, OPCODE_SE, OPCODE_SOA, OPCODE_SOF, OPCODE_SOR,
    OPCODE_SUBSET, OPCODE_UNION,
};
use crate::tool::ToolInner;

fn recursive_builds_collection(tool: &ToolInner, root: Nid) -> bool {
    let mut work = vec![root];
    while let Some(node) = work.pop() {
        if node.is_null() {
            continue;
        }
        match &tool.sema.node(node).data {
            Data::Label(label) => work.push(label.body),
            Data::LetIn(let_in) => {
                work.push(let_in.body);
                for &def in &let_in.op_defs {
                    work.push(tool.sema.op_def(def).body);
                }
            }
            Data::SubstIn(subst) | Data::ApSubstIn(subst) => {
                work.push(subst.body);
                for item in &subst.substs {
                    work.push(item.expr);
                }
            }
            Data::OpAppl(appl) => {
                if matches!(
                    tool.op_code_of(appl.operator),
                    OPCODE_CP
                        | OPCODE_CUP
                        | OPCODE_SE
                        | OPCODE_SOA
                        | OPCODE_SOF
                        | OPCODE_SOR
                        | OPCODE_SUBSET
                        | OPCODE_UNION
                ) {
                    return true;
                }
                work.extend(appl.operands.iter().copied());
                work.extend(appl.ranges.iter().copied());
            }
            _ => {}
        }
    }
    false
}

fn push_def(
    tool: &ToolInner,
    target: Nid,
    visited: &mut HashSet<Nid>,
    work: &mut Vec<Nid>,
) -> bool {
    let def = tool.sema.op_def(target);
    if (def.in_recursive || def.in_recursive_section)
        && (def.let_in_level == 0 || recursive_builds_collection(tool, def.body))
    {
        return true;
    }
    if visited.insert(target) {
        work.push(def.body);
    }
    false
}

fn push_op_body(
    tool: &ToolInner,
    op: Nid,
    visited: &mut HashSet<Nid>,
    work: &mut Vec<Nid>,
) -> bool {
    if op.is_null() {
        return false;
    }
    let kind = tool.sema.kind(op);
    if kind == USER_DEFINED_OP_KIND && push_def(tool, op, visited, work) {
        return true;
    }
    if kind == USER_DEFINED_OP_KIND || kind == CONSTANT_DECL_KIND {
        if let Obj::Node(target) = tool.lookup(op, &Context::empty(), false) {
            if target != op
                && tool.sema.kind(target) == USER_DEFINED_OP_KIND
                && push_def(tool, target, visited, work)
            {
                return true;
            }
        }
    }
    false
}

pub(super) fn mentions_runtime(tool: &ToolInner, root: Nid, runtime: &HashSet<Nid>) -> bool {
    let mut visited_ops = HashSet::new();
    let mut bound_excepts = HashSet::new();
    let mut work = vec![root];
    while let Some(node) = work.pop() {
        if node.is_null() {
            continue;
        }
        match &tool.sema.node(node).data {
            Data::Numeral(_) | Data::Decimal(_) | Data::Str { .. } => {}
            Data::At { except_ref, .. } => {
                if !bound_excepts.contains(except_ref) {
                    return true;
                }
            }
            Data::Label(label) => work.push(label.body),
            Data::LetIn(let_in) => {
                if !let_in.insts.is_empty() {
                    return true;
                }
                work.push(let_in.body);
                for &def in &let_in.op_defs {
                    let od = tool.sema.op_def(def);
                    if (od.in_recursive || od.in_recursive_section)
                        && recursive_builds_collection(tool, od.body)
                    {
                        return true;
                    }
                    work.push(od.body);
                }
            }
            Data::OpArg(arg) => {
                if runtime.contains(&arg.op)
                    || push_op_body(tool, arg.op, &mut visited_ops, &mut work)
                {
                    return true;
                }
            }
            Data::SubstIn(subst) | Data::ApSubstIn(subst) => {
                work.push(subst.body);
                for item in &subst.substs {
                    work.push(item.expr);
                }
            }
            Data::OpAppl(appl) => {
                if runtime.contains(&appl.operator)
                    || push_op_body(tool, appl.operator, &mut visited_ops, &mut work)
                {
                    return true;
                }
                if tool.op_code_of(appl.operator) == OPCODE_EXC {
                    bound_excepts.insert(node);
                }
                work.extend(appl.operands.iter().copied());
                work.extend(appl.ranges.iter().copied());
            }
            _ => return true,
        }
    }
    false
}
