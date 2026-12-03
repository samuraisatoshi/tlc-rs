//! A regra de nível de uma aplicação de operador: confere o nível de cada argumento contra o que o
//! operador aceita, calcula o nível do resultado e junta as restrições e os parâmetros.
//!
//! Derivado de `tla2sany/semantic/OpApplNode.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use std::collections::BTreeSet;

use crate::ast::*;
use crate::graph::*;
use crate::sema::Sema;

impl Sema {
    /// `getArg(param)`: o argumento ligado a um parâmetro formal do operador.
    fn appl_arg_for(&self, appl: Nid, param: Nid) -> Nid {
        let operator = self.op_appl(appl).operator;
        let formals = match &self.node(operator).data {
            Data::ThmOrAssumpDef(def) => def.params.clone(),
            _ => self.op_def(operator).params.clone().unwrap_or_default(),
        };
        let operands = &self.op_appl(appl).operands;
        for (i, &operand) in operands.iter().enumerate() {
            if formals.get(i) == Some(&param) {
                return operand;
            }
        }
        Nid::NULL
    }

    fn op_arg_op(&self, node: Nid) -> Option<Nid> {
        if node.is_null() {
            return None;
        }
        match &self.node(node).data {
            Data::OpArg(arg) => Some(arg.op),
            _ => None,
        }
    }

    pub(super) fn op_appl_level_check(&mut self, id: Nid, iter: i32) -> bool {
        if self.node(id).lvl.checked >= iter {
            return self.node(id).lvl.correct;
        }
        self.node_mut(id).lvl.checked = iter;
        self.node_mut(id).lvl.correct = true;
        let appl = self.op_appl(id).clone();
        // O `Location` só nasce onde o Java chama `getLocation()`, nos ramos de erro (decisão D20:
        // a classe `Location` interna "--unknown--" na primeira vez que é usada).
        let stn = self.node(id).stn.clone();
        let mut correct = true;
        for &operand in &appl.operands {
            if !operand.is_null() && !self.level_check(operand, iter) {
                correct = false;
            }
        }
        for &range in &appl.ranges {
            if !range.is_null() && !self.level_check(range, iter) {
                correct = false;
            }
        }
        self.node_mut(id).lvl.correct = correct;

        if self.is_any_def(appl.operator) {
            self.op_appl_check_defined_operator(id, &appl, iter, stn.as_ref().expect("stn"));
        } else {
            self.op_appl_check_parameter_operator(id, &appl, iter);
        }
        self.op_appl_special_forms(id, &appl);
        self.node(id).lvl.correct
    }

    /// O operador é uma definição (`this.operator instanceof AnyDefNode`).
    fn op_appl_check_defined_operator(
        &mut self,
        id: Nid,
        appl: &OpAppl,
        iter: i32,
        stn: &crate::syntax::Stn,
    ) {
        let def = appl.operator;
        let def_name = self.name(def);
        let def_ok = self.level_check(def, iter);
        let mut correct = self.node(id).lvl.correct;
        for (i, &operand) in appl.operands.iter().enumerate() {
            if operand.is_null() {
                continue;
            }
            let i32_i = i as i32;
            if self.get_level(operand) > self.any_def_max_level(def, i32_i) {
                if def_ok && self.level_check(operand, iter) {
                    let text = format!(
                        "Level error in applying operator {def_name}:\nThe level of argument {} exceeds the maximum level allowed by the operator.",
                        i + 1
                    );
                    self.errors.add_error(&stn.location(), &text);
                }
                correct = false;
            }
            let Some(arg_op) = self.op_arg_op(operand) else {
                continue;
            };
            if !self.is_any_def(arg_op) {
                continue;
            }
            self.level_check(arg_op, iter);
            let alen = self.arity(arg_op);
            for j in 0..alen {
                if self.any_def_max_level(arg_op, j) < self.any_def_min_max_level(def, i32_i, j) {
                    if def_ok && self.level_check(operand, iter) {
                        let text = format!(
                            "Level error in applying operator {def_name}:\nThe permitted level of argument {} of the operator argument {} \nmust be at least {}.",
                            j + 1,
                            i + 1,
                            self.any_def_min_max_level(def, i32_i, j)
                        );
                        self.errors.add_error(&stn.location(), &text);
                    }
                    correct = false;
                }
            }
            for (j, &other) in appl.operands.iter().enumerate() {
                for k in 0..alen {
                    if self.any_def_op_level_cond(def, i32_i, j as i32, k)
                        && self.get_level(other) > self.any_def_max_level(arg_op, k)
                    {
                        if self.level_check(operand, iter) && self.level_check(other, iter) {
                            let text = format!(
                                "Level error in applying operator {def_name}:\nThe level of argument {} exceeds the maximum level allowed by the operator.",
                                j + 1
                            );
                            self.errors.add_error(&stn.location(), &text);
                        }
                        correct = false;
                    }
                }
            }
        }
        for (i, &range) in appl.ranges.iter().enumerate() {
            if range.is_null() {
                continue;
            }
            let range_ok = self.level_check(range, iter);
            if self.get_level(range) > ACTION_LEVEL {
                if range_ok {
                    let first = appl
                        .bounded_bound_symbols
                        .as_ref()
                        .expect("símbolos limitados")[i][0];
                    let text = format!(
                        "Level error in applying operator {def_name}:\nThe level of the range for the bounded variable {} \nexceeds the maximum level allowed by the operator.",
                        self.location(first)
                    );
                    self.errors.add_error(&stn.location(), &text);
                }
                correct = false;
            }
        }
        self.node_mut(id).lvl.correct = correct;
        self.op_appl_merge_defined(id, appl, def, iter);
    }

    /// O resto de `levelCheck` para um operador definido: nível, parâmetros, restrições.
    fn op_appl_merge_defined(&mut self, id: Nid, appl: &OpAppl, def: Nid, iter: i32) {
        let operands = &appl.operands;
        let ranges = &appl.ranges;
        // nível
        let mut level = self.get_level(def);
        for (i, &operand) in operands.iter().enumerate() {
            if !operand.is_null() && self.any_def_weight(def, i as i32) == 1 {
                level = level.max(self.get_level(operand));
            }
        }
        for &range in ranges {
            level = level.max(self.get_level(range));
        }
        self.node_mut(id).lvl.level = level;

        // parâmetros
        let mut params: BTreeSet<Nid> = self.get_level_params(def);
        let mut all: BTreeSet<Nid> = self.get_all_params(def);
        let mut non_leibniz: BTreeSet<Nid> = self.get_non_leibniz_params(def);
        let arity = self.arity(def);
        let leibniz_arg = self.any_def_is_leibniz_arg(def);
        for (i, &operand) in operands.iter().enumerate() {
            if !operand.is_null() && self.any_def_weight(def, i as i32) == 1 {
                params.extend(self.get_level_params(operand));
            }
            if !operand.is_null() {
                all.extend(self.get_all_params(operand));
                non_leibniz.extend(self.get_non_leibniz_params(operand));
            }
            let index = if arity == -1 { 0 } else { i };
            if !leibniz_arg[index] {
                non_leibniz.extend(self.get_all_params(operand));
            }
        }
        for &range in ranges {
            params.extend(self.get_level_params(range));
            all.extend(self.get_all_params(range));
            non_leibniz.extend(self.get_non_leibniz_params(range));
        }
        let mut bound: BTreeSet<Nid> = BTreeSet::new();
        if let Some(unbounded) = &appl.unbounded_bound_symbols {
            bound.extend(unbounded.iter().copied());
        }
        if let Some(bounded) = &appl.bounded_bound_symbols {
            for list in bounded {
                bound.extend(list.iter().copied());
            }
        }
        for symbol in &bound {
            params.remove(symbol);
            all.remove(symbol);
            non_leibniz.remove(symbol);
        }

        // restrições de nível
        let mut constraints: Vec<(Nid, i32)> =
            self.get_level_constraints(def).into_iter().collect();
        for &operand in operands {
            if operand.is_null() {
                continue;
            }
            for (param, level) in self.get_level_constraints(operand) {
                if bound.is_empty() || !bound.contains(&param) {
                    constraints.push((param, level));
                }
            }
        }
        for &range in ranges {
            constraints.extend(self.get_level_constraints(range));
        }
        for (i, &operand) in operands.iter().enumerate() {
            let max_level = self.any_def_max_level(def, i as i32);
            if !operand.is_null() {
                for param in self.get_level_params(operand) {
                    constraints.push((param, max_level));
                }
            }
        }
        for (i, &operand) in operands.iter().enumerate() {
            let Some(arg_op) = self.op_arg_op(operand) else {
                continue;
            };
            if !self.is_any_def(arg_op) {
                continue;
            }
            self.level_check(arg_op, iter);
            let alen = self.arity(arg_op);
            for (j, &other) in operands.iter().enumerate() {
                for k in 0..alen {
                    if self.any_def_op_level_cond(def, i as i32, j as i32, k) {
                        let max_level = self.any_def_max_level(arg_op, k);
                        for param in self.get_level_params(other) {
                            constraints.push((param, max_level));
                        }
                    }
                }
            }
            if !self.any_def_is_leibniz(arg_op) {
                let arg_leibniz = self.any_def_is_leibniz_arg(arg_op);
                for (j, &other) in operands.iter().enumerate() {
                    for k in 0..alen {
                        if self.any_def_op_level_cond(def, i as i32, j as i32, k)
                            && !arg_leibniz[k as usize]
                        {
                            non_leibniz.extend(self.get_all_params(other));
                        }
                    }
                }
            }
        }
        let def_arg_params = self.get_arg_level_params(def);
        for alp in &def_arg_params {
            let arg = self.appl_arg_for(id, alp.0);
            if arg.is_null() {
                continue;
            }
            let Some(arg_def) = self.op_arg_op(arg) else {
                continue;
            };
            if self.is_any_def(arg_def) {
                self.level_check(arg_def, iter);
                let max_level = self.any_def_max_level(arg_def, alp.1);
                constraints.push((alp.2, max_level));
            }
        }

        // restrições de nível dos argumentos
        let mut arg_constraints: Vec<(ParamAndPosition, i32)> =
            self.get_arg_level_constraints(def).into_iter().collect();
        for &operand in operands {
            if !operand.is_null() {
                arg_constraints.extend(self.get_arg_level_constraints(operand));
            }
        }
        for &range in ranges {
            arg_constraints.extend(self.get_arg_level_constraints(range));
        }
        for (i, &operand) in operands.iter().enumerate() {
            let Some(arg_op) = self.op_arg_op(operand) else {
                continue;
            };
            if !self.is_param(arg_op) {
                continue;
            }
            let alen = self.arity(arg_op);
            for j in 0..alen {
                arg_constraints.push(((arg_op, j), self.any_def_min_max_level(def, i as i32, j)));
            }
            for (j, &other) in operands.iter().enumerate() {
                for k in 0..alen {
                    if self.any_def_op_level_cond(def, i as i32, j as i32, k) {
                        arg_constraints.push(((arg_op, k), self.get_level(other)));
                    }
                }
            }
        }
        for alp in &def_arg_params {
            let arg = self.appl_arg_for(id, alp.0);
            if !arg.is_null() {
                self.level_check(arg, iter);
                arg_constraints.push(((alp.0, alp.1), self.get_level(arg)));
            }
        }

        // parâmetros de argumento
        let mut arg_params: BTreeSet<ArgLevelParam> = BTreeSet::new();
        for &operand in operands {
            if operand.is_null() {
                continue;
            }
            for alp in self.get_arg_level_params(operand) {
                if bound.is_empty() || !bound.contains(&alp.2) {
                    arg_params.insert(alp);
                }
            }
        }
        for &range in ranges {
            arg_params.extend(self.get_arg_level_params(range));
        }
        for alp in &def_arg_params {
            let arg = self.appl_arg_for(id, alp.0);
            if arg.is_null() {
                let by_param = self.appl_arg_for(id, alp.2);
                if by_param.is_null() {
                    arg_params.insert(*alp);
                } else {
                    self.level_check(by_param, iter);
                    for param in self.get_level_params(by_param) {
                        arg_params.insert((alp.0, alp.1, param));
                    }
                }
            } else if let Some(arg_op) = self.op_arg_op(arg) {
                if self.is_param(arg_op) {
                    arg_params.insert((arg_op, alp.1, alp.2));
                }
            }
        }
        for (i, &operand) in operands.iter().enumerate() {
            let Some(arg_op) = self.op_arg_op(operand) else {
                continue;
            };
            if !self.is_param(arg_op) {
                continue;
            }
            let alen = self.arity(arg_op);
            for (j, &other) in operands.iter().enumerate() {
                for k in 0..alen {
                    if self.any_def_op_level_cond(def, i as i32, j as i32, k) {
                        for param in self.get_level_params(other) {
                            arg_params.insert((arg_op, k, param));
                        }
                    }
                }
            }
        }

        let lvl = &mut self.node_mut(id).lvl;
        lvl.params.extend(params);
        lvl.all_params.extend(all);
        lvl.non_leibniz_params.extend(non_leibniz);
        for (param, level) in constraints {
            lvl.put_constraint(param, level);
        }
        for (key, level) in arg_constraints {
            lvl.put_arg_constraint(key, level);
        }
        lvl.arg_params = arg_params;
    }

    /// O operador é um parâmetro (declaração ou parâmetro formal): o resultado depende dele.
    fn op_appl_check_parameter_operator(&mut self, id: Nid, appl: &OpAppl, iter: i32) {
        let operator = appl.operator;
        self.level_check(operator, iter);
        let mut level = self.get_level(operator);
        for &operand in &appl.operands {
            self.level_check(operand, iter);
            level = level.max(self.get_level(operand));
        }
        let mut params = BTreeSet::new();
        params.insert(operator);
        let mut all = self.node(id).lvl.all_params.clone();
        all.insert(operator);
        let mut non_leibniz = self.node(id).lvl.non_leibniz_params.clone();
        let mut constraints = Vec::new();
        let mut arg_constraints: Vec<(ParamAndPosition, i32)> = Vec::new();
        let mut arg_params = BTreeSet::new();
        for (i, &operand) in appl.operands.iter().enumerate() {
            params.extend(self.get_level_params(operand));
            all.extend(self.get_all_params(operand));
            non_leibniz.extend(self.get_non_leibniz_params(operand));
            constraints.extend(self.get_level_constraints(operand));
            arg_constraints.push(((operator, i as i32), self.get_level(operand)));
            arg_constraints.extend(self.get_arg_level_constraints(operand));
            for param in self.get_level_params(operand) {
                arg_params.insert((operator, i as i32, param));
            }
            arg_params.extend(self.get_arg_level_params(operand));
        }
        let lvl = &mut self.node_mut(id).lvl;
        lvl.level = level;
        lvl.params = params;
        lvl.all_params = all;
        lvl.non_leibniz_params = non_leibniz;
        lvl.constraints.clear();
        for (param, level) in constraints {
            lvl.put_constraint(param, level);
        }
        lvl.arg_constraints.clear();
        for (key, level) in arg_constraints {
            lvl.put_arg_constraint(key, level);
        }
        lvl.arg_params = arg_params;
    }

    /// As checagens de forma de `[]`, `<>`, `~>`, `-+->`, conjunções e quantificadores temporais.
    fn op_appl_special_forms(&mut self, id: Nid, appl: &OpAppl) {
        let name = self.name(appl.operator);
        let stn = self.node(id).stn.as_ref().expect("stn").clone();
        let args = &appl.operands;
        let level = self.node(id).lvl.level;
        if &*name == "[]" {
            let arg = args[0];
            if self.get_level(arg) == ACTION_LEVEL && self.kind(arg) == OP_APPL_KIND {
                let inner = self.name(self.op_appl(arg).operator);
                if &*inner != "$SquareAct" {
                    self.errors
                        .add_error(&stn.location(), "[] followed by action not of form [A]_v.");
                }
            }
        }
        if &*name == "<>" {
            let arg = args[0];
            if self.get_level(arg) == ACTION_LEVEL && self.kind(arg) == OP_APPL_KIND {
                let inner = self.name(self.op_appl(arg).operator);
                if &*inner != "$AngleAct" {
                    self.errors.add_error(
                        &stn.location(),
                        "<> followed by action not of form <<A>>_v.",
                    );
                }
            }
        }
        if (&*name == "~>" || &*name == "-+->")
            && (self.get_level(args[0]) == ACTION_LEVEL || self.get_level(args[1]) == ACTION_LEVEL)
        {
            self.errors.add_error(
                &stn.location(),
                "Action used where only temporal formula or state predicate allowed.",
            );
        }
        if ["\\land", "\\lor", "=>", "\\equiv", "$ConjList", "$DisjList"].contains(&&*name) {
            let mut has_temporal = false;
            let mut has_action = false;
            for &arg in args {
                has_temporal = has_temporal || self.get_level(arg) == TEMPORAL_LEVEL;
                has_action = has_action || self.get_level(arg) == ACTION_LEVEL;
            }
            if has_temporal && has_action {
                let prefix = match &*name {
                    "$ConjList" => "Conjunction list",
                    "$DisjList" => "Disjunction list",
                    other => other,
                };
                let text = format!("{prefix} has both temporal formula and action as arguments.");
                self.errors.add_error(&stn.location(), &text);
            }
        }
        if level == TEMPORAL_LEVEL && (&*name == "$BoundedExists" || &*name == "$BoundedForall") {
            for &range in &appl.ranges {
                if self.get_level(range) == ACTION_LEVEL {
                    let range_location = self.tree_location(range);
                    self.errors.add_error(
                        &range_location,
                        "Action-level bound of quantified temporal formula.",
                    );
                }
            }
        }
    }
}
