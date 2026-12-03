//! A regra de nível de uma definição de operador e os leitores dos dados por argumento.
//!
//! Derivado de `tla2sany/semantic/OpDefNode.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use std::collections::BTreeSet;

use crate::ast::*;
use crate::graph::*;
use crate::sema::Sema;

impl Sema {
    fn op_def_checked(&self, id: Nid, what: &str) {
        if self.node(id).lvl.checked == 0 {
            panic!("WrongInvocationException: {what} called before levelCheck");
        }
    }

    /// `getMaxLevel(i)`.
    pub fn op_def_max_level(&self, id: Nid, i: i32) -> i32 {
        self.op_def_checked(id, "getMaxLevel");
        let def = self.op_def(id);
        let index = if def.sym.arity == -1 { 0 } else { i as usize };
        def.max_levels[index]
    }

    /// `getWeight(i)`.
    pub fn op_def_weight(&self, id: Nid, i: i32) -> i32 {
        self.op_def_checked(id, "getWeight");
        let def = self.op_def(id);
        let index = if def.sym.arity == -1 { 0 } else { i as usize };
        def.weights[index]
    }

    /// `getMinMaxLevel(i, j)`.
    pub fn op_def_min_max_level(&self, id: Nid, i: i32, j: i32) -> i32 {
        self.op_def_checked(id, "getMinMaxLevel");
        match &self.op_def(id).min_max_level {
            None => CONSTANT_LEVEL,
            Some(table) => table[i as usize][j as usize],
        }
    }

    /// `getOpLevelCond(i, j, k)`.
    pub fn op_def_op_level_cond(&self, id: Nid, i: i32, j: i32, k: i32) -> bool {
        self.op_def_checked(id, "getOpLevelCond");
        match &self.op_def(id).op_level_cond {
            None => false,
            Some(table) => table[i as usize][j as usize][k as usize],
        }
    }

    /// `OpDefNode.levelCheck`.
    pub(super) fn op_def_level_check(&mut self, id: Nid, iter: i32) -> bool {
        let (checked, in_section) = (
            self.node(id).lvl.checked,
            self.op_def(id).in_recursive_section,
        );
        if checked >= iter || (!in_section && checked > 0) {
            return self.node(id).lvl.correct;
        }
        self.node_mut(id).lvl.checked = iter;
        if self.kind(id) == NUMBERED_PROOF_STEP_KIND {
            let step = self.op_def(id).step_node;
            let correct = self.level_check(step, iter);
            self.node_mut(id).lvl.correct = correct;
            return self.level_check_subnodes(id, iter, &[step]);
        }
        let body = self.op_def(id).body;
        assert!(
            !body.is_null(),
            "NullPointerException: OpDefNode {} sem corpo",
            self.name(id)
        );
        let correct = self.level_check(body, iter);
        self.node_mut(id).lvl.correct = correct;
        let params: Vec<Nid> = self.op_def(id).params.clone().unwrap_or_default();
        let body_level = self.get_level(body);
        let constraints = self.get_level_constraints(body);
        let body_params = self.get_level_params(body);
        let arg_constraints = self.get_arg_level_constraints(body);
        let arg_params = self.get_arg_level_params(body);
        let all = self.get_all_params(body);
        let non_leibniz = self.get_non_leibniz_params(body);

        let arities: Vec<i32> = params.iter().map(|&p| self.arity(p)).collect();
        {
            let level = &mut self.node_mut(id).lvl.level;
            *level = (*level).max(body_level);
        }
        {
            let def = self.op_def_mut(id);
            for (i, param) in params.iter().enumerate() {
                if let Some(&plevel) = constraints.get(param) {
                    def.max_levels[i] = def.max_levels[i].min(plevel);
                }
            }
            for (i, param) in params.iter().enumerate() {
                if body_params.contains(param) {
                    def.weights[i] = def.weights[i].max(1);
                }
            }
            def.min_max_level = Some(
                params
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
                    .collect(),
            );
            def.op_level_cond = Some(
                params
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
                    .collect(),
            );
        }
        let mut leibniz_lost: Vec<usize> = Vec::new();
        {
            let lvl = &mut self.node_mut(id).lvl;
            lvl.params.extend(body_params);
            lvl.all_params.extend(all);
            lvl.non_leibniz_params.extend(non_leibniz);
            for (i, param) in params.iter().enumerate() {
                lvl.params.remove(param);
                lvl.all_params.remove(param);
                if lvl.non_leibniz_params.remove(param) {
                    leibniz_lost.push(i);
                }
            }
            lvl.constraints = constraints.clone();
            for param in &params {
                lvl.constraints.remove(param);
            }
            lvl.arg_constraints = arg_constraints.clone();
            for (i, &param) in params.iter().enumerate() {
                for j in 0..arities[i] {
                    lvl.arg_constraints.remove(&(param, j));
                }
            }
            let paramset: BTreeSet<Nid> = params.iter().copied().collect();
            for alp in &arg_params {
                if !paramset.contains(&alp.0) || !paramset.contains(&alp.2) {
                    lvl.arg_params.insert(*alp);
                }
            }
        }
        if !leibniz_lost.is_empty() {
            let def = self.op_def_mut(id);
            for i in leibniz_lost {
                def.is_leibniz_arg[i] = false;
                def.is_leibniz = false;
            }
        }
        self.node(id).lvl.correct
    }
}
