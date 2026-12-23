use std::collections::HashSet;

use tla_sema::ast::{
    CONSTANT_DECL_KIND, FORMAL_PARAM_KIND, USER_DEFINED_OP_KIND, VARIABLE_DECL_KIND,
};
use tla_sema::graph::{Data, Nid};
use tla_value::Value;

use crate::context::Context;
use crate::obj::Obj;
use crate::opcode::{
    OPCODE_CL, OPCODE_DL, OPCODE_EQ, OPCODE_EQUIV, OPCODE_IMPLIES, OPCODE_IN, OPCODE_ITE,
    OPCODE_LAND, OPCODE_LNOT, OPCODE_LOR, OPCODE_NOP, OPCODE_PAIR, OPCODE_PRIME, OPCODE_RC,
    OPCODE_SE, OPCODE_TUP, OPCODE_UNCHANGED,
};
use crate::tool::conjunct_reorder::MAX_WALK_DEPTH;
use crate::tool::conjunct_reorder_guard::DomKind;
use crate::tool::ToolInner;
use crate::values::{LazyValue, MethodValue, SetPredValue, UserValue};

impl ToolInner {
    pub(super) fn has_partial_op(
        &self,
        node: Nid,
        c: &Context,
        depth: usize,
        visited: &mut HashSet<Nid>,
    ) -> bool {
        if node == Nid::NULL || depth > MAX_WALK_DEPTH {
            return true;
        }
        match &self.sema.node(node).data {
            Data::Numeral(_) | Data::Str { .. } => false,
            Data::Label(label) => self.has_partial_op(label.body, c, depth + 1, visited),
            Data::OpArg(op_arg) => self.has_op_ref_partial(op_arg.op, &[], c, depth, visited),
            Data::OpAppl(_) => self.has_appl_partial(node, c, depth, visited),
            Data::LetIn(let_in) => {
                for &def in &let_in.op_defs {
                    if self.sema.kind(def) == USER_DEFINED_OP_KIND {
                        let body = self.sema.op_def(def).body;
                        if body != Nid::NULL && visited.insert(body) {
                            let partial = self.has_partial_op(body, c, depth + 1, visited);
                            visited.remove(&body);
                            if partial {
                                return true;
                            }
                        }
                    }
                }
                self.has_partial_op(let_in.body, c, depth + 1, visited)
            }
            Data::SubstIn(subst) | Data::ApSubstIn(subst) => {
                let mut con1 = c.clone();
                for sub in &subst.substs {
                    if self.has_partial_op(sub.expr, c, depth + 1, visited) {
                        return true;
                    }
                    con1.push(sub.op, self.get_val(sub.expr, c, false));
                }
                self.has_partial_op(subst.body, &con1, depth + 1, visited)
            }
            _ => true,
        }
    }

    fn has_appl_partial(
        &self,
        node: Nid,
        c: &Context,
        depth: usize,
        visited: &mut HashSet<Nid>,
    ) -> bool {
        let appl = self.sema.op_appl(node);
        let code = self.resolved_opcode(appl.operator, c, false);
        let args = &appl.operands;
        match code {
            OPCODE_SE | OPCODE_TUP | OPCODE_RC | OPCODE_PAIR | OPCODE_NOP | OPCODE_UNCHANGED
            | OPCODE_CL | OPCODE_LAND | OPCODE_DL | OPCODE_LOR | OPCODE_ITE | OPCODE_IMPLIES
            | OPCODE_EQUIV | OPCODE_LNOT => args
                .iter()
                .any(|&arg| self.has_partial_op(arg, c, depth + 1, visited)),
            OPCODE_PRIME if args.len() == 1 => self.is_plain_var_node(args[0], c),
            OPCODE_EQ if args.len() == 2 => {
                self.has_partial_op(args[0], c, depth + 1, visited)
                    || self.has_partial_op(args[1], c, depth + 1, visited)
            }
            OPCODE_IN if args.len() == 2 => {
                self.domain_kind(args[1], c, depth + 1) != DomKind::FiniteSet
                    || self.has_partial_op(args[0], c, depth + 1, visited)
                    || self.has_partial_op(args[1], c, depth + 1, visited)
            }
            0 if args.is_empty() => self.has_op_ref_partial(appl.operator, &[], c, depth, visited),
            _ => true,
        }
    }

    fn is_plain_var_node(&self, node: Nid, c: &Context) -> bool {
        if !matches!(self.sema.node(node).data, Data::OpAppl(_)) {
            return true;
        }
        let appl = self.sema.op_appl(node);
        if !appl.operands.is_empty() {
            return true;
        }
        !matches!(
            self.lookup(appl.operator, c, false),
            Obj::Node(n) if self.sema.kind(n) == VARIABLE_DECL_KIND
        )
    }

    fn has_op_ref_partial(
        &self,
        op: Nid,
        args: &[Nid],
        c: &Context,
        depth: usize,
        visited: &mut HashSet<Nid>,
    ) -> bool {
        match self.lookup(op, c, false) {
            Obj::Node(def) => {
                let kind = self.sema.kind(def);
                if matches!(
                    kind,
                    VARIABLE_DECL_KIND | CONSTANT_DECL_KIND | FORMAL_PARAM_KIND
                ) {
                    return self.sema.arity(def) != 0;
                }
                if kind == USER_DEFINED_OP_KIND {
                    let body = self.op_body(def);
                    if body != Nid::NULL && visited.insert(body) {
                        let c1 = if args.is_empty() {
                            c.clone()
                        } else {
                            self.get_op_context(def, args, c, true)
                        };
                        let partial = self.has_partial_op(body, &c1, depth + 1, visited);
                        visited.remove(&body);
                        return partial;
                    }
                    return true;
                }
                true
            }
            Obj::Value(val) => self.value_has_effect_or_partial(&val, depth + 1, visited, true),
        }
    }

    pub(super) fn value_has_effect_or_partial(
        &self,
        value: &Value,
        depth: usize,
        visited: &mut HashSet<Nid>,
        check_partial: bool,
    ) -> bool {
        if depth > MAX_WALK_DEPTH {
            return true;
        }
        match value {
            Value::Set(se) => {
                let elems = se.with_raw_elems(|e| e.to_vec());
                elems
                    .iter()
                    .any(|v| self.value_has_effect_or_partial(v, depth + 1, visited, check_partial))
            }
            Value::Tuple(t) => t
                .elems
                .iter()
                .any(|v| self.value_has_effect_or_partial(v, depth + 1, visited, check_partial)),
            Value::Record(r) => {
                let vals = crate::lock::lock(&r.values).clone();
                vals.iter()
                    .any(|v| self.value_has_effect_or_partial(v, depth + 1, visited, check_partial))
            }
            Value::Fcn(f) => {
                let vals = crate::lock::lock(&f.values).clone();
                vals.iter()
                    .any(|v| self.value_has_effect_or_partial(v, depth + 1, visited, check_partial))
            }
            Value::Subset(s) => {
                self.value_has_effect_or_partial(&s.set, depth + 1, visited, check_partial)
            }
            Value::Union(u) => {
                self.value_has_effect_or_partial(&u.set, depth + 1, visited, check_partial)
            }
            Value::Cup(u) => {
                self.value_has_effect_or_partial(&u.set1, depth + 1, visited, check_partial)
                    || self.value_has_effect_or_partial(&u.set2, depth + 1, visited, check_partial)
            }
            Value::Cap(u) => {
                self.value_has_effect_or_partial(&u.set1, depth + 1, visited, check_partial)
                    || self.value_has_effect_or_partial(&u.set2, depth + 1, visited, check_partial)
            }
            Value::Diff(d) => {
                self.value_has_effect_or_partial(&d.set1, depth + 1, visited, check_partial)
                    || self.value_has_effect_or_partial(&d.set2, depth + 1, visited, check_partial)
            }
            Value::SetOfFcns(f) => {
                self.value_has_effect_or_partial(&f.domain, depth + 1, visited, check_partial)
                    || self.value_has_effect_or_partial(&f.range, depth + 1, visited, check_partial)
            }
            Value::SetOfRcds(r) => r
                .values
                .iter()
                .any(|v| self.value_has_effect_or_partial(v, depth + 1, visited, check_partial)),
            Value::SetOfTuples(t) => t
                .sets
                .iter()
                .any(|v| self.value_has_effect_or_partial(v, depth + 1, visited, check_partial)),
            Value::Ext(_) => {
                if let Some(lazy) = LazyValue::of(value) {
                    return if check_partial {
                        self.has_partial_op(lazy.expr, &lazy.con, depth + 1, visited)
                    } else {
                        self.has_observable_side_effect(lazy.expr, &lazy.con, depth + 1, visited)
                    };
                }
                if let Some(sp) = SetPredValue::of(value) {
                    if self.value_has_effect_or_partial(
                        &sp.base_set(),
                        depth + 1,
                        visited,
                        check_partial,
                    ) {
                        return true;
                    }
                    return if check_partial {
                        self.has_partial_op(sp.pred_node(), sp.pred_context(), depth + 1, visited)
                    } else {
                        self.has_observable_side_effect(
                            sp.pred_node(),
                            sp.pred_context(),
                            depth + 1,
                            visited,
                        )
                    };
                }
                if let Some(method) = MethodValue::of(value) {
                    return if check_partial {
                        true
                    } else {
                        !crate::tool::strict_analysis::is_pure_method_sig(method.signature)
                    };
                }
                if UserValue::of(value).is_some() {
                    return check_partial;
                }
                true
            }
            Value::Undef | Value::Null => true,
            Value::Bool(_)
            | Value::Int(_)
            | Value::Str(_)
            | Value::Model(_)
            | Value::Interval(_) => false,
        }
    }

    pub(super) fn has_short_circuit_guard(&self, node: Nid, c: &Context, depth: usize) -> bool {
        let mut visited = HashSet::new();
        self.scan_short_circuit_guard(node, c, depth, &mut visited)
    }

    fn scan_short_circuit_guard(
        &self,
        node: Nid,
        c: &Context,
        depth: usize,
        visited: &mut HashSet<Nid>,
    ) -> bool {
        if node == Nid::NULL || depth > MAX_WALK_DEPTH {
            return true;
        }
        match &self.sema.node(node).data {
            Data::Label(label) => self.scan_short_circuit_guard(label.body, c, depth + 1, visited),
            Data::LetIn(let_in) => {
                self.scan_short_circuit_guard(let_in.body, c, depth + 1, visited)
            }
            Data::SubstIn(subst) | Data::ApSubstIn(subst) => {
                let mut con1 = c.clone();
                for sub in &subst.substs {
                    con1.push(sub.op, self.get_val(sub.expr, c, false));
                }
                self.scan_short_circuit_guard(subst.body, &con1, depth + 1, visited)
            }
            Data::OpAppl(appl) => {
                let code = self.resolved_opcode(appl.operator, c, false);
                if matches!(
                    code,
                    OPCODE_CL | OPCODE_LAND | OPCODE_DL | OPCODE_LOR | OPCODE_IMPLIES | OPCODE_ITE
                ) || code == crate::opcode::OPCODE_CASE
                {
                    return true;
                }
                if code == OPCODE_NOP && appl.operands.len() == 1 {
                    return self.scan_short_circuit_guard(appl.operands[0], c, depth + 1, visited);
                }
                if code == 0 && appl.operands.is_empty() {
                    if let Obj::Node(def) = self.lookup(appl.operator, c, false) {
                        if self.sema.kind(def) == USER_DEFINED_OP_KIND {
                            let body = self.op_body(def);
                            if body != Nid::NULL && visited.insert(body) {
                                let found =
                                    self.scan_short_circuit_guard(body, c, depth + 1, visited);
                                visited.remove(&body);
                                return found;
                            }
                        }
                    }
                }
                false
            }
            _ => false,
        }
    }
}
