//! A contabilidade das definições recursivas (`RECURSIVE`): quantas foram declaradas e ainda não
//! definidas em cada nível de `LET`, e os campos de seção recursiva dos `OpDefNode`.
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use tla_syntax::parser::kinds as k;

use super::{us_of, GenResult, Generator};
use crate::ast::*;
use crate::graph::*;
use crate::syntax::Stn;

impl Generator<'_> {
    /// `processRecursive(tn, cm)`.
    pub(crate) fn process_recursive(&mut self, tn: &Stn, cm: Nid) {
        let children = tn.heirs();
        if self.unresolved_sum == 0 {
            self.recursive_section_count += 1;
        }
        let declared = (children.len() / 2) as i32;
        self.unresolved_cnt[self.cur_level] += declared;
        self.unresolved_sum += declared;
        let mut i = 1;
        while i < children.len() {
            let decl = &children[i];
            let odn = self.build_parameter(decl, CONSTANT_DECL_KIND, CONSTANT_LEVEL, cm, false);
            let arity = self.s.arity(odn).max(0) as usize;
            let params = (0..arity)
                .map(|_| {
                    // `new FormalParamNode(null, 0, null, null, cm)`: o nome nulo de Java
                    self.s
                        .new_formal_param(&Us::from("null"), 0, None, None, cm)
                })
                .collect();
            let name = self.s.name(odn);
            let node = self.start_op_def_node(&name, decl, params, false, cm);
            self.s.module_mut(cm).recursive_op_def_nodes.push(node);
            i += 2;
        }
    }

    /// `unresolvedCnt[curLevel] = 0`: o vetor de Java tem `MaxLetInLevel` posições, e `curLevel`
    /// chega a `MaxLetInLevel`; a mensagem "LETs nested more than" nunca é alcançada.
    pub(crate) fn reset_unresolved_cnt(&mut self) {
        let length = self.unresolved_cnt.len();
        assert!(
            self.cur_level < length,
            "ArrayIndexOutOfBoundsException: Index {} out of bounds for length {length}",
            self.cur_level
        );
        self.unresolved_cnt[self.cur_level] = 0;
    }

    /// `startOpDefNode(us, tn, kind, params, localness, oModNode, st)`.
    pub(crate) fn start_op_def_node(
        &mut self,
        name: &Us,
        tn: &Stn,
        params: Vec<Nid>,
        local: bool,
        module: Nid,
    ) -> Nid {
        let odn = self.s.new_op_def(
            name,
            USER_DEFINED_OP_KIND,
            Some(params),
            local,
            Nid::NULL,
            module,
            Some(&self.st),
            tn.clone(),
            false,
            Nid::NULL,
        );
        self.s.module_mut(module).recursive_decls.push(odn);
        let section = self.recursive_section_count;
        let level = self.cur_level as i32;
        let def = self.s.op_def_mut(odn);
        def.let_in_level = level;
        def.in_recursive = true;
        def.in_recursive_section = true;
        def.recursive_section = section;
        self.s
            .module_mut(module)
            .op_defs_in_recursive_section
            .push(odn);
        odn
    }

    /// `endOpDefNode(nd, exp, stn)`.
    pub(crate) fn end_op_def_node(&mut self, nd: Nid, exp: Nid, stn: &Stn) {
        let node = self.s.node_mut(nd);
        node.stn = Some(stn.clone());
        let in_recursive = {
            let def = self.s.op_def_mut(nd);
            def.is_defined = true;
            def.body = exp;
            def.in_recursive
        };
        if in_recursive {
            self.unresolved_cnt[self.cur_level] -= 1;
            self.unresolved_sum -= 1;
            if self.unresolved_sum < 0 {
                panic!(
                    "WrongInvocationException: Defined more recursive operators than were declared in RECURSIVE statements."
                );
            }
        }
    }

    /// `setOpDefNodeRecursionFields(odn, cm)`.
    pub(crate) fn set_op_def_node_recursion_fields(&mut self, odn: Nid, cm: Nid) {
        let level = self.cur_level as i32;
        self.s.op_def_mut(odn).let_in_level = level;
        if self.unresolved_sum > 0 {
            let section = self.recursive_section_count;
            let open = self.unresolved_cnt[self.cur_level] > 0;
            let def = self.s.op_def_mut(odn);
            def.recursive_section = section;
            def.in_recursive_section = open;
            self.s.module_mut(cm).op_defs_in_recursive_section.push(odn);
        }
    }

    /// `checkIfInRecursiveSection(tn, type)`.
    pub(crate) fn check_if_in_recursive_section(&mut self, tn: &Stn, what: &str) {
        if self.unresolved_sum > 0 {
            self.error(
                tn,
                &format!("{what} may not appear within a recursive definition section."),
            );
        }
    }

    /// `checkForUndefinedRecursiveOps(cm)`.
    pub(crate) fn check_for_undefined_recursive_ops(&mut self, cm: Nid) {
        if self.unresolved_cnt[self.cur_level] <= 0 {
            return;
        }
        let level = self.cur_level as i32;
        let declared = self.s.module(cm).recursive_decls.clone();
        for odn in declared {
            let (letin, in_recursive, defined) = {
                let def = self.s.op_def(odn);
                (def.let_in_level, def.in_recursive, def.is_defined)
            };
            if letin == level && in_recursive && !defined {
                let location = self.s.tree_location(odn);
                let text = format!(
                    "Symbol {} declared in RECURSIVE statement but not defined.",
                    self.s.name(odn)
                );
                self.s.errors.add_error(&location, &text);
            }
        }
        self.unresolved_sum -= self.unresolved_cnt[self.cur_level];
    }

    /// `buildParameter(treeNode, declKind, declLevel, cm, declare)`.
    pub(crate) fn build_parameter(
        &mut self,
        tree_node: &Stn,
        decl_kind: i32,
        decl_level: i32,
        cm: Nid,
        declare: bool,
    ) -> Nid {
        let ss = tree_node.heirs();
        let (name, arity) = if tree_node.is_kind(k::N_IdentDecl) {
            (Some(us_of(&ss[0])), (ss.len() as i32 - 1) / 2)
        } else if tree_node.is_kind(k::N_PrefixDecl) {
            (Some(us_of(&ss[0])), 1)
        } else if tree_node.is_kind(k::N_InfixDecl) {
            (Some(us_of(&ss[1])), 2)
        } else if tree_node.is_kind(k::N_PostfixDecl) {
            (Some(us_of(&ss[1])), 1)
        } else {
            let text = format!("Unknown parameter declaration `{}'.", tree_node.image());
            self.error(tree_node, &text);
            (None, 0)
        };
        let name = name.expect("NullPointerException: declaração de parâmetro desconhecida");
        let name = Us::from(tla_syntax::parser::resolve_synonym(&name));
        let table = if declare { Some(&self.st) } else { None };
        self.s.new_op_decl(
            &name,
            decl_kind,
            decl_level,
            arity,
            cm,
            table,
            tree_node.clone(),
        )
    }

    /// `processVariables(treeNodes, cm)`.
    pub(crate) fn process_variables(&mut self, tree_nodes: &[Stn], cm: Nid) {
        let mut i = 1;
        while i < tree_nodes.len() {
            let name = us_of(&tree_nodes[i]);
            if &*name == "@" {
                self.error(&tree_nodes[i], "Attempted to declare '@' as a variable.");
            }
            self.s.new_op_decl(
                &name,
                VARIABLE_DECL_KIND,
                1,
                0,
                cm,
                Some(&self.st),
                tree_nodes[i].clone(),
            );
            i += 2;
        }
    }

    /// `processParameters(treeNodes, cm)`.
    pub(crate) fn process_parameters(&mut self, tree_nodes: &[Stn], cm: Nid) {
        let mut i = 1;
        while i < tree_nodes.len() {
            if &*us_of(&tree_nodes[i]) == "@" {
                self.error(&tree_nodes[i], "Attempted to declare '@' as a constant.");
            }
            self.build_parameter(&tree_nodes[i], CONSTANT_DECL_KIND, CONSTANT_LEVEL, cm, true);
            i += 2;
        }
    }

    /// `processExtendsList(treeNodes, cm)`.
    pub(crate) fn process_extends_list(&mut self, tree_nodes: &[Stn], cm: Nid) -> GenResult<()> {
        let mut extendees = Vec::new();
        let mut i = 1;
        while i < tree_nodes.len() {
            let id = us_of(&tree_nodes[i]);
            let mut extendee = self.st.resolve_module(self.s, &id).unwrap_or(Nid::NULL);
            if extendee.is_null() {
                extendee = self.s.modules.module(&id).unwrap_or(Nid::NULL);
                if extendee.is_null() {
                    let text = format!("Could not find module {id}");
                    self.abort_soft(&tree_nodes[i], &text);
                }
            }
            extendees.push(extendee);
            match self.module_context(&id) {
                Some(context) => {
                    let into = self.st.context();
                    self.s.merge_extend_context(into, context);
                }
                None => {
                    let text = format!("Couldn't find context for module `{id}'.");
                    self.error(&tree_nodes[i], &text);
                }
            }
            self.s.copy_extendee_lists(cm, extendee);
            i += 2;
        }
        self.s.create_extendee_array(cm, extendees);
        Ok(())
    }
}
