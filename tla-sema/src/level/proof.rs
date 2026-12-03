//! A checagem de nível dos nós de teorema, hipótese e prova.
//!
//! Derivado de `AssumeProveNode`, `NewSymbNode`, `TheoremNode`, `AssumeNode`, `UseOrHideNode`,
//! `LeafProofNode`, `NonLeafProofNode`, `DefStepNode` e `ThmOrAssumpDefNode` em
//! `tla2sany/semantic` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original:
//! veja NOTICE.

use std::collections::BTreeSet;

use crate::ast::*;
use crate::graph::*;
use crate::sema::Sema;

impl Sema {
    /// `LevelNode.addTemporalLevelConstraintToConstants(params, constrs)` sobre o próprio nó.
    fn add_temporal_level_constraint_to_constants(&mut self, id: Nid) {
        let params: Vec<Nid> = self.node(id).lvl.params.iter().copied().collect();
        for param in params {
            if self.kind(param) == CONSTANT_DECL_KIND {
                self.node_mut(id).lvl.put_constraint(param, ACTION_LEVEL);
            }
        }
    }

    /// Junta ao nó os dados de nível de `source` (`addAll` e `putAll` de cada conjunto).
    fn absorb_level_data(&mut self, id: Nid, source: Nid) {
        let params = self.get_level_params(source);
        let all = self.get_all_params(source);
        let constraints = self.get_level_constraints(source);
        let arg_constraints = self.get_arg_level_constraints(source);
        let arg_params = self.get_arg_level_params(source);
        let lvl = &mut self.node_mut(id).lvl;
        lvl.params.extend(params);
        lvl.all_params.extend(all);
        for (param, level) in constraints {
            lvl.put_constraint(param, level);
        }
        for (key, level) in arg_constraints {
            lvl.put_arg_constraint(key, level);
        }
        lvl.arg_params.extend(arg_params);
    }

    /// `AssumeProveNode.levelCheck`.
    pub(super) fn assume_prove_level_check(&mut self, id: Nid, iter: i32) -> bool {
        if self.node(id).lvl.checked >= iter {
            return self.node(id).lvl.correct;
        }
        self.node_mut(id).lvl.checked = iter;
        let (assumes, prove) = {
            let ap = self.assume_prove(id);
            (ap.assumes.clone(), ap.prove)
        };
        let mut correct = true;
        for &assume in &assumes {
            if !assume.is_null() && !self.level_check(assume, iter) {
                correct = false;
            }
        }
        self.level_check(prove, iter);
        let mut level = self.get_level(prove);
        for &assume in &assumes {
            self.level_check(assume, iter);
            level = level.max(self.get_level(assume));
        }
        self.node_mut(id).lvl.level = level;
        self.absorb_level_data(id, prove);
        for &assume in &assumes {
            self.absorb_level_data(id, assume);
        }
        self.node_mut(id).lvl.correct = correct;
        if correct {
            self.add_temporal_level_constraint_to_constants(id);
        }
        correct
    }

    /// `NewSymbNode.levelCheck`.
    pub(super) fn new_symb_level_check(&mut self, id: Nid, iter: i32) -> bool {
        if self.node(id).lvl.checked >= iter {
            return self.node(id).lvl.correct;
        }
        self.node_mut(id).lvl.checked = iter;
        let (op_decl, set) = match &self.node(id).data {
            Data::NewSymb(symb) => (symb.op_decl, symb.set),
            _ => unreachable!(),
        };
        let op_decl_ok = self.level_check(op_decl, iter);
        let mut level = self.get_level(op_decl);
        let mut correct = true;
        if !set.is_null() {
            correct = self.level_check(set, iter);
            level = level.max(self.get_level(set));
            if level == TEMPORAL_LEVEL {
                correct = false;
                let location = self.tree_location(id);
                self.errors
                    .add_error(&location, "Level error:\nTemporal formula used as set.");
            }
        }
        correct = correct && op_decl_ok;
        self.node_mut(id).lvl.level = level;
        self.node_mut(id).lvl.correct = correct;
        if !set.is_null() {
            let params = self.get_level_params(set);
            let all = self.get_all_params(set);
            let constraints = self.get_level_constraints(set);
            let arg_constraints = self.get_arg_level_constraints(set);
            let arg_params = self.get_arg_level_params(set);
            let lvl = &mut self.node_mut(id).lvl;
            lvl.params = params;
            lvl.all_params = all;
            lvl.constraints = constraints;
            lvl.arg_constraints = arg_constraints;
            lvl.arg_params = arg_params;
        }
        correct
    }

    /// `TheoremNode.levelCheck`.
    pub(super) fn theorem_level_check(&mut self, id: Nid, iter: i32) -> bool {
        let (checked, expr, def, proof) = match &self.node(id).data {
            Data::Theorem(t) => (t.checked, t.expr, t.def, t.proof),
            _ => unreachable!(),
        };
        if checked >= iter {
            return true;
        }
        if let Data::Theorem(t) = &mut self.node_mut(id).data {
            t.checked = iter;
        }
        let mut sub = vec![if def.is_null() { expr } else { def }];
        if !proof.is_null() {
            sub.push(proof);
        }
        let result = self.level_check_subnodes(id, iter, &sub);
        if expr.is_null() {
            return result;
        }
        let pick_ranges = match &self.node(expr).data {
            Data::OpAppl(appl) if &*self.name(appl.operator) == OP_PICK => {
                Some(appl.ranges.clone())
            }
            _ => None,
        };
        let temporal = self.get_level(expr) == TEMPORAL_LEVEL;
        if let (Some(ranges), true) = (pick_ranges, temporal) {
            for range in ranges {
                if self.get_level(range) != CONSTANT_LEVEL {
                    let location = self.tree_location(range);
                    self.errors
                        .add_error(&location, "Non-constant bound of temporal PICK.");
                }
            }
        }
        if temporal {
            self.level_check_temporal(proof);
        }
        result
    }

    /// `TheoremNode.LevelCheckTemporal(pn)`.
    fn level_check_temporal(&mut self, proof: Nid) {
        if proof.is_null() || self.kind(proof) != NON_LEAF_PROOF_KIND {
            return;
        }
        let steps = match &self.node(proof).data {
            Data::NonLeafProof(p) => p.steps.clone(),
            _ => unreachable!(),
        };
        for step in steps {
            if self.kind(step) != THEOREM_KIND {
                continue;
            }
            let (expr, step_proof) = match &self.node(step).data {
                Data::Theorem(t) => (t.expr, t.proof),
                _ => unreachable!(),
            };
            if expr.is_null() || !matches!(self.node(expr).data, Data::OpAppl(_)) {
                continue;
            }
            let name = self.operator_name(expr);
            let constant = self.get_level(expr) == CONSTANT_LEVEL;
            match &*name {
                OP_TAKE | OP_WITNESS | OP_HAVE if !constant => {
                    let location = self.tree_location(expr);
                    self.errors.add_error(
                        &location,
                        "Non-constant TAKE, WITNESS, or HAVE for temporal goal.",
                    );
                }
                OP_PFCASE => {
                    if !constant {
                        let location = self.tree_location(expr);
                        self.errors
                            .add_error(&location, "Non-constant CASE for temporal goal.");
                    }
                    self.level_check_temporal(step_proof);
                }
                OP_QED => self.level_check_temporal(step_proof),
                _ => {}
            }
        }
    }

    /// `AssumeNode.levelCheck`.
    pub(super) fn assume_level_check(&mut self, id: Nid, iter: i32) -> bool {
        let (checked, expr, def) = match &self.node(id).data {
            Data::Assume(a) => (a.checked, a.expr, a.def),
            _ => unreachable!(),
        };
        if checked >= iter {
            return true;
        }
        if let Data::Assume(a) = &mut self.node_mut(id).data {
            a.checked = iter;
        }
        self.node_mut(id).lvl.checked = iter;
        let mut result = self.level_check(expr, iter);
        if !def.is_null() {
            result = self.level_check(def, iter) && result;
        }
        if self.get_level(expr) != CONSTANT_LEVEL {
            let location = self.tree_location(id);
            let text = format!(
                "Level error: assumptions must be level 0 (Constant), \nbut this one has level {}.",
                self.get_level(expr)
            );
            self.errors.add_error(&location, &text);
        }
        if result {
            self.add_temporal_level_constraint_to_constants(id);
        }
        result
    }

    /// `UseOrHideNode`, `LeafProofNode`, `NonLeafProofNode` e `DefStepNode`: o nível dos filhos.
    pub(super) fn proof_level_check(&mut self, id: Nid, iter: i32) -> bool {
        let subs: Vec<Nid> = match &self.node(id).data {
            Data::DefStep(d) => d.defs.clone(),
            Data::UseOrHide(u) => {
                if self.node(id).lvl.checked >= iter {
                    return self.node(id).lvl.correct;
                }
                u.facts.clone()
            }
            Data::LeafProof(l) => {
                if self.node(id).lvl.checked >= iter {
                    return self.node(id).lvl.correct;
                }
                l.facts.clone()
            }
            Data::NonLeafProof(p) => {
                if self.node(id).lvl.checked >= iter {
                    return self.node(id).lvl.correct;
                }
                let mut all = p.steps.clone();
                all.extend(p.insts.iter().copied());
                all
            }
            _ => unreachable!(),
        };
        self.level_check_subnodes(id, iter, &subs)
    }

    /// `ThmOrAssumpDefNode.levelCheck`.
    pub(super) fn thm_or_assump_def_level_check(&mut self, id: Nid, iter: i32) -> bool {
        if self.node(id).lvl.checked >= iter {
            return self.node(id).lvl.correct;
        }
        self.node_mut(id).lvl.checked = iter;
        let (params, body) = {
            let def = self.thm_def(id);
            (def.params.clone(), def.body)
        };
        let count = params.len();
        let mut is_leibniz_arg = vec![false; count];
        if count > 0 {
            is_leibniz_arg[count - 1] = true;
        }
        let correct = self.level_check(body, iter);
        let level = self.get_level(body);
        let constraints = self.get_level_constraints(body);
        let arg_constraints = self.get_arg_level_constraints(body);
        let arg_params = self.get_arg_level_params(body);
        let body_params = self.get_level_params(body);
        let body_all = self.get_all_params(body);
        let body_non_leibniz = self.get_non_leibniz_params(body);
        let arities: Vec<i32> = params.iter().map(|&p| self.arity(p)).collect();

        let mut max_levels = vec![MAX_LEVEL; count];
        for (i, param) in params.iter().enumerate() {
            if let Some(&plevel) = constraints.get(param) {
                max_levels[i] = plevel;
            }
        }
        let min_max_level: Vec<Vec<i32>> = params
            .iter()
            .enumerate()
            .map(|(i, &param)| {
                (0..arities[i])
                    .map(|j| {
                        arg_constraints
                            .get(&(param, j))
                            .copied()
                            .unwrap_or(MIN_LEVEL)
                    })
                    .collect()
            })
            .collect();
        let op_level_cond: Vec<Vec<Vec<bool>>> = params
            .iter()
            .enumerate()
            .map(|(i, &pi)| {
                params
                    .iter()
                    .map(|&pj| {
                        (0..arities[i])
                            .map(|k| arg_params.contains(&(pi, k, pj)))
                            .collect()
                    })
                    .collect()
            })
            .collect();

        let mut leibniz = true;
        let mut lvl_params: BTreeSet<Nid> = body_params;
        let mut lvl_all: BTreeSet<Nid> = body_all;
        let mut lvl_non_leibniz: BTreeSet<Nid> = body_non_leibniz;
        for (i, param) in params.iter().enumerate() {
            lvl_params.remove(param);
            lvl_all.remove(param);
            if lvl_non_leibniz.remove(param) {
                is_leibniz_arg[i] = false;
                leibniz = false;
            }
        }
        let mut kept_constraints = constraints.clone();
        for param in &params {
            kept_constraints.remove(param);
        }
        let mut kept_arg_constraints = arg_constraints.clone();
        for (i, &param) in params.iter().enumerate() {
            for j in 0..arities[i] {
                kept_arg_constraints.remove(&(param, j));
            }
        }
        let paramset: BTreeSet<Nid> = params.iter().copied().collect();
        let kept_arg_params: Vec<ArgLevelParam> = arg_params
            .iter()
            .filter(|alp| !paramset.contains(&alp.0) || !paramset.contains(&alp.2))
            .copied()
            .collect();

        let def = self.thm_def_mut(id);
        def.max_levels = max_levels;
        def.weights = vec![0; count];
        def.min_max_level = Some(min_max_level);
        def.op_level_cond = Some(op_level_cond);
        def.is_leibniz = if count == 0 { false } else { leibniz };
        def.is_leibniz_arg = is_leibniz_arg;
        let lvl = &mut self.node_mut(id).lvl;
        lvl.correct = correct;
        lvl.level = level;
        lvl.params.extend(lvl_params);
        lvl.all_params.extend(lvl_all);
        lvl.non_leibniz_params.extend(lvl_non_leibniz);
        lvl.constraints = kept_constraints;
        lvl.arg_constraints = kept_arg_constraints;
        lvl.arg_params.extend(kept_arg_params);
        correct
    }

    fn thm_checked(&self, id: Nid, what: &str) {
        if self.node(id).lvl.checked == 0 {
            panic!("WrongInvocationException: {what} called before levelCheck");
        }
    }

    /// `ThmOrAssumpDefNode.getMaxLevel(i)`.
    pub fn thm_max_level(&self, id: Nid, i: i32) -> i32 {
        self.thm_checked(id, "getMaxLevel");
        let def = self.thm_def(id);
        let index = if def.arity == -1 { 0 } else { i as usize };
        def.max_levels[index]
    }

    /// `ThmOrAssumpDefNode.getWeight(i)`.
    pub fn thm_weight(&self, id: Nid, i: i32) -> i32 {
        self.thm_checked(id, "getWeight");
        let def = self.thm_def(id);
        let index = if def.arity == -1 { 0 } else { i as usize };
        def.weights[index]
    }

    /// `ThmOrAssumpDefNode.getMinMaxLevel(i, j)`.
    pub fn thm_min_max_level(&self, id: Nid, i: i32, j: i32) -> i32 {
        self.thm_checked(id, "getMinMaxLevel");
        match &self.thm_def(id).min_max_level {
            None => CONSTANT_LEVEL,
            Some(table) => table[i as usize][j as usize],
        }
    }

    /// `ThmOrAssumpDefNode.getOpLevelCond(i, j, k)`.
    pub fn thm_op_level_cond(&self, id: Nid, i: i32, j: i32, k: i32) -> bool {
        self.thm_checked(id, "getOpLevelCond");
        match &self.thm_def(id).op_level_cond {
            None => false,
            Some(table) => table[i as usize][j as usize][k as usize],
        }
    }
}
