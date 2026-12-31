use tla_eval::context::Context;
use tla_eval::opcode::*;
use tla_sema::graph::{Data, Nid};

use crate::liveness::while_plus::{CompiledSafetyProp, SafetyProp};

use super::te_ast::{resolve_op_with_args, subst_context};
use super::while_plus_track::Extractor;

pub(super) fn compile_hyps(hyps: &[SafetyProp]) -> Option<CompiledSafetyProp> {
    if hyps.is_empty() {
        return None;
    }
    let prop = if hyps.len() == 1 {
        hyps[0].clone()
    } else {
        SafetyProp::Conj(hyps.to_vec())
    };
    CompiledSafetyProp::compile(&prop)
}

impl Extractor<'_> {
    pub(super) fn is_pure_safety(&self, node: Nid, con: &Context, depth: usize) -> bool {
        self.is_pure_safety_pol(node, con, false, depth)
    }

    fn is_pure_safety_pol(&self, node: Nid, con: &Context, neg: bool, depth: usize) -> bool {
        if depth > 64 {
            return false;
        }
        match &self.tool.sema.node(node).data {
            Data::Label(lb) => self.is_pure_safety_pol(lb.body, con, neg, depth + 1),
            Data::LetIn(li) => self.is_pure_safety_pol(li.body, con, neg, depth + 1),
            Data::SubstIn(_) | Data::ApSubstIn(_) => {
                let (body, con1) = subst_context(self.tool, node, con);
                self.is_pure_safety_pol(body, &con1, neg, depth + 1)
            }
            Data::OpAppl(appl) => {
                let (opcode, expanded) = resolve_op_with_args(self.tool, node, con);
                if let Some((body, con1)) = expanded {
                    return self.is_pure_safety_pol(body, &con1, neg, depth + 1);
                }
                match opcode {
                    OPCODE_NOP => self.is_pure_safety_pol(appl.operands[0], con, neg, depth + 1),
                    OPCODE_LNOT => self.is_pure_safety_pol(appl.operands[0], con, !neg, depth + 1),
                    OPCODE_ARROW => {
                        !neg && self.is_pure_safety_pol(appl.operands[0], con, false, depth + 1)
                            && self.is_pure_safety_pol(appl.operands[1], con, false, depth + 1)
                    }
                    OPCODE_BOX if !neg => {
                        let inner = appl.operands[0];
                        self.tool.get_level_bound(inner, con) <= 2
                            || self.is_pure_safety_pol(inner, con, false, depth + 1)
                    }
                    OPCODE_DIAMOND if neg => {
                        let inner = appl.operands[0];
                        self.tool.get_level_bound(inner, con) <= 2
                            || self.is_pure_safety_pol(inner, con, true, depth + 1)
                    }
                    OPCODE_CL | OPCODE_LAND | OPCODE_DL | OPCODE_LOR => appl
                        .operands
                        .iter()
                        .all(|&arg| self.is_pure_safety_pol(arg, con, neg, depth + 1)),
                    OPCODE_IMPLIES => {
                        self.is_pure_safety_pol(appl.operands[0], con, !neg, depth + 1)
                            && self.is_pure_safety_pol(appl.operands[1], con, neg, depth + 1)
                    }
                    OPCODE_EQUIV => {
                        let (a, b) = (appl.operands[0], appl.operands[1]);
                        self.is_pure_safety_pol(a, con, false, depth + 1)
                            && self.is_pure_safety_pol(a, con, true, depth + 1)
                            && self.is_pure_safety_pol(b, con, false, depth + 1)
                            && self.is_pure_safety_pol(b, con, true, depth + 1)
                    }
                    OPCODE_ITE => {
                        self.tool.get_level_bound(appl.operands[0], con) <= 1
                            && self.is_pure_safety_pol(appl.operands[1], con, neg, depth + 1)
                            && self.is_pure_safety_pol(appl.operands[2], con, neg, depth + 1)
                    }
                    OPCODE_BF | OPCODE_BE => {
                        self.is_pure_safety_pol(appl.operands[0], con, neg, depth + 1)
                    }
                    OPCODE_DIAMOND | OPCODE_BOX | OPCODE_LEADTO | OPCODE_WF | OPCODE_SF => false,
                    _ => self.tool.get_level_bound(node, con) <= 1,
                }
            }
            _ => self.tool.get_level_bound(node, con) <= 1,
        }
    }
}
