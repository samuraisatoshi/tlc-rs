use tla_eval::context::Context;
use tla_eval::opcode::*;
use tla_msg::ec;
use tla_sema::graph::{Data, Nid};
use tla_value::error::{fail_params, VResult};
use tla_value::Value;

use crate::liveness::while_plus::SafetyProp;

use super::te_ast::{resolve_op_with_args, subst_context};
use super::while_plus_track::{Extractor, MAX_QUANT_EXPAND};

impl<'a> Extractor<'a> {
    pub(super) fn reject_formula<T>(&self, node: Nid) -> VResult<T> {
        fail_params(
            ec::TLC_LIVE_CANNOT_HANDLE_FORMULA,
            &[self.tool.node_text(node)],
        )
    }

    pub(super) fn eval_const_bool(&self, node: Nid, con: &Context) -> VResult<bool> {
        let empty = self.tool.empty_state();
        match self
            .tool
            .eval(node, con, &empty, Some(&empty), eval_control::CLEAR)?
        {
            Value::Bool(v) => Ok(v),
            _ => fail_params(
                ec::TLC_EXPECTED_VALUE,
                &["boolean".to_string(), self.tool.node_text(node)],
            ),
        }
    }

    fn unwrap_wrappers(
        &self,
        mut node: Nid,
        con: &Context,
        depth: usize,
    ) -> VResult<(Nid, Context, usize)> {
        let mut cur_con = con.clone();
        let mut cur_depth = depth;
        loop {
            if cur_depth > 64 {
                return self.reject_formula(node);
            }
            match &self.tool.sema.node(node).data {
                Data::Label(lb) => {
                    node = lb.body;
                    cur_depth += 1;
                }
                Data::LetIn(li) => {
                    node = li.body;
                    cur_depth += 1;
                }
                Data::SubstIn(_) | Data::ApSubstIn(_) => {
                    let (body, next_con) = subst_context(self.tool, node, &cur_con);
                    node = body;
                    cur_con = next_con;
                    cur_depth += 1;
                }
                _ => return Ok((node, cur_con, cur_depth)),
            }
        }
    }

    pub(super) fn extract_closure(
        &mut self,
        node: Nid,
        con: &Context,
        negated: bool,
        allow_arrow: bool,
        depth: usize,
    ) -> VResult<SafetyProp> {
        let (node, con, depth) = self.unwrap_wrappers(node, con, depth)?;
        let level = self.tool.get_level_bound(node, &con);
        if level == 0 {
            let v = self.eval_const_bool(node, &con)? ^ negated;
            return Ok(if v {
                SafetyProp::True
            } else {
                SafetyProp::False
            });
        }
        if level == 1 {
            let atom = self.intern_state(node, &con);
            return Ok(if negated {
                SafetyProp::InitNot(atom)
            } else {
                SafetyProp::Init(atom)
            });
        }
        if level == 2 {
            return self.reject_formula(node);
        }
        let Data::OpAppl(appl) = &self.tool.sema.node(node).data else {
            return self.reject_formula(node);
        };
        let (opcode, expanded) = resolve_op_with_args(self.tool, node, &con);
        if let Some((body, con1)) = expanded {
            return self.extract_closure(body, &con1, negated, allow_arrow, depth + 1);
        }
        match opcode {
            OPCODE_NOP => {
                self.extract_closure(appl.operands[0], &con, negated, allow_arrow, depth + 1)
            }
            OPCODE_LNOT => self.extract_closure(appl.operands[0], &con, !negated, false, depth + 1),
            OPCODE_ARROW => {
                if negated || !allow_arrow {
                    return self.reject_formula(node);
                }
                let env = self.extract_closure(appl.operands[0], &con, false, false, depth + 1)?;
                let sys = self.extract_closure(appl.operands[1], &con, false, true, depth + 1)?;
                if sys == SafetyProp::True {
                    Ok(SafetyProp::True)
                } else {
                    Ok(SafetyProp::WhilePlus(Box::new(env), Box::new(sys)))
                }
            }
            OPCODE_CL | OPCODE_LAND => {
                let args = appl.operands.clone();
                let next_allow = !negated && allow_arrow;
                let mut parts = Vec::with_capacity(args.len());
                for arg in args {
                    parts.push(self.extract_closure(arg, &con, negated, next_allow, depth + 1)?);
                }
                Ok(if negated {
                    combine_disj(parts)
                } else {
                    combine_conj(parts)
                })
            }
            OPCODE_DL | OPCODE_LOR => {
                let args = appl.operands.clone();
                let mut parts = Vec::with_capacity(args.len());
                for arg in args {
                    parts.push(self.extract_closure(arg, &con, negated, false, depth + 1)?);
                }
                Ok(if negated {
                    combine_conj(parts)
                } else {
                    combine_disj(parts)
                })
            }
            OPCODE_IMPLIES => {
                let lhs = appl.operands[0];
                let rhs = appl.operands[1];
                let lhs_prop = self.extract_closure(lhs, &con, !negated, false, depth + 1)?;
                let rhs_prop =
                    self.extract_closure(rhs, &con, negated, !negated && allow_arrow, depth + 1)?;
                Ok(if negated {
                    combine_conj(vec![lhs_prop, rhs_prop])
                } else {
                    combine_disj(vec![lhs_prop, rhs_prop])
                })
            }
            OPCODE_EQUIV => {
                let (a, b) = (appl.operands[0], appl.operands[1]);
                let a_pos = self.extract_closure(a, &con, false, false, depth + 1)?;
                let a_neg = self.extract_closure(a, &con, true, false, depth + 1)?;
                let b_pos = self.extract_closure(b, &con, false, false, depth + 1)?;
                let b_neg = self.extract_closure(b, &con, true, false, depth + 1)?;
                Ok(if negated {
                    combine_disj(vec![
                        combine_conj(vec![a_pos, b_neg]),
                        combine_conj(vec![a_neg, b_pos]),
                    ])
                } else {
                    combine_conj(vec![
                        combine_disj(vec![a_neg, b_pos]),
                        combine_disj(vec![b_neg, a_pos]),
                    ])
                })
            }
            OPCODE_ITE => {
                let (guard, then_br, else_br) =
                    (appl.operands[0], appl.operands[1], appl.operands[2]);
                if self.tool.get_level_bound(guard, &con) > 1 {
                    return self.reject_formula(node);
                }
                let g_pos = self.extract_closure(guard, &con, false, false, depth + 1)?;
                let g_neg = self.extract_closure(guard, &con, true, false, depth + 1)?;
                let t_prop = self.extract_closure(then_br, &con, negated, false, depth + 1)?;
                let e_prop = self.extract_closure(else_br, &con, negated, false, depth + 1)?;
                Ok(combine_disj(vec![
                    combine_conj(vec![g_pos, t_prop]),
                    combine_conj(vec![g_neg, e_prop]),
                ]))
            }
            OPCODE_BOX => {
                if negated {
                    self.extract_diamond_closure(appl.operands[0], &con, true, depth + 1)
                } else {
                    self.extract_box_closure(appl.operands[0], &con, false, depth + 1)
                }
            }
            OPCODE_DIAMOND => {
                if negated {
                    self.extract_box_closure(appl.operands[0], &con, true, depth + 1)
                } else {
                    self.extract_diamond_closure(appl.operands[0], &con, false, depth + 1)
                }
            }
            OPCODE_LEADTO => {
                if negated {
                    self.reject_formula(node)
                } else {
                    self.extract_leadto_closure(appl.operands[0], appl.operands[1], &con, depth + 1)
                }
            }
            OPCODE_WF | OPCODE_SF => {
                if negated {
                    self.reject_formula(node)
                } else {
                    Ok(SafetyProp::True)
                }
            }
            OPCODE_BF | OPCODE_BE => {
                let is_disj = (opcode == OPCODE_BE) ^ negated;
                let next_allow = !negated && opcode == OPCODE_BF && allow_arrow;
                self.expand_quantifier_closures(
                    node,
                    &con,
                    negated,
                    is_disj,
                    next_allow,
                    false,
                    depth + 1,
                )
            }
            _ => self.reject_formula(node),
        }
    }

    fn extract_box_closure(
        &mut self,
        node: Nid,
        con: &Context,
        neg_inner: bool,
        depth: usize,
    ) -> VResult<SafetyProp> {
        let (node, con, depth) = self.unwrap_wrappers(node, con, depth)?;
        let level = self.tool.get_level_bound(node, &con);
        if level == 0 {
            let v = self.eval_const_bool(node, &con)? ^ neg_inner;
            return Ok(if v {
                SafetyProp::True
            } else {
                SafetyProp::False
            });
        }
        if level == 1 {
            let atom = self.intern_state(node, &con);
            return Ok(if neg_inner {
                SafetyProp::AlwaysStateNot(atom)
            } else {
                SafetyProp::AlwaysState(atom)
            });
        }
        if level == 2 {
            let atom = self.intern_action(node, &con);
            return Ok(if neg_inner {
                SafetyProp::AlwaysActionNot(atom)
            } else {
                SafetyProp::AlwaysAction(atom)
            });
        }
        let Data::OpAppl(appl) = &self.tool.sema.node(node).data else {
            return self.reject_formula(node);
        };
        let (opcode, expanded) = resolve_op_with_args(self.tool, node, &con);
        if let Some((body, con1)) = expanded {
            return self.extract_box_closure(body, &con1, neg_inner, depth + 1);
        }
        match opcode {
            OPCODE_NOP => self.extract_box_closure(appl.operands[0], &con, neg_inner, depth + 1),
            OPCODE_LNOT => self.extract_box_closure(appl.operands[0], &con, !neg_inner, depth + 1),
            OPCODE_BOX if !neg_inner => {
                self.extract_box_closure(appl.operands[0], &con, false, depth + 1)
            }
            OPCODE_BOX if neg_inner => {
                self.extract_diamond_closure(appl.operands[0], &con, true, depth + 1)
            }
            OPCODE_DIAMOND if !neg_inner => {
                self.extract_diamond_closure(appl.operands[0], &con, false, depth + 1)
            }
            OPCODE_DIAMOND if neg_inner => {
                self.extract_box_closure(appl.operands[0], &con, true, depth + 1)
            }
            OPCODE_CL | OPCODE_LAND if !neg_inner => {
                let args = appl.operands.clone();
                let mut parts = Vec::with_capacity(args.len());
                for arg in args {
                    parts.push(self.extract_box_closure(arg, &con, false, depth + 1)?);
                }
                Ok(combine_conj(parts))
            }
            OPCODE_DL | OPCODE_LOR if neg_inner => {
                let args = appl.operands.clone();
                let mut parts = Vec::with_capacity(args.len());
                for arg in args {
                    parts.push(self.extract_box_closure(arg, &con, true, depth + 1)?);
                }
                Ok(combine_conj(parts))
            }
            OPCODE_BF if !neg_inner => {
                self.expand_quantifier_closures(node, &con, false, false, false, true, depth + 1)
            }
            OPCODE_BE if neg_inner => {
                self.expand_quantifier_closures(node, &con, true, false, false, true, depth + 1)
            }
            OPCODE_LEADTO if !neg_inner => {
                self.extract_leadto_closure(appl.operands[0], appl.operands[1], &con, depth + 1)
            }
            OPCODE_WF | OPCODE_SF if !neg_inner => Ok(SafetyProp::True),
            _ => self.reject_formula(node),
        }
    }

    fn extract_diamond_closure(
        &mut self,
        node: Nid,
        con: &Context,
        neg_inner: bool,
        depth: usize,
    ) -> VResult<SafetyProp> {
        let (node, con, depth) = self.unwrap_wrappers(node, con, depth)?;
        let level = self.tool.get_level_bound(node, &con);
        if level == 0 {
            let v = self.eval_const_bool(node, &con)? ^ neg_inner;
            return Ok(if v {
                SafetyProp::True
            } else {
                SafetyProp::False
            });
        }
        if level <= 2 {
            return Ok(SafetyProp::True);
        }
        let Data::OpAppl(appl) = &self.tool.sema.node(node).data else {
            return self.reject_formula(node);
        };
        let (opcode, expanded) = resolve_op_with_args(self.tool, node, &con);
        if let Some((body, con1)) = expanded {
            return self.extract_diamond_closure(body, &con1, neg_inner, depth + 1);
        }
        match opcode {
            OPCODE_NOP => {
                self.extract_diamond_closure(appl.operands[0], &con, neg_inner, depth + 1)
            }
            OPCODE_LNOT => {
                self.extract_diamond_closure(appl.operands[0], &con, !neg_inner, depth + 1)
            }
            OPCODE_DIAMOND if !neg_inner => {
                self.extract_diamond_closure(appl.operands[0], &con, false, depth + 1)
            }
            OPCODE_DIAMOND if neg_inner => {
                let inner = appl.operands[0];
                let inner_level = self.tool.get_level_bound(inner, &con);
                if inner_level == 0 {
                    let v = !self.eval_const_bool(inner, &con)?;
                    Ok(if v {
                        SafetyProp::True
                    } else {
                        SafetyProp::False
                    })
                } else if inner_level <= 2 {
                    Ok(SafetyProp::True)
                } else {
                    self.reject_formula(node)
                }
            }
            OPCODE_BOX if !neg_inner => {
                let inner = appl.operands[0];
                let inner_level = self.tool.get_level_bound(inner, &con);
                if inner_level == 0 {
                    let v = self.eval_const_bool(inner, &con)?;
                    Ok(if v {
                        SafetyProp::True
                    } else {
                        SafetyProp::False
                    })
                } else if inner_level <= 2 {
                    Ok(SafetyProp::True)
                } else {
                    self.extract_diamond_closure(inner, &con, false, depth + 1)
                }
            }
            OPCODE_BOX if neg_inner => {
                self.extract_diamond_closure(appl.operands[0], &con, true, depth + 1)
            }
            OPCODE_DL | OPCODE_LOR if !neg_inner => {
                let args = appl.operands.clone();
                let mut parts = Vec::with_capacity(args.len());
                for arg in args {
                    parts.push(self.extract_diamond_closure(arg, &con, false, depth + 1)?);
                }
                Ok(combine_disj(parts))
            }
            OPCODE_CL | OPCODE_LAND if neg_inner => {
                let args = appl.operands.clone();
                let mut parts = Vec::with_capacity(args.len());
                for arg in args {
                    parts.push(self.extract_diamond_closure(arg, &con, true, depth + 1)?);
                }
                Ok(combine_disj(parts))
            }
            OPCODE_WF | OPCODE_SF if !neg_inner => Ok(SafetyProp::True),
            _ => self.reject_formula(node),
        }
    }

    fn extract_leadto_closure(
        &mut self,
        lhs: Nid,
        rhs: Nid,
        con: &Context,
        depth: usize,
    ) -> VResult<SafetyProp> {
        let (rhs, rhs_con, depth) = self.unwrap_wrappers(rhs, con, depth)?;
        let rhs_level = self.tool.get_level_bound(rhs, &rhs_con);
        if rhs_level == 0 {
            let v = self.eval_const_bool(rhs, &rhs_con)?;
            if v {
                return Ok(SafetyProp::True);
            }
            return self.extract_box_closure(lhs, con, true, depth + 1);
        }
        let lhs_level = self.tool.get_level_bound(lhs, con);
        if lhs_level <= 2 && rhs_level <= 2 {
            Ok(SafetyProp::True)
        } else {
            self.reject_formula(rhs)
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn expand_quantifier_closures(
        &mut self,
        node: Nid,
        con: &Context,
        negated: bool,
        is_disj: bool,
        allow_arrow: bool,
        in_box: bool,
        depth: usize,
    ) -> VResult<SafetyProp> {
        let body = self.tool.sema.op_appl(node).operands[0];
        let empty = self.tool.empty_state();
        let Ok(mut contexts) =
            self.tool
                .contexts(node, con, &empty, Some(&empty), eval_control::CLEAR)
        else {
            return self.reject_formula(node);
        };
        let mut parts = Vec::new();
        while let Some(con1) = contexts.next_context()? {
            if parts.len() >= MAX_QUANT_EXPAND {
                return self.reject_formula(node);
            }
            let item = if in_box {
                self.extract_box_closure(body, &con1, negated, depth)?
            } else {
                self.extract_closure(body, &con1, negated, allow_arrow, depth)?
            };
            parts.push(item);
        }
        Ok(if is_disj {
            combine_disj(parts)
        } else {
            combine_conj(parts)
        })
    }
}

pub(super) fn combine_conj(items: Vec<SafetyProp>) -> SafetyProp {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        match item {
            SafetyProp::False => return SafetyProp::False,
            SafetyProp::True => {}
            other => out.push(other),
        }
    }
    match out.len() {
        0 => SafetyProp::True,
        1 => out.pop().unwrap(),
        _ => SafetyProp::Conj(out),
    }
}

pub(super) fn combine_disj(items: Vec<SafetyProp>) -> SafetyProp {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        match item {
            SafetyProp::True => return SafetyProp::True,
            SafetyProp::False => {}
            other => out.push(other),
        }
    }
    match out.len() {
        0 => SafetyProp::False,
        1 => out.pop().unwrap(),
        _ => SafetyProp::Disj(out),
    }
}
