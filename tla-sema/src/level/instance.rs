//! A checagem de nível de um `INSTANCE`: o nível de cada expressão substituída contra o do
//! parâmetro, e as restrições que o módulo instanciado impõe a elas.
//!
//! Derivado de `tla2sany/semantic/InstanceNode.java` do TLA+ Tools, tag v1.7.4 (commit
//! 5a47802b). Licença MIT do original: veja NOTICE.

use crate::ast::*;
use crate::graph::*;
use crate::sema::Sema;

impl Sema {
    fn instance_data(&self, id: Nid) -> &Instance {
        match &self.node(id).data {
            Data::Instance(instance) => instance,
            other => panic!("ClassCastException: {other:?} não é InstanceNode"),
        }
    }

    /// `InstanceNode.levelCheck(itr)`.
    pub(super) fn instance_level_check(&mut self, id: Nid, itr: i32) -> bool {
        if self.node(id).lvl.checked >= itr {
            return self.node(id).lvl.correct;
        }
        self.node_mut(id).lvl.checked = itr;
        self.node_mut(id).lvl.params.clear();
        let instance = self.instance_data(id).clone();
        let module_name = self.name(instance.module);
        let mut correct = true;
        if !self.level_check(instance.module, itr) {
            correct = false;
        }
        for subst in &instance.substs {
            if !self.level_check(subst.expr, itr) {
                correct = false;
            }
        }
        for subst in &instance.substs {
            let (mparam, mexp) = (subst.op, subst.expr);
            self.level_check(mexp, itr);
            self.level_check(mparam, itr);
            if !self.module_is_constant(instance.module)
                && self.get_level(mexp) > self.get_level(mparam)
            {
                if self.level_check(mexp, itr) && self.level_check(mparam, itr) {
                    let text = format!(
                        "Level error in instantiating module '{module_name}':\nThe level of the expression or operator substituted for '{}' \nmust be at most {}.",
                        self.name(mparam),
                        self.get_level(mparam)
                    );
                    let location = self.tree_location(id);
                    self.errors.add_error(&location, &text);
                }
                correct = false;
            }
            if self.kind(mexp) == OP_ARG_KIND {
                let op = self.op_arg_target(mexp);
                let kind = self.kind(op);
                if (kind == USER_DEFINED_OP_KIND || kind == BUILT_IN_KIND)
                    && !self.op_def(op).is_leibniz
                {
                    let text = format!(
                        "Error in instantiating module '{module_name}':\n A non-Leibniz operator substituted for '{}'.",
                        self.name(mparam)
                    );
                    let location = self.tree_location(id);
                    self.errors.add_error(&location, &text);
                }
            }
        }
        let constraints = self.get_level_constraints(instance.module);
        let arg_constraints = self.get_arg_level_constraints(instance.module);
        for subst in &instance.substs {
            let (mparam, mexp) = (subst.op, subst.expr);
            let plevel = constraints.get(&mparam).copied();
            if let Some(plevel) = plevel {
                if self.get_level(mexp) > plevel {
                    if self.level_check(mexp, itr) {
                        let text = format!(
                            "Level error in instantiating module '{module_name}':\nThe level of the expression or operator substituted for '{}' \nmust be at most {plevel}.",
                            self.name(mparam)
                        );
                        let location = self.tree_location(id);
                        self.errors.add_error(&location, &text);
                    }
                    correct = false;
                }
            }
            let alen = self.arity(mparam);
            if alen > 0 {
                let op = self.op_arg_target(mexp);
                if self.is_op_def(op) {
                    for j in 0..alen {
                        let alevel = arg_constraints.get(&(mparam, j)).copied();
                        let op_def_level_check = self.level_check(op, itr);
                        if let Some(alevel) = alevel {
                            if self.op_def_max_level(op, j) < alevel {
                                if op_def_level_check {
                                    let shown =
                                        plevel.map_or("null".to_string(), |p| p.to_string());
                                    let text = format!(
                                        "Level error in instantiating module '{module_name}':\nThe level of the argument {j} of the operator {} \nmust be at least {shown}.",
                                        self.name(op)
                                    );
                                    let location = self.tree_location(id);
                                    self.errors.add_error(&location, &text);
                                }
                                correct = false;
                            }
                        }
                    }
                }
            }
        }
        for alp in self.get_arg_level_params(instance.module) {
            for si in &instance.substs {
                for sj in &instance.substs {
                    if alp.0 == si.op && alp.2 == sj.op {
                        let op = self.op_arg_target(si.expr);
                        let op_level_check = self.level_check(op, itr);
                        if self.is_op_def(op)
                            && self.get_level(sj.expr) > self.op_def_max_level(op, alp.1)
                        {
                            if op_level_check && self.level_check(sj.expr, itr) {
                                let text = format!(
                                    "Level error when instantiating module '{module_name}':\nThe level of the argument {} of the operator {}' \nmust be at most {}.",
                                    alp.1,
                                    self.name(si.op),
                                    self.op_def_max_level(op, alp.1)
                                );
                                let location = self.tree_location(id);
                                self.errors.add_error(&location, &text);
                            }
                            correct = false;
                        }
                    }
                }
            }
        }
        let is_constant = self.module_is_constant(instance.module);
        let sub_constraints =
            self.subst_level_constraints(instance.module, &instance.substs, is_constant, itr);
        let sub_arg_constraints =
            self.subst_arg_level_constraints(instance.module, &instance.substs, itr);
        let sub_arg_params = self.subst_arg_level_params(instance.module, &instance.substs);
        let mut added_constraints = Vec::new();
        for (param, level) in sub_constraints {
            if !instance.params.contains(&param) {
                added_constraints.push((param, level));
            }
        }
        let mut added_arg_constraints = Vec::new();
        for (key, level) in sub_arg_constraints {
            if !instance.params.contains(&key.0) {
                added_arg_constraints.push((key, level));
            }
        }
        let mut added_arg_params = Vec::new();
        for alp in sub_arg_params {
            if !instance.params.contains(&alp.0) && !instance.params.contains(&alp.2) {
                added_arg_params.push(alp);
            }
        }
        for subst in &instance.substs {
            for (param, level) in self.get_level_constraints(subst.expr) {
                if !instance.params.contains(&param) {
                    added_constraints.push((param, level));
                }
            }
        }
        for subst in &instance.substs {
            for (key, level) in self.get_arg_level_constraints(subst.expr) {
                if !instance.params.contains(&key.0) {
                    added_arg_constraints.push((key, level));
                }
            }
        }
        for subst in &instance.substs {
            for alp in self.get_arg_level_params(subst.expr) {
                if !instance.params.contains(&alp.0) && !instance.params.contains(&alp.2) {
                    added_arg_params.push(alp);
                }
            }
        }
        let lvl = &mut self.node_mut(id).lvl;
        lvl.correct = correct;
        for (param, level) in added_constraints {
            lvl.put_constraint(param, level);
        }
        for (key, level) in added_arg_constraints {
            lvl.put_arg_constraint(key, level);
        }
        lvl.arg_params.extend(added_arg_params);
        correct
    }
}
