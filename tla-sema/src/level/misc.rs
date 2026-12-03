//! As regras de nível dos nós mais simples: parâmetro formal, argumento de operador, `@`,
//! `LET`, rótulo e substituição de instância.
//!
//! Derivado de `FormalParamNode`, `OpArgNode`, `AtNode`, `LetInNode`, `LabelNode`, `SubstInNode` e
//! `Subst` de `tla2sany/semantic` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use std::collections::{BTreeMap, BTreeSet};

use crate::ast::*;
use crate::graph::*;
use crate::sema::Sema;

impl Sema {
    pub(super) fn formal_param_level_check(&mut self, id: Nid, iter: i32) -> bool {
        if self.node(id).lvl.checked == 0 {
            let node = self.node_mut(id);
            node.lvl.checked = iter;
            node.lvl.params.insert(id);
            node.lvl.all_params.insert(id);
        }
        true
    }

    pub(super) fn op_arg_level_check(&mut self, id: Nid, iter: i32) -> bool {
        if self.node(id).lvl.checked >= iter {
            return self.node(id).lvl.correct;
        }
        self.node_mut(id).lvl.checked = iter;
        let Data::OpArg(arg) = &self.node(id).data else {
            unreachable!()
        };
        let op = arg.op;
        let correct = self.level_check(op, iter);
        let level = self.get_level(op);
        let params = self.get_level_params(op);
        let all = self.get_all_params(op);
        let constraints = self.get_level_constraints(op);
        let arg_constraints = self.get_arg_level_constraints(op);
        let arg_params = self.get_arg_level_params(op);
        let lvl = &mut self.node_mut(id).lvl;
        lvl.correct = correct;
        lvl.level = level;
        lvl.params = params;
        lvl.all_params = all;
        lvl.constraints = constraints;
        lvl.arg_constraints = arg_constraints;
        lvl.arg_params = arg_params;
        correct
    }

    pub(super) fn at_level_check(&mut self, id: Nid, iter: i32) -> bool {
        if self.node(id).lvl.checked >= iter {
            return true;
        }
        self.node_mut(id).lvl.checked = iter;
        let Data::At {
            except_ref,
            except_component_ref,
        } = self.node(id).data
        else {
            unreachable!()
        };
        let args = self.op_appl(except_ref).operands.clone();
        self.level_check(args[0], iter);
        let mut level = self.get_level(args[0]);
        for &arg in &args[1..] {
            self.level_check(arg, iter);
            if arg == except_component_ref {
                break;
            }
            level = level.max(self.get_level(arg));
        }
        // Os dados dos argumentos vão até o componente do EXCEPT, sem incluí-lo.
        let mut used = vec![args[0]];
        for &arg in &args[1..] {
            if arg == except_component_ref {
                break;
            }
            used.push(arg);
        }
        for &arg in &used {
            let params = self.get_level_params(arg);
            let all = self.get_all_params(arg);
            let constraints = self.get_level_constraints(arg);
            let arg_constraints = self.get_arg_level_constraints(arg);
            let arg_params = self.get_arg_level_params(arg);
            let lvl = &mut self.node_mut(id).lvl;
            lvl.params.extend(params);
            lvl.all_params.extend(all);
            lvl.arg_params.extend(arg_params);
            self.put_all_constraints(id, &constraints);
            self.put_all_arg_constraints(id, &arg_constraints);
        }
        self.node_mut(id).lvl.level = level;
        true
    }

    pub(super) fn let_in_level_check(&mut self, id: Nid, iter: i32) -> bool {
        if self.node(id).lvl.checked >= iter {
            return self.node(id).lvl.correct;
        }
        self.node_mut(id).lvl.checked = iter;
        let Data::LetIn(let_in) = &self.node(id).data else {
            unreachable!()
        };
        let (op_defs, insts, body) = (let_in.op_defs.clone(), let_in.insts.clone(), let_in.body);
        let mut correct = true;
        for &def in &op_defs {
            if self.kind(def) != MODULE_INSTANCE_KIND && !self.level_check(def, iter) {
                correct = false;
            }
        }
        if !self.level_check(body, iter) {
            correct = false;
        }
        for &inst in &insts {
            if !self.level_check(inst, iter) {
                correct = false;
            }
        }
        let level = self.get_level(body);
        let params = self.get_level_params(body);
        let all = self.get_all_params(body);
        let constraints = self.get_level_constraints(body);
        let arg_constraints = self.get_arg_level_constraints(body);
        let arg_params = self.get_arg_level_params(body);
        {
            let lvl = &mut self.node_mut(id).lvl;
            lvl.correct = correct;
            lvl.level = level;
            lvl.params = params;
            lvl.all_params = all;
            lvl.arg_params.extend(arg_params);
        }
        self.put_all_constraints(id, &constraints);
        self.put_all_arg_constraints(id, &arg_constraints);
        for &def in &op_defs {
            if self.kind(def) == MODULE_INSTANCE_KIND {
                continue;
            }
            let constraints = self.get_level_constraints(def);
            self.put_all_constraints(id, &constraints);
            let arg_constraints = self.get_arg_level_constraints(def);
            self.put_all_arg_constraints(id, &arg_constraints);
            let formals: Vec<Nid> = if self.kind(def) != THM_OR_ASSUMP_DEF_KIND {
                self.op_def(def).params.clone().unwrap_or_default()
            } else {
                Vec::new()
            };
            for alp in self.get_arg_level_params(def) {
                if !(formals.contains(&alp.0) || formals.contains(&alp.2)) {
                    self.node_mut(id).lvl.arg_params.insert(alp);
                }
            }
        }
        for &inst in &insts {
            let arg_params = self.get_arg_level_params(inst);
            self.node_mut(id).lvl.arg_params.extend(arg_params);
        }
        correct
    }

    pub(super) fn label_level_check(&mut self, id: Nid, iter: i32) -> bool {
        if self.node(id).lvl.checked >= iter {
            return true;
        }
        self.node_mut(id).lvl.checked = iter;
        let Data::Label(label) = &self.node(id).data else {
            unreachable!()
        };
        let (params, body) = (label.params.clone(), label.body);
        for param in params {
            if !param.is_null() {
                self.level_check(param, iter);
            }
        }
        self.level_check(body, iter)
    }

    /// `SubstInNode.levelCheck` e `APSubstInNode.levelCheck`: o corpo visto através das
    /// substituições.
    pub(super) fn subst_in_level_check(&mut self, id: Nid, iter: i32) -> bool {
        if self.node(id).lvl.checked >= iter {
            return self.node(id).lvl.correct;
        }
        self.node_mut(id).lvl.checked = iter;
        let is_ap = matches!(self.node(id).data, Data::ApSubstIn(_));
        let (substs, body, instantiated) = match &self.node(id).data {
            Data::SubstIn(s) | Data::ApSubstIn(s) => {
                (s.substs.clone(), s.body, s.instantiated_module)
            }
            _ => unreachable!(),
        };
        let mut correct = true;
        if !self.level_check(body, iter) {
            correct = false;
        }
        for subst in &substs {
            if !self.level_check(subst.expr, iter) {
                correct = false;
            }
        }
        let mut level = self.get_level(body);
        let body_params = self.get_level_params(body);
        for subst in &substs {
            if body_params.contains(&subst.op) {
                level = level.max(self.get_level(subst.expr));
            }
        }
        let mut params = BTreeSet::new();
        for &param in &body_params {
            params.extend(self.subst_param_set(param, &substs));
        }
        let mut all = BTreeSet::new();
        let mut non_leibniz = BTreeSet::new();
        if is_ap {
            for param in self.get_all_params(body) {
                all.extend(self.subst_all_param_set(param, &substs));
            }
        } else {
            all = self.get_all_params(body);
            non_leibniz = self.get_non_leibniz_params(body);
            for subst in &substs {
                let param = subst.op;
                if all.contains(&param) {
                    all.remove(&param);
                    all.extend(self.get_all_params(subst.expr));
                    non_leibniz.extend(self.get_non_leibniz_params(subst.expr));
                    if non_leibniz.contains(&param) {
                        non_leibniz.remove(&param);
                        non_leibniz.extend(self.get_all_params(subst.expr));
                    }
                }
            }
        }
        let is_constant = self.module_is_constant(instantiated);
        let constraints = self.subst_level_constraints(body, &substs, is_constant, iter);
        let arg_constraints = self.subst_arg_level_constraints(body, &substs, iter);
        let arg_params = self.subst_arg_level_params(body, &substs);
        let lvl = &mut self.node_mut(id).lvl;
        lvl.correct = correct;
        lvl.level = level;
        lvl.params.extend(params);
        lvl.all_params = all;
        lvl.non_leibniz_params = non_leibniz;
        lvl.constraints = BTreeMap::new();
        for (param, level) in constraints {
            lvl.put_constraint(param, level);
        }
        lvl.arg_constraints = BTreeMap::new();
        for (key, level) in arg_constraints {
            lvl.put_arg_constraint(key, level);
        }
        lvl.arg_params = arg_params;
        correct
    }

    fn substitution_for(substs: &[Subst], param: Nid) -> Option<&Subst> {
        substs.iter().find(|s| s.op == param)
    }

    /// `Subst.paramSet`.
    fn subst_param_set(&self, param: Nid, substs: &[Subst]) -> BTreeSet<Nid> {
        match Sema::substitution_for(substs, param) {
            Some(subst) => self.get_level_params(subst.expr),
            None => BTreeSet::from([param]),
        }
    }

    /// `Subst.allParamSet`.
    fn subst_all_param_set(&self, param: Nid, substs: &[Subst]) -> BTreeSet<Nid> {
        match Sema::substitution_for(substs, param) {
            Some(subst) => self.get_all_params(subst.expr),
            None => BTreeSet::from([param]),
        }
    }

    /// `Subst.getSubLCSet`.
    pub(super) fn subst_level_constraints(
        &mut self,
        body: Nid,
        substs: &[Subst],
        is_constant: bool,
        iter: i32,
    ) -> Vec<(Nid, i32)> {
        let mut out = Vec::new();
        for (param, mut level) in self.get_level_constraints(body) {
            if !is_constant {
                if self.kind(param) == CONSTANT_DECL_KIND {
                    level = CONSTANT_LEVEL;
                } else if self.kind(param) == VARIABLE_DECL_KIND {
                    level = VARIABLE_LEVEL;
                }
            }
            for target in self.subst_param_set(param, substs) {
                out.push((target, level));
            }
        }
        for alp in self.get_arg_level_params(body) {
            let Some(sub) = Sema::substitution_for(substs, alp.0).map(|s| s.expr) else {
                continue;
            };
            let Data::OpArg(op_arg) = &self.node(sub).data else {
                continue;
            };
            let op = op_arg.op;
            if self.is_op_def(op) {
                self.level_check(op, iter);
                let max_level = self.op_def_max_level(op, alp.1);
                for target in self.subst_param_set(alp.2, substs) {
                    out.push((target, max_level));
                }
            }
        }
        out
    }

    /// `Subst.getSubALCSet`.
    pub(super) fn subst_arg_level_constraints(
        &mut self,
        body: Nid,
        substs: &[Subst],
        iter: i32,
    ) -> Vec<(ParamAndPosition, i32)> {
        let mut out = Vec::new();
        for ((param, position), level) in self.get_arg_level_constraints(body) {
            match Sema::substitution_for(substs, param).map(|s| s.expr) {
                None => out.push(((param, position), level)),
                Some(sub) => {
                    let Data::OpArg(op_arg) = &self.node(sub).data else {
                        panic!("ClassCastException: a substituição não é OpArgNode");
                    };
                    if self.is_param(op_arg.op) {
                        out.push(((op_arg.op, position), level));
                    }
                }
            }
        }
        for alp in self.get_arg_level_params(body) {
            let Some(sub_param) = Sema::substitution_for(substs, alp.2).map(|s| s.expr) else {
                continue;
            };
            let op = match Sema::substitution_for(substs, alp.0).map(|s| s.expr) {
                None => alp.0,
                Some(sub_op) => match &self.node(sub_op).data {
                    Data::OpArg(op_arg) => op_arg.op,
                    _ => panic!("ClassCastException: a substituição não é OpArgNode"),
                },
            };
            if self.is_param(op) {
                self.level_check(sub_param, iter);
                out.push(((op, alp.1), self.get_level(sub_param)));
            }
        }
        out
    }

    /// `Subst.getSubALPSet`.
    pub(super) fn subst_arg_level_params(
        &self,
        body: Nid,
        substs: &[Subst],
    ) -> BTreeSet<ArgLevelParam> {
        let mut out = BTreeSet::new();
        for alp in self.get_arg_level_params(body) {
            match Sema::substitution_for(substs, alp.0).map(|s| s.expr) {
                None => {
                    out.insert(alp);
                }
                Some(sub) => {
                    let Data::OpArg(op_arg) = &self.node(sub).data else {
                        panic!("ClassCastException: a substituição não é OpArgNode");
                    };
                    if self.is_param(op_arg.op) {
                        for target in self.subst_param_set(alp.2, substs) {
                            out.insert((op_arg.op, alp.1, target));
                        }
                    }
                }
            }
        }
        out
    }
}
