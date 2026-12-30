use tla_eval::context::Context;
use tla_eval::obj::Obj;
use tla_eval::opcode::*;
use tla_eval::tool::ToolInner;
use tla_sema::graph::{Data, Nid};

pub(super) fn contains_arrow_ast(tool: &ToolInner, node: Nid, con: &Context, depth: usize) -> bool {
    if depth > 64 {
        return false;
    }
    match &tool.sema.node(node).data {
        Data::Label(lb) => contains_arrow_ast(tool, lb.body, con, depth + 1),
        Data::LetIn(li) => contains_arrow_ast(tool, li.body, con, depth + 1),
        Data::SubstIn(s) | Data::ApSubstIn(s) => {
            let mut con1 = con.clone();
            for sub in &s.substs {
                con1.push(sub.op, tool.get_val(sub.expr, con, false));
            }
            contains_arrow_ast(tool, s.body, &con1, depth + 1)
        }
        Data::OpAppl(appl) => {
            let mut code = op_code(&tool.sema.name(appl.operator));
            if code == 0 {
                if let Obj::Node(def) = tool.lookup(appl.operator, con, false) {
                    if tool.sema.is_op_def(def) {
                        code = op_code(&tool.sema.name(def));
                        if code == 0 && !tool.sema.op_def(def).in_recursive {
                            let c1 = tool.get_op_context(def, &appl.operands, con, false);
                            let body = tool.sema.op_def(def).body;
                            return contains_arrow_ast(tool, body, &c1, depth + 1);
                        }
                    }
                }
            }
            if code == OPCODE_ARROW {
                return true;
            }
            matches!(
                code,
                OPCODE_CL
                    | OPCODE_LAND
                    | OPCODE_DL
                    | OPCODE_LOR
                    | OPCODE_BOX
                    | OPCODE_DIAMOND
                    | OPCODE_LNOT
                    | OPCODE_IMPLIES
                    | OPCODE_EQUIV
                    | OPCODE_ITE
                    | OPCODE_NOP
                    | OPCODE_BF
                    | OPCODE_BE
                    | OPCODE_LEADTO
            ) && appl
                .operands
                .iter()
                .any(|&arg| contains_arrow_ast(tool, arg, con, depth + 1))
        }
        _ => false,
    }
}
