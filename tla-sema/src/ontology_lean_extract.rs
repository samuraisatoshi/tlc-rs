use std::collections::{BTreeMap, BTreeSet};

use tla_syntax::config::ModelConfig;

use crate::audit_walk::Auditor;
use crate::graph::{Data, Nid, OpAppl};
use crate::ontology_lean_ir::{
    LeanBinOp, LeanExpr, LeanFormulaStatus, LeanQuantKind, LeanRefinementMap, LeanSpecSemantics,
    LeanType, LeanUnOp,
};
use crate::ontology_lean_types::{
    extract_cfg_consts, resolve_spec_init_next, RawRefinementInfo, TypeInferer,
};
use crate::sema::Sema;

pub(crate) fn extract_lean_semantics(
    sema: &Sema,
    root_mod: Nid,
    config: Option<&ModelConfig>,
    auditor: &Auditor<'_>,
    invariants: &[String],
    raw_refs: &[RawRefinementInfo],
) -> LeanSpecSemantics {
    let (cfg_scalars, cfg_sets) = extract_cfg_consts(config);
    let (init_nodes, next_node) = resolve_spec_init_next(sema, &auditor.ops_by_name, config);
    let assume_nodes: Vec<Nid> = match &sema.node(root_mod).data {
        Data::Module(m) => m
            .assumptions
            .iter()
            .filter_map(|&aid| match &sema.node(aid).data {
                Data::Assume(a) => Some(a.expr),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };

    let mut roots = init_nodes.clone();
    if let Some(n) = next_node {
        roots.push(n);
    }
    for inv in invariants {
        if let Some(&id) = auditor.ops_by_name.get(inv) {
            roots.push(id);
        }
    }
    roots.extend(assume_nodes.iter().copied());

    let mut inferer = TypeInferer::new(
        sema,
        &auditor.vars,
        &auditor.consts,
        &cfg_scalars,
        &cfg_sets,
    );
    inferer.run(&roots);
    let (var_types, untranslatable_vars, const_types) = inferer.finish();

    let symbolic_consts = auditor
        .consts
        .values()
        .filter(|c| !cfg_scalars.contains_key(*c) && !cfg_sets.contains_key(*c))
        .cloned()
        .collect();

    let tr = Translator {
        sema,
        var_names: &auditor.vars,
        const_names: &auditor.consts,
        var_types: &var_types,
        untranslatable_vars: &untranslatable_vars,
        const_types: &const_types,
        cfg_sets: &cfg_sets,
    };

    let init = translate_conj_list(&tr, &init_nodes);
    let next = next_node.map(|nid| tr.translate_formula(nid, &BTreeMap::new(), false));

    let inv_map = invariants
        .iter()
        .map(|inv| {
            let status = match auditor.ops_by_name.get(inv) {
                Some(&id) => tr.translate_formula(id, &BTreeMap::new(), false),
                None => LeanFormulaStatus::Opaque(format!("unresolved invariant {inv}")),
            };
            (inv.clone(), status)
        })
        .collect();

    let assumes = assume_nodes
        .into_iter()
        .map(|nid| tr.translate_formula(nid, &BTreeMap::new(), false))
        .collect();

    let refinement_maps = raw_refs
        .iter()
        .filter_map(|info| extract_refinement_map(&tr, info))
        .collect();

    LeanSpecSemantics {
        var_types,
        untranslatable_vars,
        const_types,
        const_values: cfg_scalars,
        symbolic_consts,
        assumes,
        init,
        next,
        invariants: inv_map,
        refinement_maps,
    }
}

fn translate_conj_list(tr: &Translator<'_>, nodes: &[Nid]) -> Option<LeanFormulaStatus> {
    if nodes.is_empty() {
        return None;
    }
    let mut parts = Vec::with_capacity(nodes.len());
    for &nid in nodes {
        match tr.translate_formula(nid, &BTreeMap::new(), false) {
            LeanFormulaStatus::Translated(e) => parts.push(e),
            LeanFormulaStatus::Opaque(msg) => return Some(LeanFormulaStatus::Opaque(msg)),
        }
    }
    Some(LeanFormulaStatus::Translated(LeanExpr::and_all(parts)))
}

fn extract_refinement_map(
    tr: &Translator<'_>,
    info: &RawRefinementInfo,
) -> Option<LeanRefinementMap> {
    let abs_var_map: BTreeMap<Nid, String> = info.abs_vars.iter().cloned().collect();
    let (abs_inits, abs_next_node) = resolve_spec_init_next(tr.sema, &info.abs_ops, None);
    let mut roots = abs_inits.clone();
    if let Some(n) = abs_next_node {
        roots.push(n);
    }
    let (empty_consts, empty_scalars, empty_sets) =
        (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    let mut abs_inf = TypeInferer::new(
        tr.sema,
        &abs_var_map,
        &empty_consts,
        &empty_scalars,
        &empty_sets,
    );
    abs_inf.run(&roots);
    let (abs_vt, abs_untr, _) = abs_inf.finish();

    let mut abs_variables = Vec::new();
    for (_, vname) in &info.abs_vars {
        if abs_untr.contains(vname) {
            return None;
        }
        abs_variables.push((vname.clone(), abs_vt.get(vname).copied()?));
    }

    let empty_ct = BTreeMap::new();
    let abs_tr = Translator {
        sema: tr.sema,
        var_names: &abs_var_map,
        const_names: &empty_consts,
        var_types: &abs_vt,
        untranslatable_vars: &abs_untr,
        const_types: &empty_ct,
        cfg_sets: &empty_sets,
    };

    let abs_init = translate_conj_list(&abs_tr, &abs_inits)
        .unwrap_or_else(|| LeanFormulaStatus::Opaque("missing abstract Init".to_string()));
    let abs_next = abs_next_node
        .map(|nid| abs_tr.translate_formula(nid, &BTreeMap::new(), false))
        .unwrap_or_else(|| LeanFormulaStatus::Opaque("missing abstract Next".to_string()));

    let mut subst_map = BTreeMap::new();
    for (sym, expr_nid) in &info.subst_pairs {
        if abs_variables.iter().any(|(v, _)| v == sym) {
            let status = match tr.translate(*expr_nid, &BTreeMap::new(), false, 0) {
                Ok(e) => LeanFormulaStatus::Translated(e),
                Err(msg) => LeanFormulaStatus::Opaque(msg),
            };
            subst_map.insert(sym.clone(), status);
        }
    }

    Some(LeanRefinementMap {
        abstract_spec: info.abstract_spec.clone(),
        alias: info.alias.clone(),
        abs_variables,
        abs_init,
        abs_next,
        subst_map,
    })
}

pub(super) struct Translator<'a> {
    pub(super) sema: &'a Sema,
    pub(super) var_names: &'a BTreeMap<Nid, String>,
    pub(super) const_names: &'a BTreeMap<Nid, String>,
    pub(super) var_types: &'a BTreeMap<String, LeanType>,
    pub(super) untranslatable_vars: &'a BTreeSet<String>,
    pub(super) const_types: &'a BTreeMap<String, LeanType>,
    pub(super) cfg_sets: &'a BTreeMap<String, Vec<LeanExpr>>,
}

#[derive(Clone)]
pub(super) enum Binding {
    Expr(LeanExpr),
    Bound(String, LeanType),
}

impl<'a> Translator<'a> {
    pub(super) fn translate_formula(
        &self,
        node: Nid,
        env: &BTreeMap<Nid, Binding>,
        primed: bool,
    ) -> LeanFormulaStatus {
        match self.translate(node, env, primed, 0) {
            Ok(expr) if expr.infer_type() == Some(LeanType::Bool) => {
                LeanFormulaStatus::Translated(expr)
            }
            Ok(_) => LeanFormulaStatus::Opaque("formula is not boolean".to_string()),
            Err(msg) => LeanFormulaStatus::Opaque(msg),
        }
    }

    pub(super) fn translate(
        &self,
        node: Nid,
        env: &BTreeMap<Nid, Binding>,
        primed: bool,
        depth: usize,
    ) -> Result<LeanExpr, String> {
        if node.is_null() {
            return Err("null semantic node".to_string());
        }
        if depth > 32 {
            return Err("recursion depth exceeded".to_string());
        }
        if let Some(binding) = env.get(&node) {
            return Ok(match binding {
                Binding::Expr(e) => e.clone(),
                Binding::Bound(name, ty) => LeanExpr::BoundVar {
                    name: name.clone(),
                    ty: *ty,
                },
            });
        }
        if let Some(vname) = self.var_names.get(&node) {
            if self.untranslatable_vars.contains(vname) {
                return Err(format!("untranslatable variable {vname}"));
            }
            let ty = self
                .var_types
                .get(vname)
                .copied()
                .ok_or_else(|| format!("unknown type for variable {vname}"))?;
            return Ok(LeanExpr::StateVar {
                name: vname.clone(),
                primed,
                ty,
            });
        }
        if let Some(cname) = self.const_names.get(&node) {
            if self.cfg_sets.contains_key(cname) {
                return Err(format!("set constant {cname} cannot appear as scalar"));
            }
            let ty = self
                .const_types
                .get(cname)
                .copied()
                .ok_or_else(|| format!("unknown type for constant {cname}"))?;
            return Ok(LeanExpr::ConstRef {
                name: cname.clone(),
                ty,
            });
        }
        match &self.sema.node(node).data {
            Data::Numeral(num) => match &num.big {
                Some(big) => big
                    .parse::<i64>()
                    .map(LeanExpr::IntLit)
                    .map_err(|_| "integer literal out of i64 range".to_string()),
                None => Ok(LeanExpr::IntLit(num.value as i64)),
            },
            Data::Str { value } => Ok(LeanExpr::StrLit(value.to_string())),
            Data::Label(lb) => self.translate(lb.body, env, primed, depth + 1),
            Data::LetIn(li) => self.translate_let(&li.op_defs, li.body, env, primed, depth + 1),
            Data::SubstIn(si) | Data::ApSubstIn(si) => {
                let mut next_env = env.clone();
                for sub in &si.substs {
                    let val = self.translate(sub.expr, env, primed, depth + 1)?;
                    next_env.insert(sub.op, Binding::Expr(val));
                }
                self.translate(si.body, &next_env, primed, depth + 1)
            }
            Data::OpDef(def) => self.translate(def.body, env, primed, depth + 1),
            Data::OpAppl(appl) => self.translate_appl(appl, env, primed, depth),
            _ => Err("unsupported AST node".to_string()),
        }
    }

    fn translate_let(
        &self,
        op_defs: &[Nid],
        body: Nid,
        env: &BTreeMap<Nid, Binding>,
        primed: bool,
        depth: usize,
    ) -> Result<LeanExpr, String> {
        let mut next_env = env.clone();
        for &def_id in op_defs {
            if let Data::OpDef(def) = &self.sema.node(def_id).data {
                if def.params.as_ref().is_none_or(Vec::is_empty) && !def.in_recursive {
                    let expr = self.translate(def.body, &next_env, primed, depth + 1)?;
                    next_env.insert(def_id, Binding::Expr(expr));
                }
            }
        }
        self.translate(body, &next_env, primed, depth + 1)
    }

    fn translate_appl(
        &self,
        appl: &OpAppl,
        env: &BTreeMap<Nid, Binding>,
        primed: bool,
        depth: usize,
    ) -> Result<LeanExpr, String> {
        let name = self.sema.name(appl.operator).to_string();
        let args = &appl.operands;
        match name.as_str() {
            "TRUE" => Ok(LeanExpr::BoolLit(true)),
            "FALSE" => Ok(LeanExpr::BoolLit(false)),
            "'" if args.len() == 1 => {
                if primed {
                    return Err("nested prime not supported".to_string());
                }
                self.translate(args[0], env, true, depth + 1)
            }
            "$Nop" if args.len() == 1 => self.translate(args[0], env, primed, depth + 1),
            "\\lnot" | "\\neg" if args.len() == 1 => Ok(LeanExpr::Unary {
                op: LeanUnOp::Not,
                arg: Box::new(self.translate_bool(args[0], env, primed, depth + 1)?),
            }),
            "-." if args.len() == 1 => Ok(LeanExpr::Unary {
                op: LeanUnOp::Neg,
                arg: Box::new(self.translate_int(args[0], env, primed, depth + 1)?),
            }),
            "$ConjList" | "\\land" => {
                let items: Result<Vec<_>, _> = args
                    .iter()
                    .map(|&a| self.translate_bool(a, env, primed, depth + 1))
                    .collect();
                Ok(LeanExpr::and_all(items?))
            }
            "$DisjList" | "\\lor" => {
                let items: Result<Vec<_>, _> = args
                    .iter()
                    .map(|&a| self.translate_bool(a, env, primed, depth + 1))
                    .collect();
                Ok(LeanExpr::or_all(items?))
            }
            "=>" if args.len() == 2 => Ok(bin(
                LeanBinOp::Implies,
                self.translate_bool(args[0], env, primed, depth + 1)?,
                self.translate_bool(args[1], env, primed, depth + 1)?,
            )),
            "\\equiv" if args.len() == 2 => Ok(bin(
                LeanBinOp::Iff,
                self.translate_bool(args[0], env, primed, depth + 1)?,
                self.translate_bool(args[1], env, primed, depth + 1)?,
            )),
            "+" if args.len() == 2 => self.bin_int(LeanBinOp::Add, args, env, primed, depth + 1),
            "-" if args.len() == 2 => self.bin_int(LeanBinOp::Sub, args, env, primed, depth + 1),
            "*" if args.len() == 2 => self.bin_int(LeanBinOp::Mul, args, env, primed, depth + 1),
            "\\div" if args.len() == 2 => {
                self.bin_int(LeanBinOp::Div, args, env, primed, depth + 1)
            }
            "%" if args.len() == 2 => self.bin_int(LeanBinOp::Mod, args, env, primed, depth + 1),
            "<" if args.len() == 2 => self.bin_int(LeanBinOp::Lt, args, env, primed, depth + 1),
            ">" if args.len() == 2 => self.bin_int(LeanBinOp::Gt, args, env, primed, depth + 1),
            "\\leq" if args.len() == 2 => self.bin_int(LeanBinOp::Le, args, env, primed, depth + 1),
            "\\geq" if args.len() == 2 => self.bin_int(LeanBinOp::Ge, args, env, primed, depth + 1),
            "=" | "/=" if args.len() == 2 => {
                let lhs = self.translate(args[0], env, primed, depth + 1)?;
                let rhs = self.translate(args[1], env, primed, depth + 1)?;
                if lhs.infer_type() != rhs.infer_type() {
                    return Err("mismatched scalar types in equality".to_string());
                }
                let op = if name == "=" {
                    LeanBinOp::Eq
                } else {
                    LeanBinOp::Ne
                };
                Ok(bin(op, lhs, rhs))
            }
            "UNCHANGED" if args.len() == 1 => self.translate_unchanged(args[0], depth + 1),
            "$IfThenElse" if args.len() == 3 => {
                let cond = self.translate_bool(args[0], env, primed, depth + 1)?;
                let t = self.translate(args[1], env, primed, depth + 1)?;
                let e = self.translate(args[2], env, primed, depth + 1)?;
                if t.infer_type() != e.infer_type() {
                    return Err("mismatched branch types in IF".to_string());
                }
                Ok(LeanExpr::Ite {
                    cond: Box::new(cond),
                    then_expr: Box::new(t),
                    else_expr: Box::new(e),
                })
            }
            "$Case" => self.translate_case(args, env, primed, depth + 1),
            "\\in" | "\\notin" if args.len() == 2 => {
                let elem = self.translate(args[0], env, primed, depth + 1)?;
                let mem = self.translate_membership(elem, args[1], env, primed, depth + 1)?;
                Ok(if name == "\\notin" {
                    LeanExpr::Unary {
                        op: LeanUnOp::Not,
                        arg: Box::new(mem),
                    }
                } else {
                    mem
                })
            }
            "$BoundedForall" | "$BoundedExists" if args.len() == 1 => {
                let kind = if name == "$BoundedForall" {
                    LeanQuantKind::Forall
                } else {
                    LeanQuantKind::Exists
                };
                self.translate_bounded_quant(kind, appl, env, primed, depth + 1)
            }
            "$UnboundedForall" | "$UnboundedExists" if args.len() == 1 => {
                let syms = appl
                    .unbounded_bound_symbols
                    .as_ref()
                    .ok_or_else(|| "missing unbounded quantifier symbols".to_string())?;
                let mut next_env = env.clone();
                let mut names = Vec::with_capacity(syms.len());
                for &sym in syms {
                    let vname = self.sema.name(sym).to_string();
                    next_env.insert(sym, Binding::Bound(vname.clone(), LeanType::Int));
                    names.push(vname);
                }
                let mut acc = self.translate_bool(args[0], &next_env, primed, depth + 1)?;
                let kind = if name == "$UnboundedForall" {
                    LeanQuantKind::Forall
                } else {
                    LeanQuantKind::Exists
                };
                for vname in names.into_iter().rev() {
                    acc = LeanExpr::Quant {
                        kind,
                        var: vname,
                        ty: LeanType::Int,
                        domain: None,
                        body: Box::new(acc),
                    };
                }
                Ok(acc)
            }
            _ => {
                if args.is_empty()
                    && appl.ranges.is_empty()
                    && (env.contains_key(&appl.operator)
                        || self.var_names.contains_key(&appl.operator)
                        || self.const_names.contains_key(&appl.operator))
                {
                    return self.translate(appl.operator, env, primed, depth + 1);
                }
                if let Data::OpDef(def) = &self.sema.node(appl.operator).data {
                    if !def.body.is_null() && !def.in_recursive {
                        let mut next_env = env.clone();
                        if let Some(params) = &def.params {
                            if params.len() != args.len() {
                                return Err(format!("arity mismatch for {name}"));
                            }
                            for (&param, &arg) in params.iter().zip(args.iter()) {
                                let val = self.translate(arg, env, primed, depth + 1)?;
                                next_env.insert(param, Binding::Expr(val));
                            }
                        }
                        return self.translate(def.body, &next_env, primed, depth + 1);
                    }
                }
                Err(format!("unsupported operator {name}"))
            }
        }
    }

    pub(super) fn translate_bool(
        &self,
        node: Nid,
        env: &BTreeMap<Nid, Binding>,
        primed: bool,
        depth: usize,
    ) -> Result<LeanExpr, String> {
        let e = self.translate(node, env, primed, depth)?;
        (e.infer_type() == Some(LeanType::Bool))
            .then_some(e)
            .ok_or_else(|| "expected boolean expression".to_string())
    }

    pub(super) fn translate_int(
        &self,
        node: Nid,
        env: &BTreeMap<Nid, Binding>,
        primed: bool,
        depth: usize,
    ) -> Result<LeanExpr, String> {
        let e = self.translate(node, env, primed, depth)?;
        (e.infer_type() == Some(LeanType::Int))
            .then_some(e)
            .ok_or_else(|| "expected integer expression".to_string())
    }

    fn bin_int(
        &self,
        op: LeanBinOp,
        args: &[Nid],
        env: &BTreeMap<Nid, Binding>,
        primed: bool,
        depth: usize,
    ) -> Result<LeanExpr, String> {
        let lhs = self.translate_int(args[0], env, primed, depth)?;
        let rhs = self.translate_int(args[1], env, primed, depth)?;
        Ok(bin(op, lhs, rhs))
    }
}

pub(super) fn bin(op: LeanBinOp, lhs: LeanExpr, rhs: LeanExpr) -> LeanExpr {
    LeanExpr::Binary {
        op,
        lhs: Box::new(lhs),
        rhs: Box::new(rhs),
    }
}
