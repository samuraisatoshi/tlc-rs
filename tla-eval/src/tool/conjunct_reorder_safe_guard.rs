use std::collections::HashSet;

use tla_sema::ast::{
    CONSTANT_DECL_KIND, FORMAL_PARAM_KIND, USER_DEFINED_OP_KIND, VARIABLE_DECL_KIND,
};
use tla_sema::graph::{Data, Nid};
use tla_value::Value;

use crate::context::Context;
use crate::obj::Obj;
use crate::opcode::{
    OPCODE_EQ, OPCODE_IN, OPCODE_LNOT, OPCODE_NOP, OPCODE_NOTEQ, OPCODE_NOTIN, OPCODE_PRIME,
    OPCODE_SE, OPCODE_TUP,
};
use crate::tool::conjunct_reorder::MAX_WALK_DEPTH;
use crate::tool::conjunct_reorder_sc::std_method_name;
use crate::tool::ToolInner;
use crate::values::MethodValue;

impl ToolInner {
    pub(super) fn is_safe_guard_conjunct(&self, node: Nid, c: &Context) -> bool {
        let mut visited = HashSet::new();
        self.scan_safe_guard(node, c, 0, &mut visited)
    }

    fn scan_safe_guard(
        &self,
        node: Nid,
        c: &Context,
        depth: usize,
        visited: &mut HashSet<Nid>,
    ) -> bool {
        if node == Nid::NULL || depth > MAX_WALK_DEPTH {
            return false;
        }
        match &self.sema.node(node).data {
            Data::Label(label) => self.scan_safe_guard(label.body, c, depth + 1, visited),
            Data::OpAppl(appl) => {
                if !appl.ranges.is_empty() {
                    return false;
                }
                let code = self.resolved_opcode(appl.operator, c, false);
                let args = &appl.operands;
                match code {
                    OPCODE_NOP if args.len() == 1 => {
                        self.scan_safe_guard(args[0], c, depth + 1, visited)
                    }
                    OPCODE_LNOT if args.len() == 1 => {
                        self.scan_safe_guard(args[0], c, depth + 1, visited)
                    }
                    OPCODE_EQ | OPCODE_NOTEQ if args.len() == 2 => {
                        self.is_safe_guard_term(args[0], c, depth + 1, visited)
                            && self.is_safe_guard_term(args[1], c, depth + 1, visited)
                    }
                    OPCODE_IN | OPCODE_NOTIN if args.len() == 2 => {
                        self.is_safe_guard_term(args[0], c, depth + 1, visited)
                            && self.is_safe_guard_set(args[1], c, depth + 1, visited)
                    }
                    0 if args.len() == 2 => {
                        let Obj::Value(val) = self.lookup(appl.operator, c, false) else {
                            return false;
                        };
                        let Some(method) = MethodValue::of(&val) else {
                            return false;
                        };
                        if !is_safe_cmp_method(method.signature) {
                            return false;
                        }
                        self.is_safe_guard_term(args[0], c, depth + 1, visited)
                            && self.is_safe_guard_term(args[1], c, depth + 1, visited)
                    }
                    0 if args.is_empty() => match self.lookup(appl.operator, c, false) {
                        Obj::Node(def)
                            if self.sema.kind(def) == USER_DEFINED_OP_KIND
                                && self.sema.arity(def) == 0 =>
                        {
                            let body = self.op_body(def);
                            if body != Nid::NULL && visited.insert(body) {
                                let ok = self.scan_safe_guard(body, c, depth + 1, visited);
                                visited.remove(&body);
                                return ok;
                            }
                            false
                        }
                        Obj::Value(Value::Bool(_)) => true,
                        _ => false,
                    },
                    _ => false,
                }
            }
            _ => false,
        }
    }

    fn is_safe_guard_term(
        &self,
        node: Nid,
        c: &Context,
        depth: usize,
        visited: &mut HashSet<Nid>,
    ) -> bool {
        if node == Nid::NULL || depth > MAX_WALK_DEPTH {
            return false;
        }
        match &self.sema.node(node).data {
            Data::Numeral(_) | Data::Str { .. } => true,
            Data::Label(label) => self.is_safe_guard_term(label.body, c, depth + 1, visited),
            Data::OpAppl(appl) => {
                if !appl.ranges.is_empty() {
                    return false;
                }
                let code = self.resolved_opcode(appl.operator, c, false);
                let args = &appl.operands;
                match code {
                    OPCODE_NOP if args.len() == 1 => {
                        self.is_safe_guard_term(args[0], c, depth + 1, visited)
                    }
                    OPCODE_PRIME if args.len() == 1 => self.plain_var_node(args[0], c).is_some(),
                    OPCODE_TUP => args
                        .iter()
                        .all(|&a| self.is_safe_guard_term(a, c, depth + 1, visited)),
                    0 if args.is_empty() => match self.lookup(appl.operator, c, false) {
                        Obj::Node(def) => {
                            let kind = self.sema.kind(def);
                            if matches!(
                                kind,
                                VARIABLE_DECL_KIND | CONSTANT_DECL_KIND | FORMAL_PARAM_KIND
                            ) {
                                return self.sema.arity(def) == 0;
                            }
                            if kind == USER_DEFINED_OP_KIND && self.sema.arity(def) == 0 {
                                let body = self.op_body(def);
                                if body != Nid::NULL && visited.insert(body) {
                                    let ok = self.is_safe_guard_term(body, c, depth + 1, visited);
                                    visited.remove(&body);
                                    return ok;
                                }
                            }
                            false
                        }
                        Obj::Value(val) => is_primitive_guard_value(&val),
                    },
                    _ => false,
                }
            }
            _ => false,
        }
    }

    fn is_safe_guard_set(
        &self,
        node: Nid,
        c: &Context,
        depth: usize,
        visited: &mut HashSet<Nid>,
    ) -> bool {
        if node == Nid::NULL || depth > MAX_WALK_DEPTH {
            return false;
        }
        match &self.sema.node(node).data {
            Data::Label(label) => self.is_safe_guard_set(label.body, c, depth + 1, visited),
            Data::OpAppl(appl) => {
                if !appl.ranges.is_empty() {
                    return false;
                }
                let code = self.resolved_opcode(appl.operator, c, false);
                let args = &appl.operands;
                match code {
                    OPCODE_NOP if args.len() == 1 => {
                        self.is_safe_guard_set(args[0], c, depth + 1, visited)
                    }
                    OPCODE_SE => args
                        .iter()
                        .all(|&a| self.is_safe_guard_term(a, c, depth + 1, visited)),
                    0 if args.is_empty() => match self.lookup(appl.operator, c, false) {
                        Obj::Value(Value::Interval(_)) => true,
                        Obj::Value(Value::Set(se)) => {
                            se.with_raw_elems(|elems| elems.iter().all(is_primitive_guard_value))
                        }
                        _ => false,
                    },
                    _ => false,
                }
            }
            _ => false,
        }
    }
}

fn is_safe_cmp_method(sig: &str) -> bool {
    let Some(name) = std_method_name(sig) else {
        return false;
    };
    matches!(
        name,
        "Naturals.LE"
            | "Naturals.GEQ"
            | "Naturals.LT"
            | "Naturals.GT"
            | "Integers.LE"
            | "Integers.GEQ"
            | "Integers.LT"
            | "Integers.GT"
    )
}

fn is_primitive_guard_value(value: &Value) -> bool {
    matches!(
        value,
        Value::Int(_) | Value::Bool(_) | Value::Str(_) | Value::Model(_)
    )
}
