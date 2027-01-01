use std::collections::{BTreeMap, BTreeSet};

use crate::ast::{
    OP_BC, OP_CL, OP_PRIME, OP_SA, OP_TUP, OP_UC, USER_DEFINED_OP_KIND, VARIABLE_LEVEL,
};
use crate::graph::{Data, Nid};
use crate::sema::Sema;
use tla_syntax::config::ModelConfig;

pub(crate) const MAX_DEPTH: usize = 64;

#[derive(Default, Clone, Copy)]
pub(crate) struct VarRefs {
    pub(crate) unprimed: bool,
    pub(crate) primed: bool,
}

impl VarRefs {
    pub(crate) fn any(self) -> bool {
        self.unprimed || self.primed
    }

    fn merge(&mut self, other: Self) {
        self.unprimed |= other.unprimed;
        self.primed |= other.primed;
    }
}

pub(crate) struct Env<'a> {
    pub(crate) sema: &'a Sema,
    pub(crate) vars_by_name: BTreeMap<String, Nid>,
    pub(crate) consts_by_name: BTreeMap<String, Nid>,
    pub(crate) ops_by_name: BTreeMap<String, Nid>,
}

pub(crate) fn resolve_init_next(
    env: &Env<'_>,
    config: Option<&ModelConfig>,
) -> (Option<Nid>, Option<Nid>) {
    let mut init = None;
    let mut next = None;
    if let Some(cfg) = config {
        if !cfg.init.is_empty() {
            init = env.ops_by_name.get(&cfg.init).copied();
        }
        if !cfg.next.is_empty() {
            next = env.ops_by_name.get(&cfg.next).copied();
        }
        if (init.is_none() || next.is_none()) && !cfg.spec.is_empty() {
            if let Some(&spec_id) = env.ops_by_name.get(&cfg.spec) {
                let body = env.sema.op_def(spec_id).body;
                let mut conjs = Vec::new();
                collect_raw_conjuncts(env.sema, body, &mut conjs, 0);
                for conj in conjs {
                    let unwrapped = unwrap_node(env.sema, conj);
                    if next.is_none() {
                        next = find_square_act_action(env.sema, unwrapped, 0);
                    }
                    if init.is_none()
                        && env.sema.node(conj).lvl.level <= VARIABLE_LEVEL
                        && find_square_act_action(env.sema, unwrapped, 0).is_none()
                    {
                        init = Some(conj);
                    }
                }
            }
        }
    } else {
        init = env.ops_by_name.get("Init").copied();
        next = env.ops_by_name.get("Next").copied();
    }
    (init, next)
}

pub(crate) fn is_total_init_assign(env: &Env<'_>, node: Nid, h_id: Nid) -> bool {
    let node = unwrap_node(env.sema, node);
    let Data::OpAppl(appl) = &env.sema.node(node).data else {
        return false;
    };
    if op_name(env.sema, appl.operator) != Some("=") || appl.operands.len() != 2 {
        return false;
    }
    let lhs = unwrap_node(env.sema, appl.operands[0]);
    let rhs = unwrap_node(env.sema, appl.operands[1]);
    let expr = if is_var_node(env.sema, lhs, h_id) {
        rhs
    } else if is_var_node(env.sema, rhs, h_id) {
        lhs
    } else {
        return false;
    };
    let mut active = BTreeSet::new();
    let refs = scan_refs(env, expr, h_id, false, &mut active, 0);
    !refs.any() && !contains_choose(env.sema, expr, 0)
}

pub(crate) fn is_total_next_update(env: &Env<'_>, node: Nid, h_id: Nid) -> bool {
    let node = unwrap_node(env.sema, node);
    let Data::OpAppl(appl) = &env.sema.node(node).data else {
        return false;
    };
    let name = op_name(env.sema, appl.operator).unwrap_or("");
    if name == "UNCHANGED" && appl.operands.len() == 1 {
        let arg = unwrap_node(env.sema, appl.operands[0]);
        if is_var_node(env.sema, arg, h_id) {
            return true;
        }
        if let Data::OpAppl(tup) = &env.sema.node(arg).data {
            if op_name(env.sema, tup.operator) == Some(OP_TUP) {
                let mut found = false;
                for &elem in &tup.operands {
                    let e = unwrap_node(env.sema, elem);
                    if is_var_node(env.sema, e, h_id) {
                        found = true;
                    } else {
                        let mut active = BTreeSet::new();
                        if scan_refs(env, e, h_id, false, &mut active, 0).any() {
                            return false;
                        }
                    }
                }
                return found;
            }
        }
        return false;
    }
    if name == "=" && appl.operands.len() == 2 {
        let lhs = unwrap_node(env.sema, appl.operands[0]);
        let rhs = unwrap_node(env.sema, appl.operands[1]);
        let expr = if is_primed_var(env.sema, lhs, h_id) {
            rhs
        } else if is_primed_var(env.sema, rhs, h_id) {
            lhs
        } else {
            return false;
        };
        let mut active = BTreeSet::new();
        let refs = scan_refs(env, expr, h_id, false, &mut active, 0);
        return !refs.primed && !contains_choose(env.sema, expr, 0);
    }
    false
}

fn is_var_node(sema: &Sema, node: Nid, target: Nid) -> bool {
    let node = unwrap_node(sema, node);
    if node == target {
        return true;
    }
    if let Data::OpAppl(appl) = &sema.node(node).data {
        return appl.operands.is_empty() && appl.ranges.is_empty() && appl.operator == target;
    }
    false
}

fn is_primed_var(sema: &Sema, node: Nid, target: Nid) -> bool {
    let node = unwrap_node(sema, node);
    if let Data::OpAppl(appl) = &sema.node(node).data {
        if op_name(sema, appl.operator) == Some(OP_PRIME) && appl.operands.len() == 1 {
            return is_var_node(sema, appl.operands[0], target);
        }
    }
    false
}

fn contains_choose(sema: &Sema, node: Nid, depth: usize) -> bool {
    if node.is_null() || depth > MAX_DEPTH {
        return false;
    }
    match &sema.node(node).data {
        Data::OpAppl(appl) => {
            let name = op_name(sema, appl.operator).unwrap_or("");
            if matches!(name, OP_BC | OP_UC) {
                return true;
            }
            appl.ranges
                .iter()
                .chain(appl.operands.iter())
                .any(|&child| contains_choose(sema, child, depth + 1))
        }
        Data::LetIn(li) => {
            li.op_defs
                .iter()
                .any(|&d| contains_choose(sema, d, depth + 1))
                || contains_choose(sema, li.body, depth + 1)
        }
        Data::Label(lb) => contains_choose(sema, lb.body, depth + 1),
        Data::SubstIn(si) | Data::ApSubstIn(si) => contains_choose(sema, si.body, depth + 1),
        Data::OpDef(def) => !def.body.is_null() && contains_choose(sema, def.body, depth + 1),
        _ => false,
    }
}

pub(crate) fn scan_refs(
    env: &Env<'_>,
    node: Nid,
    h_id: Nid,
    in_prime: bool,
    active: &mut BTreeSet<Nid>,
    depth: usize,
) -> VarRefs {
    let mut refs = VarRefs::default();
    if node.is_null() || depth > MAX_DEPTH {
        return refs;
    }
    if node == h_id {
        if in_prime {
            refs.primed = true;
        } else {
            refs.unprimed = true;
        }
        return refs;
    }
    match &env.sema.node(node).data {
        Data::LetIn(li) => {
            for &def in &li.op_defs {
                if let Data::OpDef(od) = &env.sema.node(def).data {
                    if !od.body.is_null() && active.insert(def) {
                        refs.merge(scan_refs(env, od.body, h_id, in_prime, active, depth + 1));
                        active.remove(&def);
                    }
                }
            }
            refs.merge(scan_refs(env, li.body, h_id, in_prime, active, depth + 1));
        }
        Data::Label(lb) => {
            refs.merge(scan_refs(env, lb.body, h_id, in_prime, active, depth + 1));
        }
        Data::SubstIn(si) | Data::ApSubstIn(si) => {
            for s in &si.substs {
                refs.merge(scan_refs(env, s.expr, h_id, in_prime, active, depth + 1));
            }
            refs.merge(scan_refs(env, si.body, h_id, in_prime, active, depth + 1));
        }
        Data::OpArg(arg) => {
            refs.merge(scan_refs(env, arg.op, h_id, in_prime, active, depth + 1));
        }
        Data::OpDef(def) => {
            if !is_std_def(env.sema, node) && !def.body.is_null() && active.insert(node) {
                refs.merge(scan_refs(env, def.body, h_id, in_prime, active, depth + 1));
                active.remove(&node);
            }
        }
        Data::OpAppl(appl) => {
            let name = op_name(env.sema, appl.operator).unwrap_or("");
            let next_prime = in_prime || name == OP_PRIME || name == "UNCHANGED";
            if !is_std_def(env.sema, appl.operator) {
                refs.merge(scan_refs(
                    env,
                    appl.operator,
                    h_id,
                    in_prime,
                    active,
                    depth + 1,
                ));
            }
            for &r in &appl.ranges {
                refs.merge(scan_refs(env, r, h_id, in_prime, active, depth + 1));
            }
            for &operand in &appl.operands {
                refs.merge(scan_refs(env, operand, h_id, next_prime, active, depth + 1));
            }
        }
        _ => {}
    }
    refs
}

fn collect_raw_conjuncts(sema: &Sema, node: Nid, out: &mut Vec<Nid>, depth: usize) {
    if node.is_null() || depth > MAX_DEPTH {
        return;
    }
    if let Data::OpAppl(appl) = &sema.node(node).data {
        let name = op_name(sema, appl.operator).unwrap_or("");
        if matches!(name, "\\land" | OP_CL) {
            for &op in &appl.operands {
                collect_raw_conjuncts(sema, op, out, depth + 1);
            }
            return;
        }
    }
    out.push(node);
}

pub(crate) fn collect_conjuncts(env: &Env<'_>, node: Nid, out: &mut Vec<Nid>, depth: usize) {
    if node.is_null() || depth > MAX_DEPTH {
        return;
    }
    let cur = unwrap_node(env.sema, node);
    if let Data::OpAppl(appl) = &env.sema.node(cur).data {
        let name = op_name(env.sema, appl.operator).unwrap_or("");
        if matches!(name, "\\land" | OP_CL) {
            for &op in &appl.operands {
                collect_conjuncts(env, op, out, depth + 1);
            }
            return;
        }
    }
    out.push(cur);
}

fn find_square_act_action(sema: &Sema, node: Nid, depth: usize) -> Option<Nid> {
    if node.is_null() || depth > 16 {
        return None;
    }
    let cur = unwrap_node(sema, node);
    if let Data::OpAppl(appl) = &sema.node(cur).data {
        let name = op_name(sema, appl.operator).unwrap_or("");
        if name == OP_SA {
            return appl.operands.first().copied();
        }
        if name == "[]" {
            if let Some(&inner) = appl.operands.first() {
                return find_square_act_action(sema, inner, depth + 1);
            }
        }
    }
    None
}

pub(crate) fn unwrap_node(sema: &Sema, mut node: Nid) -> Nid {
    for _ in 0..32 {
        if node.is_null() {
            break;
        }
        match &sema.node(node).data {
            Data::Label(lb) => node = lb.body,
            Data::SubstIn(si) | Data::ApSubstIn(si) => node = si.body,
            Data::LetIn(li) => node = li.body,
            Data::OpAppl(appl)
                if appl.operands.is_empty()
                    && appl.ranges.is_empty()
                    && sema.kind(appl.operator) == USER_DEFINED_OP_KIND =>
            {
                let def = sema.op_def(appl.operator);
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

pub(crate) fn unwrap_def_step(
    sema: &Sema,
    mut node: Nid,
    active: &mut BTreeSet<Nid>,
    added: &mut Vec<Nid>,
) -> Nid {
    for _ in 0..32 {
        if node.is_null() {
            break;
        }
        match &sema.node(node).data {
            Data::Label(lb) => node = lb.body,
            Data::SubstIn(si) | Data::ApSubstIn(si) => node = si.body,
            Data::LetIn(li) => node = li.body,
            Data::OpDef(def) => {
                if def.body.is_null() || !active.insert(node) {
                    return Nid::NULL;
                }
                added.push(node);
                node = def.body;
            }
            Data::OpAppl(appl)
                if appl.operands.is_empty()
                    && appl.ranges.is_empty()
                    && sema.kind(appl.operator) == USER_DEFINED_OP_KIND =>
            {
                let op_id = appl.operator;
                let def = sema.op_def(op_id);
                if def.body.is_null() || !active.insert(op_id) {
                    return Nid::NULL;
                }
                added.push(op_id);
                node = def.body;
            }
            _ => break,
        }
    }
    node
}

pub(crate) fn op_name(sema: &Sema, id: Nid) -> Option<&str> {
    if id.is_null() {
        return None;
    }
    match &sema.node(id).data {
        Data::OpDef(def) => Some(&def.sym.name),
        _ => None,
    }
}

pub(crate) fn is_std_def(sema: &Sema, id: Nid) -> bool {
    match &sema.node(id).data {
        Data::OpDef(def) => {
            let m = def.sym.originally_defined_in;
            !m.is_null() && matches!(&sema.node(m).data, Data::Module(md) if md.is_standard)
        }
        _ => false,
    }
}

pub(crate) fn collect_ops(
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
