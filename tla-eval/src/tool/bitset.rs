use tla_sema::ast::{NUMERAL_KIND, STRING_KIND};
use tla_sema::graph::{Data, Nid};
use tla_value::Value;

use crate::obj::Obj;
use crate::opcode::OPCODE_SE;
use crate::tool::ToolInner;

#[derive(Debug, Clone, Copy)]
pub(crate) enum BitSet64 {
    IntRange { low: i32, high: i32 },
    IntMask { base: i32, mask: u64 },
    StrMask { base: u32, mask: u64 },
    ModelMask { mask: u64 },
}

impl BitSet64 {
    pub(crate) fn from_value(val: &Value) -> Option<BitSet64> {
        match val {
            Value::Interval(intv) => Some(BitSet64::IntRange {
                low: intv.low,
                high: intv.high,
            }),
            Value::Set(set) => {
                let elems = set.normalized_elems().ok()?;
                if elems.is_empty() || elems.len() > 64 {
                    return None;
                }
                if elems.iter().all(|e| matches!(e, Value::Int(_))) {
                    let Value::Int(min_v) = elems[0] else {
                        return None;
                    };
                    let Value::Int(max_v) = elems[elems.len() - 1] else {
                        return None;
                    };
                    if i64::from(max_v) - i64::from(min_v) >= 64 {
                        return None;
                    }
                    let mut mask = 0u64;
                    for e in elems {
                        if let Value::Int(v) = e {
                            let bit = (i64::from(*v) - i64::from(min_v)) as u32;
                            mask |= 1u64 << bit;
                        }
                    }
                    return Some(BitSet64::IntMask { base: min_v, mask });
                }
                if elems.iter().all(|e| matches!(e, Value::Str(_))) {
                    let mut min_tok = u32::MAX;
                    let mut max_tok = 0u32;
                    for e in elems {
                        if let Value::Str(tok) = e {
                            let raw = tok.get();
                            min_tok = min_tok.min(raw);
                            max_tok = max_tok.max(raw);
                        }
                    }
                    if max_tok.saturating_sub(min_tok) >= 64 {
                        return None;
                    }
                    let mut mask = 0u64;
                    for e in elems {
                        if let Value::Str(tok) = e {
                            mask |= 1u64 << (tok.get() - min_tok);
                        }
                    }
                    return Some(BitSet64::StrMask {
                        base: min_tok,
                        mask,
                    });
                }
                if elems
                    .iter()
                    .all(|e| matches!(e, Value::Model(m) if m.ty == 0 && u32::from(m.index) < 64))
                {
                    let mut mask = 0u64;
                    for e in elems {
                        if let Value::Model(m) = e {
                            mask |= 1u64 << u32::from(m.index);
                        }
                    }
                    return Some(BitSet64::ModelMask { mask });
                }
                None
            }
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn contains(self, elem: &Value) -> Option<bool> {
        match self {
            BitSet64::IntRange { low, high } => match elem {
                Value::Int(v) => Some(*v >= low && *v <= high),
                _ => None,
            },
            BitSet64::IntMask { base, mask } => match elem {
                Value::Int(v) => {
                    let off = i64::from(*v) - i64::from(base);
                    Some((0..64).contains(&off) && ((mask >> (off as u32)) & 1) != 0)
                }
                _ => None,
            },
            BitSet64::StrMask { base, mask } => match elem {
                Value::Str(tok) => {
                    let raw = tok.get();
                    if raw < base {
                        return Some(false);
                    }
                    let off = raw - base;
                    Some(off < 64 && ((mask >> off) & 1) != 0)
                }
                _ => None,
            },
            BitSet64::ModelMask { mask } => match elem {
                Value::Model(m) if m.ty == 0 => {
                    let idx = u32::from(m.index);
                    Some(idx < 64 && ((mask >> idx) & 1) != 0)
                }
                _ => None,
            },
        }
    }
}

pub(crate) fn pure_syntactic_set_literal(tool: &ToolInner, node: Nid) -> Option<Value> {
    if tool.tool_object(node).is_some() {
        return None;
    }
    let Data::OpAppl(appl) = &tool.sema.node(node).data else {
        return None;
    };
    if tool.op_code_of(appl.operator) != OPCODE_SE
        || appl.operands.is_empty()
        || appl.operands.len() > 64
    {
        return None;
    }
    let mut vals = Vec::with_capacity(appl.operands.len());
    for &arg in &appl.operands {
        let kind = tool.sema.kind(arg);
        if kind != NUMERAL_KIND && kind != STRING_KIND {
            return None;
        }
        let Some(Obj::Value(val)) = tool.tool_object(arg) else {
            return None;
        };
        if matches!(val, Value::Ext(_) | Value::Null | Value::Undef) {
            return None;
        }
        vals.push(val);
    }
    let set = Value::set(vals, false);
    set.normalize().ok()?;
    Some(set)
}

pub(super) fn fuse_bool_list(
    is_and: bool,
    items: Vec<super::state_ir::BoolIr>,
) -> super::state_ir::BoolIr {
    use super::state_ir::BoolIr;
    if items.len() < 2 {
        return items.into_iter().next().unwrap_or(BoolIr::Const(is_and));
    }
    let mut out: Vec<BoolIr> = Vec::with_capacity(items.len());
    let mut run: Vec<BoolIr> = Vec::new();
    for item in items {
        if item.is_direct_atom() {
            run.push(item);
        } else {
            if run.len() >= 2 {
                let boxed = std::mem::take(&mut run).into_boxed_slice();
                out.push(if is_and {
                    BoolIr::BitAnd(boxed)
                } else {
                    BoolIr::BitOr(boxed)
                });
            } else if let Some(single) = run.pop() {
                out.push(single);
            }
            out.push(item);
        }
    }
    if run.len() >= 2 {
        let boxed = run.into_boxed_slice();
        out.push(if is_and {
            BoolIr::BitAnd(boxed)
        } else {
            BoolIr::BitOr(boxed)
        });
    } else if let Some(single) = run.pop() {
        out.push(single);
    }
    if out.len() == 1 {
        return out.pop().unwrap();
    }
    if is_and {
        BoolIr::And(out.into_boxed_slice())
    } else {
        BoolIr::Or(out.into_boxed_slice())
    }
}
