use std::collections::BTreeMap;

use crate::graph::{Data, Nid, OpAppl};
use crate::ontology_lean_extract::{bin, Binding, Translator};
use crate::ontology_lean_ir::{LeanBinOp, LeanExpr, LeanQuantKind, LeanType, LeanUnOp};

impl<'a> Translator<'a> {
    pub(super) fn translate_unchanged(&self, node: Nid, depth: usize) -> Result<LeanExpr, String> {
        if depth > 32 {
            return Err("UNCHANGED depth exceeded".to_string());
        }
        if let Some(vname) = self.var_names.get(&node) {
            if self.untranslatable_vars.contains(vname) {
                return Err(format!("untranslatable UNCHANGED variable {vname}"));
            }
            let ty = self
                .var_types
                .get(vname)
                .copied()
                .ok_or_else(|| format!("unknown UNCHANGED variable type {vname}"))?;
            return Ok(bin(
                LeanBinOp::Eq,
                LeanExpr::StateVar {
                    name: vname.clone(),
                    primed: true,
                    ty,
                },
                LeanExpr::StateVar {
                    name: vname.clone(),
                    primed: false,
                    ty,
                },
            ));
        }
        match &self.sema.node(node).data {
            Data::Label(lb) => self.translate_unchanged(lb.body, depth + 1),
            Data::LetIn(li) => self.translate_unchanged(li.body, depth + 1),
            Data::OpAppl(a) => {
                if self.sema.name(a.operator).as_ref() == "$Tuple" {
                    let mut eqs = Vec::with_capacity(a.operands.len());
                    for &item in &a.operands {
                        eqs.push(self.translate_unchanged(item, depth + 1)?);
                    }
                    return Ok(LeanExpr::and_all(eqs));
                }
                if a.operands.is_empty() && self.var_names.contains_key(&a.operator) {
                    return self.translate_unchanged(a.operator, depth + 1);
                }
                if a.operands.is_empty() {
                    if let Data::OpDef(def) = &self.sema.node(a.operator).data {
                        if !def.body.is_null() && !def.in_recursive {
                            return self.translate_unchanged(def.body, depth + 1);
                        }
                    }
                }
                Err("unsupported UNCHANGED target".to_string())
            }
            _ => Err("unsupported UNCHANGED target".to_string()),
        }
    }

    pub(super) fn translate_case(
        &self,
        args: &[Nid],
        env: &BTreeMap<Nid, Binding>,
        primed: bool,
        depth: usize,
    ) -> Result<LeanExpr, String> {
        let mut arms = Vec::new();
        let mut other = None;
        for &pair in args {
            let Data::OpAppl(pa) = &self.sema.node(pair).data else {
                return Err("malformed CASE arm".to_string());
            };
            if pa.operands.len() != 2 {
                return Err("malformed CASE pair".to_string());
            }
            if pa.operands[0].is_null() {
                other = Some(self.translate(pa.operands[1], env, primed, depth + 1)?);
            } else {
                let cond = self.translate_bool(pa.operands[0], env, primed, depth + 1)?;
                let val = self.translate(pa.operands[1], env, primed, depth + 1)?;
                arms.push((cond, val));
            }
        }
        let Some(mut acc) = other else {
            return Err("CASE without OTHER arm".to_string());
        };
        let target_ty = acc.infer_type();
        for (cond, val) in arms.into_iter().rev() {
            if val.infer_type() != target_ty {
                return Err("mismatched CASE arm types".to_string());
            }
            acc = LeanExpr::Ite {
                cond: Box::new(cond),
                then_expr: Box::new(val),
                else_expr: Box::new(acc),
            };
        }
        Ok(acc)
    }

    pub(super) fn translate_membership(
        &self,
        elem: LeanExpr,
        set_node: Nid,
        env: &BTreeMap<Nid, Binding>,
        primed: bool,
        depth: usize,
    ) -> Result<LeanExpr, String> {
        if depth > 32 {
            return Err("set membership depth exceeded".to_string());
        }
        let elem_ty = elem
            .infer_type()
            .ok_or_else(|| "unknown element type".to_string())?;
        if let Some(cname) = self.const_names.get(&set_node) {
            if let Some(items) = self.cfg_sets.get(cname) {
                let mut disj = Vec::with_capacity(items.len());
                for item in items {
                    if item.infer_type() != Some(elem_ty) {
                        return Err("set constant element type mismatch".to_string());
                    }
                    disj.push(bin(LeanBinOp::Eq, elem.clone(), item.clone()));
                }
                return Ok(LeanExpr::or_all(disj));
            }
        }
        match &self.sema.node(set_node).data {
            Data::Label(lb) => self.translate_membership(elem, lb.body, env, primed, depth + 1),
            Data::OpAppl(a) => match self.sema.name(a.operator).as_ref() {
                "$SetEnumerate" => {
                    let mut disj = Vec::with_capacity(a.operands.len());
                    for &item_node in &a.operands {
                        let item = self.translate(item_node, env, primed, depth + 1)?;
                        if item.infer_type() != Some(elem_ty) {
                            return Err("set element type mismatch".to_string());
                        }
                        disj.push(bin(LeanBinOp::Eq, elem.clone(), item));
                    }
                    Ok(LeanExpr::or_all(disj))
                }
                ".." if a.operands.len() == 2 && elem_ty == LeanType::Int => {
                    let lo = self.translate_int(a.operands[0], env, primed, depth + 1)?;
                    let hi = self.translate_int(a.operands[1], env, primed, depth + 1)?;
                    Ok(bin(
                        LeanBinOp::And,
                        bin(LeanBinOp::Le, lo, elem.clone()),
                        bin(LeanBinOp::Le, elem, hi),
                    ))
                }
                "Nat" if elem_ty == LeanType::Int => {
                    Ok(bin(LeanBinOp::Ge, elem, LeanExpr::IntLit(0)))
                }
                "Int" if elem_ty == LeanType::Int => Ok(LeanExpr::BoolLit(true)),
                "BOOLEAN" if elem_ty == LeanType::Bool => Ok(LeanExpr::or_all(vec![
                    bin(LeanBinOp::Eq, elem.clone(), LeanExpr::BoolLit(true)),
                    bin(LeanBinOp::Eq, elem, LeanExpr::BoolLit(false)),
                ])),
                "STRING" if elem_ty == LeanType::Str => Ok(LeanExpr::BoolLit(true)),
                "\\union" if a.operands.len() == 2 => Ok(bin(
                    LeanBinOp::Or,
                    self.translate_membership(elem.clone(), a.operands[0], env, primed, depth + 1)?,
                    self.translate_membership(elem, a.operands[1], env, primed, depth + 1)?,
                )),
                "\\intersect" if a.operands.len() == 2 => Ok(bin(
                    LeanBinOp::And,
                    self.translate_membership(elem.clone(), a.operands[0], env, primed, depth + 1)?,
                    self.translate_membership(elem, a.operands[1], env, primed, depth + 1)?,
                )),
                "\\" if a.operands.len() == 2 => Ok(bin(
                    LeanBinOp::And,
                    self.translate_membership(elem.clone(), a.operands[0], env, primed, depth + 1)?,
                    LeanExpr::Unary {
                        op: LeanUnOp::Not,
                        arg: Box::new(self.translate_membership(
                            elem,
                            a.operands[1],
                            env,
                            primed,
                            depth + 1,
                        )?),
                    },
                )),
                "$SubsetOf" if a.ranges.len() == 1 && a.operands.len() == 1 => {
                    let sym = a
                        .bounded_bound_symbols
                        .as_ref()
                        .and_then(|g| g.first())
                        .and_then(|g| g.first())
                        .copied()
                        .ok_or_else(|| "missing subset binder".to_string())?;
                    let base = self.translate_membership(
                        elem.clone(),
                        a.ranges[0],
                        env,
                        primed,
                        depth + 1,
                    )?;
                    let mut next_env = env.clone();
                    next_env.insert(sym, Binding::Expr(elem));
                    let pred = self.translate_bool(a.operands[0], &next_env, primed, depth + 1)?;
                    Ok(bin(LeanBinOp::And, base, pred))
                }
                _ => {
                    if a.operands.is_empty() && self.const_names.contains_key(&a.operator) {
                        return self.translate_membership(elem, a.operator, env, primed, depth + 1);
                    }
                    if a.operands.is_empty() {
                        if let Data::OpDef(def) = &self.sema.node(a.operator).data {
                            if !def.body.is_null() && !def.in_recursive {
                                return self.translate_membership(
                                    elem,
                                    def.body,
                                    env,
                                    primed,
                                    depth + 1,
                                );
                            }
                        }
                    }
                    Err("unsupported set expression".to_string())
                }
            },
            _ => Err("unsupported set expression".to_string()),
        }
    }

    pub(super) fn translate_bounded_quant(
        &self,
        kind: LeanQuantKind,
        appl: &OpAppl,
        env: &BTreeMap<Nid, Binding>,
        primed: bool,
        depth: usize,
    ) -> Result<LeanExpr, String> {
        let Some(groups) = &appl.bounded_bound_symbols else {
            return Err("missing bounded quantifier symbols".to_string());
        };
        if appl
            .tuple_ors
            .as_ref()
            .is_some_and(|t| t.iter().any(|&b| b))
        {
            return Err("tuple quantifier binder not supported".to_string());
        }
        let mut next_env = env.clone();
        let mut binders = Vec::new();
        for (group, &rng) in groups.iter().zip(appl.ranges.iter()) {
            let ty = self.infer_set_type(rng, env, primed, depth + 1)?;
            for &sym in group {
                let vname = self.sema.name(sym).to_string();
                let bvar = LeanExpr::BoundVar {
                    name: vname.clone(),
                    ty,
                };
                let dom = self.translate_membership(bvar, rng, env, primed, depth + 1)?;
                next_env.insert(sym, Binding::Bound(vname.clone(), ty));
                binders.push((vname, ty, dom));
            }
        }
        let mut acc = self.translate_bool(appl.operands[0], &next_env, primed, depth + 1)?;
        for (vname, ty, dom) in binders.into_iter().rev() {
            acc = LeanExpr::Quant {
                kind,
                var: vname,
                ty,
                domain: Some(Box::new(dom)),
                body: Box::new(acc),
            };
        }
        Ok(acc)
    }

    fn infer_set_type(
        &self,
        set_node: Nid,
        env: &BTreeMap<Nid, Binding>,
        primed: bool,
        depth: usize,
    ) -> Result<LeanType, String> {
        if depth > 32 {
            return Err("set type depth exceeded".to_string());
        }
        if let Some(cname) = self.const_names.get(&set_node) {
            if let Some(items) = self.cfg_sets.get(cname) {
                return items
                    .first()
                    .and_then(LeanExpr::infer_type)
                    .ok_or_else(|| "unknown set constant type".to_string());
            }
        }
        match &self.sema.node(set_node).data {
            Data::OpAppl(a) => match self.sema.name(a.operator).as_ref() {
                "Nat" | "Int" | ".." => Ok(LeanType::Int),
                "BOOLEAN" => Ok(LeanType::Bool),
                "STRING" => Ok(LeanType::Str),
                "$SetEnumerate" => {
                    let first = a
                        .operands
                        .first()
                        .ok_or_else(|| "empty set literal".to_string())?;
                    self.translate(*first, env, primed, depth + 1)?
                        .infer_type()
                        .ok_or_else(|| "unknown set element type".to_string())
                }
                _ => {
                    if a.operands.is_empty() && self.const_names.contains_key(&a.operator) {
                        return self.infer_set_type(a.operator, env, primed, depth + 1);
                    }
                    if a.operands.is_empty() {
                        if let Data::OpDef(def) = &self.sema.node(a.operator).data {
                            if !def.body.is_null() && !def.in_recursive {
                                return self.infer_set_type(def.body, env, primed, depth + 1);
                            }
                        }
                    }
                    Err("unsupported quantifier domain".to_string())
                }
            },
            _ => Err("unsupported quantifier domain".to_string()),
        }
    }
}
