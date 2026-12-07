use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use tla_eval::context::Context;
use tla_eval::lock::lock;
use tla_eval::obj::Obj;
use tla_eval::opcode::{
    op_code, OPCODE_BE, OPCODE_DL, OPCODE_ENABLED, OPCODE_LOR, OPCODE_PRIME, OPCODE_SA, OPCODE_UE,
    OPCODE_UNCHANGED,
};
use tla_eval::tool::Tool;
use tla_sema::ast::{ACTION_LEVEL, USER_DEFINED_OP_KIND};
use tla_sema::graph::{Data, Nid};
use tla_sema::sema::Sema;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActionDep {
    pub name: String,
    pub reads: Vec<String>,
    pub writes: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SanyDeps {
    pub actions: Vec<ActionDep>,
    pub independent_pairs: Vec<(String, String)>,
}

#[derive(Clone, Default)]
struct SubstEnv(Option<Rc<SubstFrame>>);

struct SubstFrame {
    bindings: BTreeMap<Nid, (Nid, SubstEnv)>,
    parent: SubstEnv,
}

impl SubstEnv {
    fn extend(&self, bindings: BTreeMap<Nid, (Nid, SubstEnv)>) -> Self {
        if bindings.is_empty() {
            return self.clone();
        }
        Self(Some(Rc::new(SubstFrame {
            bindings,
            parent: self.clone(),
        })))
    }

    fn get(&self, key: Nid) -> Option<(Nid, SubstEnv)> {
        let mut cur = &self.0;
        while let Some(frame) = cur {
            if let Some(found) = frame.bindings.get(&key) {
                return Some(found.clone());
            }
            cur = &frame.parent.0;
        }
        None
    }

    fn is_empty(&self) -> bool {
        self.0.is_none()
    }
}

#[derive(Clone, Copy)]
struct WalkMode<'a> {
    con: Option<&'a Context>,
    in_prime: bool,
    suppress_writes: bool,
}

impl WalkMode<'_> {
    fn primed(self) -> Self {
        Self {
            in_prime: true,
            ..self
        }
    }

    fn enabled(self) -> Self {
        Self {
            suppress_writes: true,
            ..self
        }
    }
}

#[derive(Default)]
struct VarAcc {
    reads: BTreeSet<Nid>,
    writes: BTreeSet<Nid>,
}

impl VarAcc {
    fn record(&mut self, var: Nid, mode: WalkMode<'_>) {
        if mode.in_prime {
            if !mode.suppress_writes {
                self.writes.insert(var);
            }
        } else {
            self.reads.insert(var);
        }
    }

    fn merge(&mut self, other: &Self) {
        self.reads.extend(other.reads.iter().copied());
        self.writes.extend(other.writes.iter().copied());
    }
}

struct Analyzer<'a> {
    sema: &'a Sema,
    tool: Option<&'a Tool>,
    vars: BTreeMap<Nid, String>,
    active_defs: Vec<Nid>,
    memo: BTreeMap<(Nid, bool, bool), VarAcc>,
}

impl<'a> Analyzer<'a> {
    fn new(sema: &'a Sema, tool: Option<&'a Tool>, var_ids: &[Nid]) -> Self {
        let mut vars = BTreeMap::new();
        for &vid in var_ids {
            vars.insert(vid, sema.name(vid).to_string());
        }
        Self {
            sema,
            tool,
            vars,
            active_defs: Vec::new(),
            memo: BTreeMap::new(),
        }
    }

    fn walk_slice(&mut self, nodes: &[Nid], env: &SubstEnv, mode: WalkMode<'_>, acc: &mut VarAcc) {
        for &n in nodes {
            self.walk(n, env, mode, acc);
        }
    }

    fn walk(&mut self, node: Nid, env: &SubstEnv, mode: WalkMode<'_>, acc: &mut VarAcc) {
        if node.is_null() {
            return;
        }
        if let Some((target, target_env)) = env.get(node) {
            self.walk(target, &target_env, mode, acc);
            return;
        }
        if self.vars.contains_key(&node) {
            acc.record(node, mode);
            return;
        }
        match self.sema.node(node).data.clone() {
            Data::LetIn(let_in) => self.walk(let_in.body, env, mode, acc),
            Data::Label(label) => self.walk(label.body, env, mode, acc),
            Data::OpArg(arg) => self.walk(arg.op, env, mode, acc),
            Data::At {
                except_ref,
                except_component_ref,
            } => {
                self.walk(except_ref, env, mode, acc);
                self.walk(except_component_ref, env, mode, acc);
            }
            Data::SubstIn(subst_in) | Data::ApSubstIn(subst_in) => {
                let mut map = BTreeMap::new();
                for s in &subst_in.substs {
                    map.insert(s.op, (s.expr, env.clone()));
                }
                self.walk(subst_in.body, &env.extend(map), mode, acc);
            }
            Data::OpDef(_) => self.walk_op_def(node, &[], env, mode, acc),
            Data::OpAppl(appl) => {
                self.walk_appl(appl.operator, &appl.ranges, &appl.operands, env, mode, acc);
            }
            _ => {}
        }
    }

    fn walk_appl(
        &mut self,
        mut op: Nid,
        ranges: &[Nid],
        operands: &[Nid],
        env: &SubstEnv,
        mode: WalkMode<'_>,
        acc: &mut VarAcc,
    ) {
        if let Some((mapped, mapped_env)) = env.get(op) {
            self.walk_slice(ranges, env, mode, acc);
            self.walk_slice(operands, env, mode, acc);
            self.walk(mapped, &mapped_env, mode, acc);
            return;
        }
        if let (Some(tool), Some(ctx)) = (self.tool, mode.con) {
            match tool.lookup(op, ctx, false) {
                Obj::Node(resolved) => op = resolved,
                Obj::Value(_) => {
                    self.walk_slice(ranges, env, mode, acc);
                    self.walk_slice(operands, env, mode, acc);
                    return;
                }
            }
        }
        if self.vars.contains_key(&op) {
            acc.record(op, mode);
            self.walk_slice(operands, env, mode, acc);
            return;
        }
        let code = match &self.sema.node(op).data {
            Data::OpDef(def) => op_code(&def.sym.name),
            _ => 0,
        };
        match code {
            OPCODE_UNCHANGED => return,
            OPCODE_PRIME => {
                let pmode = mode.primed();
                self.walk_slice(ranges, env, pmode, acc);
                self.walk_slice(operands, env, pmode, acc);
                return;
            }
            OPCODE_ENABLED => {
                let emode = mode.enabled();
                self.walk_slice(ranges, env, emode, acc);
                self.walk_slice(operands, env, emode, acc);
                return;
            }
            OPCODE_SA => {
                if let Some(&act) = operands.first() {
                    self.walk(act, env, mode, acc);
                }
                return;
            }
            _ => {}
        }
        self.walk_slice(ranges, env, mode, acc);
        if matches!(self.sema.node(op).data, Data::OpDef(_)) {
            self.walk_op_def(op, operands, env, mode, acc);
        } else {
            self.walk_slice(operands, env, mode, acc);
        }
    }

    fn walk_op_def(
        &mut self,
        def_nid: Nid,
        operands: &[Nid],
        env: &SubstEnv,
        mode: WalkMode<'_>,
        acc: &mut VarAcc,
    ) {
        let (body, params, orig_mod) = match &self.sema.node(def_nid).data {
            Data::OpDef(def) => (
                def.body,
                def.params.clone().unwrap_or_default(),
                def.sym.originally_defined_in,
            ),
            _ => return,
        };
        let is_std = !orig_mod.is_null()
            && matches!(&self.sema.node(orig_mod).data, Data::Module(m) if m.is_standard);
        if body.is_null() || is_std || self.active_defs.contains(&def_nid) {
            self.walk_slice(operands, env, mode, acc);
            return;
        }
        let key = (def_nid, mode.in_prime, mode.suppress_writes);
        let cacheable =
            params.is_empty() && operands.is_empty() && env.is_empty() && mode.con.is_none();
        if cacheable {
            if let Some(cached) = self.memo.get(&key) {
                acc.merge(cached);
                return;
            }
        }
        let mut bindings = BTreeMap::new();
        for (idx, &param) in params.iter().enumerate() {
            if let Some(&arg) = operands.get(idx) {
                bindings.insert(param, (arg, env.clone()));
            }
        }
        let callee_env = env.extend(bindings);
        self.active_defs.push(def_nid);
        if cacheable {
            let mut sub = VarAcc::default();
            self.walk(body, &callee_env, mode, &mut sub);
            self.active_defs.pop();
            acc.merge(&sub);
            self.memo.insert(key, sub);
        } else {
            self.walk(body, &callee_env, mode, acc);
            self.active_defs.pop();
        }
    }
}

pub fn analyze_tool(tool: &Tool) -> SanyDeps {
    let (var_ids, actions) = {
        let guard = lock(&tool.spec);
        (guard.variables.clone(), guard.actions.clone())
    };
    let mut analyzer = Analyzer::new(&tool.sema, Some(tool), &var_ids);
    let unnamed_total = actions.iter().filter(|a| a.op_def.is_none()).count();
    let mut unnamed_idx = 0usize;
    let mut order: Vec<String> = Vec::new();
    let mut grouped: BTreeMap<String, VarAcc> = BTreeMap::new();

    for action in &actions {
        let raw_name = tla_intern::text_of(action.name)
            .map_or_else(|| "UnnamedAction".to_string(), |s| s.to_string());
        let label = if action.op_def.is_none() && unnamed_total > 1 {
            unnamed_idx += 1;
            format!("{raw_name}#{unnamed_idx}")
        } else {
            raw_name
        };
        let mut env = SubstEnv::default();
        for &sn in &action.substs {
            if let Data::SubstIn(s) | Data::ApSubstIn(s) = &tool.sema.node(sn).data {
                let mut map = BTreeMap::new();
                for sub in &s.substs {
                    map.insert(sub.op, (sub.expr, env.clone()));
                }
                env = env.extend(map);
            }
        }
        let mode = WalkMode {
            con: Some(&action.con),
            in_prime: false,
            suppress_writes: false,
        };
        let mut acc = VarAcc::default();
        analyzer.walk(action.pred, &env, mode, &mut acc);
        if !grouped.contains_key(&label) {
            order.push(label.clone());
        }
        grouped.entry(label).or_default().merge(&acc);
    }
    finalize_deps(&analyzer.vars, order, grouped)
}

pub fn analyze_module(sema: &Sema, var_ids: &[Nid], op_defs: &[Nid]) -> SanyDeps {
    let mut analyzer = Analyzer::new(sema, Option::None, var_ids);
    let next_def = op_defs.iter().copied().find(|&oid| {
        sema.kind(oid) == USER_DEFINED_OP_KIND
            && &*sema.name(oid) == "Next"
            && sema.arity(oid) == 0
            && sema.node(oid).lvl.level == ACTION_LEVEL
    });

    let mut targets: Vec<(String, Nid)> = Vec::new();
    if let Some(next_id) = next_def {
        collect_module_disjuncts(sema, sema.op_def(next_id).body, Option::None, &mut targets);
        if targets.iter().filter(|(n, _)| n == "Next").count() > 1 {
            let mut idx = 0usize;
            for (name, _) in &mut targets {
                if name == "Next" {
                    idx += 1;
                    *name = format!("Next#{idx}");
                }
            }
        }
    } else {
        for &oid in op_defs {
            if sema.kind(oid) == USER_DEFINED_OP_KIND
                && !sema.is_local(oid)
                && sema.node(oid).lvl.level == ACTION_LEVEL
            {
                targets.push((sema.name(oid).to_string(), sema.op_def(oid).body));
            }
        }
    }

    let mut order = Vec::new();
    let mut grouped: BTreeMap<String, VarAcc> = BTreeMap::new();
    let empty_env = SubstEnv::default();
    let mode = WalkMode {
        con: Option::None,
        in_prime: false,
        suppress_writes: false,
    };
    for (name, expr) in targets {
        let mut acc = VarAcc::default();
        analyzer.walk(expr, &empty_env, mode, &mut acc);
        if !grouped.contains_key(&name) {
            order.push(name.clone());
        }
        grouped.entry(name).or_default().merge(&acc);
    }
    finalize_deps(&analyzer.vars, order, grouped)
}

fn collect_module_disjuncts(
    sema: &Sema,
    node: Nid,
    current_name: Option<String>,
    out: &mut Vec<(String, Nid)>,
) {
    if node.is_null() {
        return;
    }
    let fallback = || current_name.clone().unwrap_or_else(|| "Next".to_string());
    match &sema.node(node).data {
        Data::LetIn(let_in) => collect_module_disjuncts(sema, let_in.body, current_name, out),
        Data::Label(label) => collect_module_disjuncts(sema, label.body, current_name, out),
        Data::OpAppl(appl) => {
            let code = match &sema.node(appl.operator).data {
                Data::OpDef(def) => op_code(&def.sym.name),
                _ => 0,
            };
            match code {
                OPCODE_DL | OPCODE_LOR => {
                    for &arg in &appl.operands {
                        collect_module_disjuncts(sema, arg, current_name.clone(), out);
                    }
                }
                OPCODE_BE | OPCODE_UE => {
                    if let Some(&body) = appl.operands.first() {
                        let const_ranges = appl.ranges.iter().all(|&r| sema.node(r).lvl.level == 0);
                        let mut sub = Vec::new();
                        collect_module_disjuncts(sema, body, current_name.clone(), &mut sub);
                        if const_ranges && !sub.is_empty() && sub.iter().all(|(n, _)| n != "Next") {
                            out.extend(sub);
                        } else if sub.len() == 1 && sub[0].0 != "Next" {
                            out.push((sub[0].0.clone(), node));
                        } else {
                            out.push((fallback(), node));
                        }
                    }
                }
                0 if sema.kind(appl.operator) == USER_DEFINED_OP_KIND => {
                    let op_name = sema.name(appl.operator).to_string();
                    let def = sema.op_def(appl.operator);
                    if appl.operands.is_empty() && !def.body.is_null() {
                        let mut sub = Vec::new();
                        collect_module_disjuncts(sema, def.body, Some(op_name.clone()), &mut sub);
                        if sub.len() > 1 {
                            out.extend(sub);
                        } else {
                            out.push((op_name, node));
                        }
                    } else {
                        out.push((op_name, node));
                    }
                }
                _ => out.push((fallback(), node)),
            }
        }
        _ => out.push((fallback(), node)),
    }
}

fn finalize_deps(
    vars: &BTreeMap<Nid, String>,
    order: Vec<String>,
    mut grouped: BTreeMap<String, VarAcc>,
) -> SanyDeps {
    let mut actions = Vec::with_capacity(order.len());
    let mut raw_sets = Vec::with_capacity(order.len());
    for name in order {
        let acc = grouped.remove(&name).unwrap_or_default();
        let mut reads: Vec<String> = acc
            .reads
            .iter()
            .filter_map(|id| vars.get(id).cloned())
            .collect();
        let mut writes: Vec<String> = acc
            .writes
            .iter()
            .filter_map(|id| vars.get(id).cloned())
            .collect();
        reads.sort();
        reads.dedup();
        writes.sort();
        writes.dedup();
        actions.push(ActionDep {
            name: name.clone(),
            reads,
            writes,
        });
        raw_sets.push((name, acc.reads, acc.writes));
    }

    let mut independent_pairs = Vec::new();
    for i in 0..raw_sets.len() {
        for j in (i + 1)..raw_sets.len() {
            let (name_a, r_a, w_a) = &raw_sets[i];
            let (name_b, r_b, w_b) = &raw_sets[j];
            let a_hits_b = w_a.iter().any(|v| r_b.contains(v) || w_b.contains(v));
            let b_hits_a = w_b.iter().any(|v| r_a.contains(v) || w_a.contains(v));
            if !a_hits_b && !b_hits_a {
                independent_pairs.push((name_a.clone(), name_b.clone()));
            }
        }
    }
    SanyDeps {
        actions,
        independent_pairs,
    }
}
