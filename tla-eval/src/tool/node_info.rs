use tla_sema::graph::Nid;
use tla_value::Value;

use crate::obj::Obj;

pub(crate) const NODE_FLAG_IS_OP_DEF: u8 = 1 << 0;
pub(crate) const NODE_FLAG_HAS_AT: u8 = 1 << 1;
pub(crate) const NODE_FLAG_TAIL_METHOD: u8 = 1 << 2;
pub(crate) const NODE_FLAG_CONJ_MAY_REORDER: u8 = 1 << 3;
pub(crate) const NODE_FLAG_MAY_HAVE_CLOSURE: u8 = 1 << 4;

pub(crate) struct NodeInfo {
    pub kind: i32,
    pub op_body: Nid,
    pub tail: Option<Obj>,
    pub thm_body: Nid,
    pub var_slot: Option<u32>,
    pub appl_var: Option<Nid>,
    pub appl_var_slot: Option<(Nid, u32)>,
    pub primed_var_slot: Option<(Nid, u32)>,
    pub appl_opcode: u8,
    pub flags: u8,
    pub let_pure_mask: u64,
    pub let_strict_mask: u64,
    pub strict_if_concrete: Option<Box<crate::tool::strict_cond::StrictIfConcrete>>,
    pub let_plan: Option<crate::tool::direct_fcn::LetGuardPlan>,
    pub direct_fcn: Option<crate::tool::direct_fcn::DirectFcn>,
    pub bit_set: Option<crate::tool::bitset::BitSet64>,
    pub strict_params: Option<(u8, [Nid; 8], u8)>,
    pub literal: Option<Value>,
    pub compiled: Option<crate::tool::compiled::CompiledOp>,
    pub state_pred: Option<std::sync::Arc<crate::tool::state_ir::CompiledPred>>,
}

impl NodeInfo {
    #[inline]
    pub(crate) fn opcode(&self) -> i32 {
        i32::from(self.appl_opcode)
    }

    #[inline]
    pub(crate) fn is_op_def(&self) -> bool {
        (self.flags & NODE_FLAG_IS_OP_DEF) != 0
    }

    #[inline]
    pub(crate) fn has_at(&self) -> bool {
        (self.flags & NODE_FLAG_HAS_AT) != 0
    }

    #[inline]
    pub(crate) fn tail_is_method(&self) -> bool {
        (self.flags & NODE_FLAG_TAIL_METHOD) != 0
    }

    #[inline]
    pub(crate) fn conj_may_reorder(&self) -> bool {
        (self.flags & NODE_FLAG_CONJ_MAY_REORDER) != 0
    }

    #[inline]
    pub(crate) fn may_have_closure(&self) -> bool {
        (self.flags & NODE_FLAG_MAY_HAVE_CLOSURE) != 0
    }
}

pub(super) fn op_def_may_have_closure(sema: &tla_sema::sema::Sema, def: Nid) -> bool {
    use crate::opcode::{op_code, OPCODE_CDOT, OPCODE_DL, OPCODE_LOR, OPCODE_NOP};
    use tla_sema::ast::OP_APPL_KIND;
    if !sema.is_op_def(def) {
        return false;
    }
    let mut body = sema.op_def(def).body;
    while !body.is_null() && sema.kind(body) == OP_APPL_KIND {
        let appl = sema.op_appl(body);
        if op_code(&sema.name(appl.operator)) == OPCODE_NOP && appl.operands.len() == 1 {
            body = appl.operands[0];
        } else {
            break;
        }
    }
    if body.is_null() || sema.kind(body) != OP_APPL_KIND {
        return false;
    }
    let appl = sema.op_appl(body);
    let code = op_code(&sema.name(appl.operator));
    if !matches!(code, OPCODE_DL | OPCODE_LOR) || appl.operands.len() != 2 {
        return false;
    }
    appl.operands.iter().any(|&arm| {
        let mut cur = arm;
        while !cur.is_null() && sema.kind(cur) == OP_APPL_KIND {
            let a = sema.op_appl(cur);
            if op_code(&sema.name(a.operator)) == OPCODE_NOP && a.operands.len() == 1 {
                cur = a.operands[0];
            } else {
                break;
            }
        }
        !cur.is_null()
            && sema.kind(cur) == OP_APPL_KIND
            && op_code(&sema.name(sema.op_appl(cur).operator)) == OPCODE_CDOT
    })
}

pub(super) fn may_use_at(sema: &tla_sema::sema::Sema, node: Nid) -> bool {
    use tla_sema::ast::{
        AP_SUBST_IN_KIND, AT_NODE_KIND, DECIMAL_KIND, LABEL_KIND, LET_IN_KIND, NUMERAL_KIND,
        OP_APPL_KIND, STRING_KIND, SUBST_IN_KIND, USER_DEFINED_OP_KIND,
    };
    use tla_sema::graph::Data;
    if node.is_null() {
        return false;
    }
    match sema.kind(node) {
        AT_NODE_KIND => true,
        LABEL_KIND => may_use_at(sema, sema.label_body(node)),
        OP_APPL_KIND => {
            let appl = sema.op_appl(node);
            appl.operands.iter().any(|&arg| may_use_at(sema, arg))
                || appl.ranges.iter().any(|&r| may_use_at(sema, r))
        }
        LET_IN_KIND => match &sema.node(node).data {
            Data::LetIn(let_in) => {
                may_use_at(sema, let_in.body)
                    || let_in.op_defs.iter().any(|&def| {
                        sema.kind(def) != USER_DEFINED_OP_KIND
                            || may_use_at(sema, sema.op_def(def).body)
                    })
            }
            _ => true,
        },
        SUBST_IN_KIND | AP_SUBST_IN_KIND => match &sema.node(node).data {
            Data::SubstIn(subst) | Data::ApSubstIn(subst) => {
                may_use_at(sema, subst.body)
                    || subst.substs.iter().any(|sub| may_use_at(sema, sub.expr))
            }
            _ => true,
        },
        NUMERAL_KIND | DECIMAL_KIND | STRING_KIND => false,
        _ => true,
    }
}
