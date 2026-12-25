use std::collections::{BTreeMap, BTreeSet};

use crate::ast::USER_DEFINED_OP_KIND;
use crate::graph::{Data, Nid};
use crate::sema::Sema;

const MAX_EQ_DEPTH: usize = 64;

pub(crate) struct Auditor<'a> {
    pub(crate) sema: &'a Sema,
    pub(crate) vars: BTreeMap<Nid, String>,
    pub(crate) consts: BTreeMap<Nid, String>,
    pub(crate) ops_by_name: BTreeMap<String, Nid>,
}

#[derive(Default)]
pub(crate) struct ScanAcc {
    pub(crate) vars: BTreeSet<Nid>,
    pub(crate) bound_consts: BTreeSet<Nid>,
    pub(crate) range_consts: BTreeSet<Nid>,
    pub(crate) init_fcn_consts: BTreeSet<Nid>,
    pub(crate) all_consts: BTreeSet<Nid>,
    pub(crate) tokens: Vec<String>,
}

impl<'a> Auditor<'a> {
    pub(crate) fn new(sema: &'a mut Sema, root_mod: Nid) -> Self {
        let mut vars = BTreeMap::new();
        for vid in sema.variable_decls(root_mod) {
            vars.insert(vid, sema.name(vid).to_string());
        }
        let mut consts = BTreeMap::new();
        for cid in sema.constant_decls(root_mod) {
            consts.insert(cid, sema.name(cid).to_string());
        }
        let mut ops_by_name = BTreeMap::new();
        let mut seen_mods = BTreeSet::new();
        collect_ops(sema, root_mod, &mut seen_mods, &mut ops_by_name);
        Self {
            sema: &*sema,
            vars,
            consts,
            ops_by_name,
        }
    }

    pub(crate) fn op_name(&self, id: Nid) -> Option<&str> {
        if id.is_null() {
            return None;
        }
        match &self.sema.node(id).data {
            Data::OpDef(def) => Some(&def.sym.name),
            _ => None,
        }
    }

    fn is_std_def(&self, id: Nid) -> bool {
        match &self.sema.node(id).data {
            Data::OpDef(def) => {
                let m = def.sym.originally_defined_in;
                !m.is_null()
                    && matches!(&self.sema.node(m).data, Data::Module(md) if md.is_standard)
            }
            _ => false,
        }
    }

    fn unwrap_body(&self, mut node: Nid) -> Nid {
        for _ in 0..32 {
            if node.is_null() {
                break;
            }
            match &self.sema.node(node).data {
                Data::LetIn(li) => node = li.body,
                Data::Label(lb) => node = lb.body,
                Data::SubstIn(si) | Data::ApSubstIn(si) => node = si.body,
                Data::OpAppl(appl)
                    if appl.operands.is_empty()
                        && appl.ranges.is_empty()
                        && self.sema.kind(appl.operator) == USER_DEFINED_OP_KIND =>
                {
                    let def = self.sema.op_def(appl.operator);
                    if def.body.is_null() {
                        break;
                    }
                    node = def.body;
                }
                _ => break,
            }
        }
        node
    }

    pub(crate) fn scan(
        &self,
        node: Nid,
        in_init_fcn: bool,
        in_quant_range: bool,
        in_range_op: bool,
        active: &mut BTreeSet<Nid>,
        acc: &mut ScanAcc,
    ) {
        if node.is_null() {
            return;
        }
        if let Some(name) = self.vars.get(&node) {
            acc.vars.insert(node);
            acc.tokens.push(name.clone());
            return;
        }
        if let Some(name) = self.consts.get(&node) {
            acc.all_consts.insert(node);
            if in_quant_range {
                acc.bound_consts.insert(node);
                if in_range_op {
                    acc.range_consts.insert(node);
                }
            } else if in_init_fcn {
                acc.init_fcn_consts.insert(node);
                if in_range_op {
                    acc.range_consts.insert(node);
                }
            }
            acc.tokens.push(name.clone());
            return;
        }
        match &self.sema.node(node).data {
            Data::Str { value } => acc.tokens.push(value.to_string()),
            Data::LetIn(li) => {
                for &def in &li.op_defs {
                    if let Data::OpDef(od) = &self.sema.node(def).data {
                        acc.tokens.push(od.sym.name.to_string());
                        if !od.body.is_null() && active.insert(def) {
                            self.scan(
                                od.body,
                                in_init_fcn,
                                in_quant_range,
                                in_range_op,
                                active,
                                acc,
                            );
                            active.remove(&def);
                        }
                    }
                }
                self.scan(
                    li.body,
                    in_init_fcn,
                    in_quant_range,
                    in_range_op,
                    active,
                    acc,
                );
            }
            Data::Label(lb) => {
                self.scan(
                    lb.body,
                    in_init_fcn,
                    in_quant_range,
                    in_range_op,
                    active,
                    acc,
                );
            }
            Data::SubstIn(si) | Data::ApSubstIn(si) => {
                for s in &si.substs {
                    self.scan(
                        s.expr,
                        in_init_fcn,
                        in_quant_range,
                        in_range_op,
                        active,
                        acc,
                    );
                }
                self.scan(
                    si.body,
                    in_init_fcn,
                    in_quant_range,
                    in_range_op,
                    active,
                    acc,
                );
            }
            Data::OpArg(arg) => {
                self.scan(
                    arg.op,
                    in_init_fcn,
                    in_quant_range,
                    in_range_op,
                    active,
                    acc,
                );
            }
            Data::OpDef(def) => {
                if !self.is_std_def(node) {
                    acc.tokens.push(def.sym.name.to_string());
                    if !def.body.is_null() && active.insert(node) {
                        self.scan(
                            def.body,
                            in_init_fcn,
                            in_quant_range,
                            in_range_op,
                            active,
                            acc,
                        );
                        active.remove(&node);
                    }
                }
            }
            Data::OpAppl(appl) => {
                let op = appl.operator;
                let oname = self.op_name(op).unwrap_or("");
                let range_ctx =
                    in_quant_range || matches!(oname, "$BoundedExists" | "$BoundedForall");
                let fcn_ctx = in_init_fcn || oname == "$FcnConstructor";
                let dots_ctx = in_range_op || oname == "..";
                for &r in &appl.ranges {
                    self.scan(r, fcn_ctx, range_ctx, dots_ctx, active, acc);
                }
                if !self.is_std_def(op) {
                    self.scan(op, in_init_fcn, in_quant_range, dots_ctx, active, acc);
                }
                for &operand in &appl.operands {
                    self.scan(operand, in_init_fcn, in_quant_range, dots_ctx, active, acc);
                }
            }
            _ => {}
        }
    }

    pub(crate) fn trivial_reason(
        &self,
        node: Nid,
        active: &mut BTreeSet<Nid>,
    ) -> Option<&'static str> {
        let node = self.unwrap_body(node);
        if node.is_null() {
            return None;
        }
        match &self.sema.node(node).data {
            Data::OpDef(def) => match def.sym.name.as_ref() {
                "TRUE" => Some("invariant body is constant TRUE"),
                "FALSE" => Some("invariant body is constant FALSE"),
                _ if !def.body.is_null() && !self.is_std_def(node) && active.insert(node) => {
                    let res = self.trivial_reason(def.body, active);
                    active.remove(&node);
                    res
                }
                _ => None,
            },
            Data::OpAppl(appl) => {
                let name = self.op_name(appl.operator).unwrap_or("");
                match name {
                    "TRUE" if appl.operands.is_empty() => Some("invariant body is constant TRUE"),
                    "FALSE" if appl.operands.is_empty() => Some("invariant body is constant FALSE"),
                    "=" | "<=" | ">=" | "=>" | "\\equiv" | "\\subseteq"
                        if appl.operands.len() == 2
                            && self.struct_eq(appl.operands[0], appl.operands[1], 0) =>
                    {
                        Some("invariant is a reflexive tautology")
                    }
                    "\\lor" | "$DisjList" => {
                        if appl
                            .operands
                            .iter()
                            .any(|&o| self.is_always_true(o, active))
                        {
                            return Some("invariant disjunction is always true");
                        }
                        if self.has_excluded_middle(&appl.operands) {
                            return Some("invariant is an excluded-middle tautology");
                        }
                        None
                    }
                    "\\land" | "$ConjList"
                        if !appl.operands.is_empty()
                            && appl
                                .operands
                                .iter()
                                .all(|&o| self.is_always_true(o, active)) =>
                    {
                        Some("every conjunct in the invariant is trivially true")
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn is_always_true(&self, node: Nid, active: &mut BTreeSet<Nid>) -> bool {
        matches!(
            self.trivial_reason(node, active),
            Some("invariant body is constant TRUE")
                | Some("invariant is a reflexive tautology")
                | Some("invariant disjunction is always true")
                | Some("invariant is an excluded-middle tautology")
                | Some("every conjunct in the invariant is trivially true")
        )
    }

    fn has_excluded_middle(&self, ops: &[Nid]) -> bool {
        for i in 0..ops.len() {
            for j in (i + 1)..ops.len() {
                if self.is_negation_of(ops[i], ops[j]) || self.is_negation_of(ops[j], ops[i]) {
                    return true;
                }
            }
        }
        false
    }

    fn is_negation_of(&self, neg_node: Nid, pos_node: Nid) -> bool {
        let neg = self.unwrap_body(neg_node);
        let pos = self.unwrap_body(pos_node);
        if let Data::OpAppl(appl) = &self.sema.node(neg).data {
            if self.op_name(appl.operator) == Some("\\lnot") && appl.operands.len() == 1 {
                return self.struct_eq(appl.operands[0], pos, 0);
            }
        }
        false
    }

    fn struct_eq(&self, a: Nid, b: Nid, depth: usize) -> bool {
        if depth > MAX_EQ_DEPTH {
            return false;
        }
        let a = self.unwrap_body(a);
        let b = self.unwrap_body(b);
        if a == b {
            return true;
        }
        if a.is_null() || b.is_null() {
            return false;
        }
        match (&self.sema.node(a).data, &self.sema.node(b).data) {
            (Data::Numeral(x), Data::Numeral(y)) => x.value == y.value && x.big == y.big,
            (Data::Str { value: x }, Data::Str { value: y }) => x == y,
            (Data::OpAppl(x), Data::OpAppl(y)) => {
                x.operator == y.operator
                    && x.operands.len() == y.operands.len()
                    && x.ranges.len() == y.ranges.len()
                    && x.ranges
                        .iter()
                        .zip(&y.ranges)
                        .all(|(&ra, &rb)| self.struct_eq(ra, rb, depth + 1))
                    && x.operands
                        .iter()
                        .zip(&y.operands)
                        .all(|(&oa, &ob)| self.struct_eq(oa, ob, depth + 1))
            }
            _ => false,
        }
    }

    pub(crate) fn extract_spec_next(&self, spec_id: Nid) -> Option<Nid> {
        self.find_square_action(self.sema.op_def(spec_id).body, 0)
    }

    fn find_square_action(&self, node: Nid, depth: usize) -> Option<Nid> {
        if depth > 16 || node.is_null() {
            return None;
        }
        let node = self.unwrap_body(node);
        if let Data::OpAppl(appl) = &self.sema.node(node).data {
            let name = self.op_name(appl.operator).unwrap_or("");
            if name == "$SquareAct" {
                return appl.operands.first().copied();
            }
            if name == "[]" {
                if let Some(&inner) = appl.operands.first() {
                    return self.find_square_action(inner, depth + 1);
                }
            }
            if matches!(name, "$ConjList" | "\\land") {
                for &op in &appl.operands {
                    if let Some(found) = self.find_square_action(op, depth + 1) {
                        return Some(found);
                    }
                }
            }
        }
        None
    }

    pub(crate) fn extract_spec_init(&self, spec_id: Nid) -> Option<Nid> {
        let body = self.unwrap_body(self.sema.op_def(spec_id).body);
        if let Data::OpAppl(appl) = &self.sema.node(body).data {
            let name = self.op_name(appl.operator).unwrap_or("");
            if matches!(name, "$ConjList" | "\\land") {
                return appl.operands.first().copied();
            }
        }
        None
    }
}

fn collect_ops(
    sema: &mut Sema,
    mod_id: Nid,
    seen: &mut BTreeSet<Nid>,
    out: &mut BTreeMap<String, Nid>,
) {
    if mod_id.is_null() || !seen.insert(mod_id) {
        return;
    }
    if matches!(&sema.node(mod_id).data, Data::Module(m) if m.is_standard) {
        return;
    }
    for oid in sema.module_op_defs(mod_id) {
        let name = sema.name(oid).to_string();
        out.entry(name).or_insert(oid);
    }
    let extendees = match &sema.node(mod_id).data {
        Data::Module(m) => m.extendees.clone(),
        _ => Vec::new(),
    };
    for ext in extendees {
        collect_ops(sema, ext, seen, out);
    }
}
