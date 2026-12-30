use std::collections::{BTreeMap, BTreeSet};

use tla_syntax::config::{ConfigValue, ModelConfig};

use crate::ast::VARIABLE_LEVEL;
use crate::graph::{Data, Nid};
use crate::ontology_lean_ir::{LeanExpr, LeanType};
use crate::sema::Sema;

#[derive(Debug, Clone)]
pub(crate) struct RawRefinementInfo {
    pub(crate) abstract_spec: String,
    pub(crate) alias: Option<String>,
    pub(crate) abs_vars: Vec<(Nid, String)>,
    pub(crate) abs_ops: BTreeMap<String, Nid>,
    pub(crate) subst_pairs: Vec<(String, Nid)>,
}

#[derive(Debug, Clone, Default)]
pub(super) struct TypeEvidence {
    has_int: bool,
    has_bool: bool,
    has_str: bool,
    unsupported: bool,
}

impl TypeEvidence {
    fn mark(&mut self, ty: LeanType) {
        match ty {
            LeanType::Int => self.has_int = true,
            LeanType::Bool => self.has_bool = true,
            LeanType::Str => self.has_str = true,
        }
    }

    fn resolve(&self) -> Option<LeanType> {
        if self.unsupported {
            return None;
        }
        match (self.has_int, self.has_bool, self.has_str) {
            (true, false, false) => Some(LeanType::Int),
            (false, true, false) => Some(LeanType::Bool),
            (false, false, true) => Some(LeanType::Str),
            _ => None,
        }
    }
}

pub(super) fn extract_cfg_consts(
    config: Option<&ModelConfig>,
) -> (BTreeMap<String, LeanExpr>, BTreeMap<String, Vec<LeanExpr>>) {
    let (mut scalars, mut sets) = (BTreeMap::new(), BTreeMap::new());
    let Some(cfg) = config else {
        return (scalars, sets);
    };
    for line in &cfg.constants {
        if line.values.len() != 1 {
            continue;
        }
        match &line.values[0] {
            ConfigValue::Set(items) => {
                let converted: Option<Vec<_>> = items.iter().map(scalar_from_cfg).collect();
                if let Some(list) = converted.filter(|l| !l.is_empty()) {
                    sets.insert(line.name.clone(), list);
                }
            }
            v => {
                if let Some(expr) = scalar_from_cfg(v) {
                    scalars.insert(line.name.clone(), expr);
                }
            }
        }
    }
    (scalars, sets)
}

fn scalar_from_cfg(val: &ConfigValue) -> Option<LeanExpr> {
    match val {
        ConfigValue::Int(v) => Some(LeanExpr::IntLit(*v as i64)),
        ConfigValue::Bool(v) => Some(LeanExpr::BoolLit(*v)),
        ConfigValue::Str(s) | ConfigValue::Model(s) => Some(LeanExpr::StrLit(s.clone())),
        ConfigValue::Set(_) => None,
    }
}

pub(super) fn resolve_spec_init_next(
    sema: &Sema,
    ops_by_name: &BTreeMap<String, Nid>,
    config: Option<&ModelConfig>,
) -> (Vec<Nid>, Option<Nid>) {
    let mut inits = Vec::new();
    let mut next = None;
    let Some(cfg) = config else {
        if let Some(&id) = ops_by_name.get("Init") {
            inits.push(id);
        }
        return (inits, ops_by_name.get("Next").copied());
    };
    if !cfg.init.is_empty() {
        if let Some(&id) = ops_by_name.get(&cfg.init) {
            inits.push(id);
        }
    }
    if !cfg.next.is_empty() {
        next = ops_by_name.get(&cfg.next).copied();
    }
    if (inits.is_empty() || next.is_none()) && !cfg.spec.is_empty() {
        if let Some(&spec_id) = ops_by_name.get(&cfg.spec) {
            let (mut s_inits, mut s_next, mut seen) = (Vec::new(), None, BTreeSet::new());
            decompose_spec(sema, spec_id, &mut s_inits, &mut s_next, &mut seen, 0);
            if inits.is_empty() {
                inits = s_inits;
            }
            if next.is_none() {
                next = s_next;
            }
        }
    }
    (inits, next)
}

fn decompose_spec(
    sema: &Sema,
    node: Nid,
    inits: &mut Vec<Nid>,
    next: &mut Option<Nid>,
    visited: &mut BTreeSet<Nid>,
    depth: usize,
) {
    if node.is_null() || depth > 32 || !visited.insert(node) {
        return;
    }
    match &sema.node(node).data {
        Data::Label(lb) => decompose_spec(sema, lb.body, inits, next, visited, depth + 1),
        Data::LetIn(li) => decompose_spec(sema, li.body, inits, next, visited, depth + 1),
        Data::SubstIn(si) | Data::ApSubstIn(si) => {
            decompose_spec(sema, si.body, inits, next, visited, depth + 1)
        }
        Data::OpDef(def) if def.params.as_ref().is_none_or(Vec::is_empty) => {
            decompose_spec(sema, def.body, inits, next, visited, depth + 1)
        }
        Data::OpAppl(appl) => match sema.name(appl.operator).as_ref() {
            "$ConjList" | "\\land" | "$Nop" => {
                for &arg in &appl.operands {
                    decompose_spec(sema, arg, inits, next, visited, depth + 1);
                }
            }
            "[]" if appl.operands.len() == 1 => {
                if let Data::OpAppl(sa) = &sema.node(appl.operands[0]).data {
                    if sema.name(sa.operator).as_ref() == "$SquareAct"
                        && sa.operands.len() == 2
                        && next.is_none()
                    {
                        *next = Some(sa.operands[0]);
                    }
                }
            }
            "$WF" | "$SF" | "<>" | "~>" | "-+->" | "$TemporalForall" | "$TemporalExists" => {}
            _ => {
                let is_zero_user = appl.operands.is_empty()
                    && matches!(&sema.node(appl.operator).data, Data::OpDef(d) if !d.body.is_null());
                if sema.node(node).lvl.level <= VARIABLE_LEVEL {
                    inits.push(node);
                } else if is_zero_user {
                    decompose_spec(sema, appl.operator, inits, next, visited, depth + 1);
                }
            }
        },
        _ => {
            if sema.node(node).lvl.level <= VARIABLE_LEVEL {
                inits.push(node);
            }
        }
    }
}

pub(super) struct TypeInferer<'a> {
    sema: &'a Sema,
    var_names: &'a BTreeMap<Nid, String>,
    const_names: &'a BTreeMap<Nid, String>,
    cfg_sets: &'a BTreeMap<String, Vec<LeanExpr>>,
    var_ev: BTreeMap<String, TypeEvidence>,
    const_ev: BTreeMap<String, TypeEvidence>,
    bound_types: BTreeMap<Nid, LeanType>,
}

impl<'a> TypeInferer<'a> {
    pub(super) fn new(
        sema: &'a Sema,
        var_names: &'a BTreeMap<Nid, String>,
        const_names: &'a BTreeMap<Nid, String>,
        cfg_scalars: &BTreeMap<String, LeanExpr>,
        cfg_sets: &'a BTreeMap<String, Vec<LeanExpr>>,
    ) -> Self {
        let var_ev = var_names
            .values()
            .map(|n| (n.clone(), TypeEvidence::default()))
            .collect();
        let const_ev = const_names
            .values()
            .map(|n| {
                let mut ev = TypeEvidence::default();
                if let Some(ty) = cfg_scalars.get(n).and_then(LeanExpr::infer_type) {
                    ev.mark(ty);
                }
                (n.clone(), ev)
            })
            .collect();
        Self {
            sema,
            var_names,
            const_names,
            cfg_sets,
            var_ev,
            const_ev,
            bound_types: BTreeMap::new(),
        }
    }

    pub(super) fn run(&mut self, roots: &[Nid]) {
        for _ in 0..4 {
            let mut active = BTreeSet::new();
            for &root in roots {
                self.infer(root, None, &mut active, 0);
            }
        }
    }

    pub(super) fn finish(
        self,
    ) -> (
        BTreeMap<String, LeanType>,
        BTreeSet<String>,
        BTreeMap<String, LeanType>,
    ) {
        let mut var_types = BTreeMap::new();
        let mut untranslatable = BTreeSet::new();
        for (name, ev) in self.var_ev {
            if let Some(ty) = ev.resolve() {
                var_types.insert(name, ty);
            } else {
                untranslatable.insert(name);
            }
        }
        let const_types = self
            .const_ev
            .into_iter()
            .filter_map(|(k, ev)| ev.resolve().map(|t| (k, t)))
            .collect();
        (var_types, untranslatable, const_types)
    }

    fn mark_symbol(&mut self, node: Nid, ty: Option<LeanType>, unsupported: bool) {
        let target = if let Some(name) = self.var_names.get(&node) {
            self.var_ev.get_mut(name)
        } else if let Some(name) = self.const_names.get(&node) {
            self.const_ev.get_mut(name)
        } else {
            None
        };
        if let Some(ev) = target {
            if unsupported {
                ev.unsupported = true;
            } else if let Some(t) = ty {
                ev.mark(t);
            }
        }
    }

    fn unwrap_prime(&self, node: Nid) -> Nid {
        let mut cur = node;
        for _ in 0..4 {
            match &self.sema.node(cur).data {
                Data::OpAppl(a)
                    if self.sema.name(a.operator).as_ref() == "'" && a.operands.len() == 1 =>
                {
                    cur = a.operands[0];
                }
                Data::OpAppl(a)
                    if a.operands.is_empty()
                        && (self.var_names.contains_key(&a.operator)
                            || self.const_names.contains_key(&a.operator)) =>
                {
                    return a.operator;
                }
                _ => return cur,
            }
        }
        cur
    }

    fn infer(
        &mut self,
        node: Nid,
        hint: Option<LeanType>,
        active: &mut BTreeSet<Nid>,
        depth: usize,
    ) -> Option<LeanType> {
        if node.is_null() || depth > 32 {
            return None;
        }
        if let Some(t) = hint {
            self.mark_symbol(self.unwrap_prime(node), Some(t), false);
        }
        if let Some(t) = self.bound_types.get(&node).copied() {
            return Some(t);
        }
        if let Some(name) = self.var_names.get(&node) {
            return self.var_ev.get(name).and_then(TypeEvidence::resolve);
        }
        if let Some(name) = self.const_names.get(&node) {
            return if self.cfg_sets.contains_key(name) {
                None
            } else {
                self.const_ev.get(name).and_then(TypeEvidence::resolve)
            };
        }
        match &self.sema.node(node).data {
            Data::Numeral(_) => Some(LeanType::Int),
            Data::Str { .. } => Some(LeanType::Str),
            Data::Label(lb) => self.infer(lb.body, hint, active, depth + 1),
            Data::LetIn(li) => self.infer(li.body, hint, active, depth + 1),
            Data::SubstIn(si) | Data::ApSubstIn(si) => self.infer(si.body, hint, active, depth + 1),
            Data::OpDef(def) => {
                if def.body.is_null()
                    || def.in_recursive
                    || def.params.as_ref().is_some_and(|p| !p.is_empty())
                    || !active.insert(node)
                {
                    return None;
                }
                let res = self.infer(def.body, hint, active, depth + 1);
                active.remove(&node);
                res
            }
            Data::OpAppl(appl) => self.infer_appl(appl, hint, active, depth),
            _ => None,
        }
    }

    fn infer_appl(
        &mut self,
        appl: &crate::graph::OpAppl,
        hint: Option<LeanType>,
        active: &mut BTreeSet<Nid>,
        depth: usize,
    ) -> Option<LeanType> {
        let args = &appl.operands;
        match self.sema.name(appl.operator).as_ref() {
            "TRUE" | "FALSE" | "UNCHANGED" => Some(LeanType::Bool),
            "'" | "$Nop" if args.len() == 1 => self.infer(args[0], hint, active, depth + 1),
            "\\lnot" | "\\neg" if args.len() == 1 => {
                self.infer(args[0], Some(LeanType::Bool), active, depth + 1);
                Some(LeanType::Bool)
            }
            "$ConjList" | "$DisjList" | "\\land" | "\\lor" | "=>" | "\\equiv" => {
                for &arg in args {
                    self.infer(arg, Some(LeanType::Bool), active, depth + 1);
                }
                Some(LeanType::Bool)
            }
            "-." if args.len() == 1 => {
                self.infer(args[0], Some(LeanType::Int), active, depth + 1);
                Some(LeanType::Int)
            }
            "+" | "-" | "*" | "\\div" | "%" if args.len() == 2 => {
                self.infer(args[0], Some(LeanType::Int), active, depth + 1);
                self.infer(args[1], Some(LeanType::Int), active, depth + 1);
                Some(LeanType::Int)
            }
            "<" | ">" | "\\leq" | "\\geq" if args.len() == 2 => {
                self.infer(args[0], Some(LeanType::Int), active, depth + 1);
                self.infer(args[1], Some(LeanType::Int), active, depth + 1);
                Some(LeanType::Bool)
            }
            "=" | "/=" if args.len() == 2 => {
                let lt = self.infer(args[0], None, active, depth + 1);
                let rt = self.infer(args[1], None, active, depth + 1);
                if self.is_compound(args[1]) {
                    self.mark_symbol(self.unwrap_prime(args[0]), None, true);
                } else if self.is_compound(args[0]) {
                    self.mark_symbol(self.unwrap_prime(args[1]), None, true);
                } else {
                    if let Some(t) = lt {
                        self.infer(args[1], Some(t), active, depth + 1);
                    }
                    if let Some(t) = rt {
                        self.infer(args[0], Some(t), active, depth + 1);
                    }
                }
                Some(LeanType::Bool)
            }
            "\\in" | "\\notin" if args.len() == 2 => {
                if let Some(et) = self.set_elem_type(args[1], active, depth + 1) {
                    self.infer(args[0], Some(et), active, depth + 1);
                } else {
                    self.mark_symbol(self.unwrap_prime(args[0]), None, true);
                }
                Some(LeanType::Bool)
            }
            "$IfThenElse" if args.len() == 3 => {
                self.infer(args[0], Some(LeanType::Bool), active, depth + 1);
                let tt = self.infer(args[1], hint, active, depth + 1);
                let et = self.infer(args[2], hint.or(tt), active, depth + 1);
                hint.or(tt).or(et)
            }
            "$Case" => {
                let mut res = hint;
                for &pair in args {
                    if let Data::OpAppl(pa) = &self.sema.node(pair).data {
                        if pa.operands.len() == 2 {
                            if !pa.operands[0].is_null() {
                                self.infer(pa.operands[0], Some(LeanType::Bool), active, depth + 1);
                            }
                            res = self.infer(pa.operands[1], res, active, depth + 1).or(res);
                        }
                    }
                }
                res
            }
            "$BoundedForall" | "$BoundedExists" if args.len() == 1 => {
                if let Some(groups) = &appl.bounded_bound_symbols {
                    for (group, &rng) in groups.iter().zip(appl.ranges.iter()) {
                        if let Some(et) = self.set_elem_type(rng, active, depth + 1) {
                            for &sym in group {
                                self.bound_types.insert(sym, et);
                            }
                        }
                    }
                }
                self.infer(args[0], Some(LeanType::Bool), active, depth + 1);
                Some(LeanType::Bool)
            }
            "$UnboundedForall" | "$UnboundedExists" if args.len() == 1 => {
                self.infer(args[0], Some(LeanType::Bool), active, depth + 1);
                Some(LeanType::Bool)
            }
            _ => {
                if args.is_empty() && appl.ranges.is_empty() {
                    self.infer(appl.operator, hint, active, depth + 1)
                } else {
                    None
                }
            }
        }
    }

    fn is_compound(&self, node: Nid) -> bool {
        matches!(
            &self.sema.node(node).data,
            Data::OpAppl(a)
                if matches!(
                    self.sema.name(a.operator).as_ref(),
                    "$SetEnumerate"
                        | ".."
                        | "Nat"
                        | "Int"
                        | "BOOLEAN"
                        | "STRING"
                        | "SUBSET"
                        | "UNION"
                        | "DOMAIN"
                        | "$RcdConstructor"
                        | "$FcnConstructor"
                        | "$Tuple"
                        | "$Seq"
                        | "$SetOfAll"
                        | "$SetOfFcns"
                        | "$SetOfRcds"
                        | "$SubsetOf"
                        | "$CartesianProd"
                )
        )
    }

    fn set_elem_type(
        &mut self,
        node: Nid,
        active: &mut BTreeSet<Nid>,
        depth: usize,
    ) -> Option<LeanType> {
        if node.is_null() || depth > 32 {
            return None;
        }
        if let Some(name) = self.const_names.get(&node) {
            if let Some(items) = self.cfg_sets.get(name) {
                let first = items.first()?.infer_type()?;
                return items
                    .iter()
                    .all(|i| i.infer_type() == Some(first))
                    .then_some(first);
            }
        }
        match &self.sema.node(node).data {
            Data::Label(lb) => self.set_elem_type(lb.body, active, depth + 1),
            Data::LetIn(li) => self.set_elem_type(li.body, active, depth + 1),
            Data::OpAppl(a) => match self.sema.name(a.operator).as_ref() {
                "Nat" | "Int" | ".." => Some(LeanType::Int),
                "BOOLEAN" => Some(LeanType::Bool),
                "STRING" => Some(LeanType::Str),
                "$SetEnumerate" => {
                    let mut ty: Option<LeanType> = None;
                    for &elem in &a.operands {
                        let et = self.infer(elem, None, active, depth + 1)?;
                        if ty.is_some_and(|p| p != et) {
                            return None;
                        }
                        ty = Some(et);
                    }
                    ty
                }
                "\\union" | "\\intersect" | "\\" if a.operands.len() == 2 => {
                    let lt = self.set_elem_type(a.operands[0], active, depth + 1)?;
                    let rt = self.set_elem_type(a.operands[1], active, depth + 1)?;
                    (lt == rt).then_some(lt)
                }
                "$SubsetOf" if a.ranges.len() == 1 => {
                    self.set_elem_type(a.ranges[0], active, depth + 1)
                }
                _ => {
                    if let Data::OpDef(def) = &self.sema.node(a.operator).data {
                        if !def.body.is_null()
                            && !def.in_recursive
                            && a.operands.is_empty()
                            && active.insert(a.operator)
                        {
                            let r = self.set_elem_type(def.body, active, depth + 1);
                            active.remove(&a.operator);
                            return r;
                        }
                    }
                    None
                }
            },
            _ => None,
        }
    }
}
