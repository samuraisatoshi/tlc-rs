//! A regra de nível de um módulo: as seções recursivas (duas passadas), os módulos internos, as
//! definições, os teoremas e as declarações, e o `isConstant`.
//!
//! Derivado de `tla2sany/semantic/ModuleNode.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use std::collections::BTreeSet;

use crate::ast::*;
use crate::graph::*;
use crate::sema::Sema;

impl Sema {
    /// `ModuleNode.levelCheck`.
    pub(super) fn module_level_check(&mut self, id: Nid, iter: i32) -> bool {
        if self.node(id).lvl.checked >= iter {
            return self.node(id).lvl.correct;
        }
        self.node_mut(id).lvl.checked = iter;
        self.level_check_recursive_sections(id);

        self.node_mut(id).lvl.correct = true;
        let mut correct = true;
        for module in self.inner_modules(id) {
            if !self.level_check(module, 1) {
                correct = false;
            }
        }
        let op_defs = self.module_op_defs(id);
        for &def in &op_defs {
            if !self.level_check(def, 1) {
                correct = false;
            }
        }
        for def in self.module_thm_or_ass_defs(id) {
            if !self.level_check(def, 1) {
                correct = false;
            }
        }
        let top_level = self.module(id).top_level.clone();
        for &node in &top_level {
            if !self.level_check(node, 1) {
                correct = false;
            }
        }
        self.node_mut(id).lvl.correct = correct;

        let decls = self.constant_decls(id);
        {
            let lvl = &mut self.node_mut(id).lvl;
            for &decl in &decls {
                lvl.params.insert(decl);
                lvl.all_params.insert(decl);
            }
        }
        if !self.module_is_constant(id) {
            for &decl in &decls {
                self.node_mut(id).lvl.put_constraint(decl, CONSTANT_LEVEL);
            }
        }
        for &def in &op_defs {
            let constraints = self.get_level_constraints(def);
            self.put_all_constraints(id, &constraints);
            let arg_constraints = self.get_arg_level_constraints(def);
            self.put_all_arg_constraints(id, &arg_constraints);
            let formals: BTreeSet<Nid> = self
                .op_def(def)
                .params
                .clone()
                .unwrap_or_default()
                .into_iter()
                .collect();
            for alp in self.get_arg_level_params(def) {
                if !(formals.contains(&alp.0) || formals.contains(&alp.2)) {
                    self.node_mut(id).lvl.arg_params.insert(alp);
                }
            }
        }
        for &node in &top_level {
            let constraints = self.get_level_constraints(node);
            self.put_all_constraints(id, &constraints);
            let arg_constraints = self.get_arg_level_constraints(node);
            self.put_all_arg_constraints(id, &arg_constraints);
            let arg_params = self.get_arg_level_params(node);
            self.node_mut(id).lvl.arg_params.extend(arg_params);
        }
        self.node(id).lvl.correct
    }

    /// As definições de uma seção `RECURSIVE` são checadas juntas: primeiro com os argumentos
    /// supostos de nível ação, depois com o nível máximo da seção.
    fn level_check_recursive_sections(&mut self, module: Nid) {
        let defs = self.module(module).op_defs_in_recursive_section.clone();
        let mut first = 0;
        while first < defs.len() {
            let mut next = first;
            let section = self.op_def(defs[next]).recursive_section;
            let mut not_done = true;
            while not_done {
                let current = defs[next];
                if self.op_def(current).in_recursive {
                    self.node_mut(current).lvl.checked = 1;
                    let count = self.arity(current).max(0) as usize;
                    let def = self.op_def_mut(current);
                    for i in 0..count {
                        def.max_levels[i] = ACTION_LEVEL;
                        def.weights[i] = 1;
                    }
                } else {
                    self.node_mut(current).lvl.checked = 0;
                }
                next += 1;
                if next < defs.len() {
                    not_done = self.op_def(defs[next]).recursive_section == section;
                } else {
                    not_done = false;
                }
            }
            let mut max_level = CONSTANT_LEVEL;
            let mut level_params: BTreeSet<Nid> = BTreeSet::new();
            let mut all_params: BTreeSet<Nid> = BTreeSet::new();
            for &current in &defs[first..next] {
                if self.op_def(current).in_recursive {
                    self.node_mut(current).lvl.checked = 0;
                }
                self.level_check(current, 1);
                if self.op_def(current).in_recursive {
                    for j in 0..self.arity(current).max(0) as usize {
                        if self.op_def(current).max_levels[j] < ACTION_LEVEL {
                            let text = format!(
                                "Argument {} of recursive operator {} is primed",
                                j + 1,
                                self.name(current)
                            );
                            let location = self.tree_location(current);
                            self.errors.add_error(&location, &text);
                        }
                    }
                    max_level = max_level.max(self.node(current).lvl.level);
                    level_params.extend(self.node(current).lvl.params.iter().copied());
                    all_params.extend(self.node(current).lvl.all_params.iter().copied());
                }
            }
            for &current in &defs[first..next] {
                if self.op_def(current).in_recursive {
                    self.node_mut(current).lvl.checked = 2;
                }
                let lvl = &mut self.node_mut(current).lvl;
                lvl.level = lvl.level.max(max_level);
                lvl.params.extend(level_params.iter().copied());
                lvl.all_params.extend(all_params.iter().copied());
            }
            for &current in &defs[first..next] {
                if self.op_def(current).in_recursive {
                    self.node_mut(current).lvl.checked = 1;
                }
                self.level_check(current, 2);
            }
            first = next;
        }
    }

    /// `ModuleNode.isConstant()`: sem variáveis e com todo corpo e teorema de nível constante.
    pub fn module_is_constant(&mut self, id: Nid) -> bool {
        if !self.variable_decls(id).is_empty() {
            return false;
        }
        self.level_check(id, 1);
        for def in self.module_op_defs(id) {
            if self.kind(def) != MODULE_INSTANCE_KIND {
                let body = self.op_def(def).body;
                if self.get_level(body) != CONSTANT_LEVEL {
                    return false;
                }
            }
        }
        let theorems = self.module(id).theorems.clone();
        for theorem in theorems {
            if self.get_level(theorem) != CONSTANT_LEVEL {
                return false;
            }
        }
        true
    }
}
