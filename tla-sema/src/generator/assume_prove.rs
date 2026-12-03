//! `ASSUME ... PROVE ...` aninhados, as declarações `NEW`, os rótulos de subexpressão e as
//! checagens de acesso a eles de fora do escopo de uma declaração.
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use tla_syntax::parser::kinds as k;

use super::{us_of, GenResult, Generator};
use crate::ast::*;
use crate::graph::*;
use crate::syntax::Stn;

impl Generator<'_> {
    /// `noLabelsAllowed()`: dentro do escopo de uma declaração de `ASSUME` aninhado.
    pub(crate) fn no_labels_allowed(&self) -> bool {
        (2..=self.assume_prove_depth).any(|depth| self.in_scope_of_ap_decl[depth])
    }

    /// `illegalLabelRef(ln, stn)`.
    pub(crate) fn illegal_label_ref(&mut self, label: Nid, stn: &Stn) -> GenResult<bool> {
        let (goal, clause) = match &self.s.node(label).data {
            Data::Label(l) => (l.goal, l.goal_clause),
            other => panic!("ClassCastException: {other:?} não é LabelNode"),
        };
        if goal.is_null() {
            return Ok(false);
        }
        let body = self.s.thm_body(goal);
        if body.is_null() || self.s.kind(body) != ASSUME_PROVE_KIND {
            let location = stn.location();
            self.s.errors.add_abort(
                &location,
                "Internal error: Expecting label to be in AssumeProveNode, but it's not.",
                true,
            )?;
        }
        let ap = self.s.assume_prove(body);
        let suffices = self.s.thm_def(goal).suffices;
        Ok(ap.in_scope_of_decl[clause as usize] && suffices == ap.in_proof)
    }

    /// `illegalAPPosRef(ap, pos)`.
    pub(crate) fn illegal_ap_pos_ref(&mut self, ap: Nid, pos: usize) -> bool {
        let data = self.s.assume_prove(ap);
        let goal = data.goal;
        let in_scope = data.in_scope_of_decl[pos - 1];
        let in_proof = data.in_proof;
        in_scope && (goal.is_null() || self.s.thm_def(goal).suffices == in_proof)
    }

    /// `inScopeOfAPDecl[depth] = value`: o vetor de Java tem `maxAPDepth` posições.
    fn set_in_scope_of_ap_decl(&mut self, depth: usize, value: bool) {
        let length = self.in_scope_of_ap_decl.len();
        assert!(
            depth < length,
            "ArrayIndexOutOfBoundsException: Index {depth} out of bounds for length {length}"
        );
        self.in_scope_of_ap_decl[depth] = value;
    }

    /// `generateAssumeProve(treeNode, cm)`.
    pub(crate) fn generate_assume_prove(&mut self, tree_node: &Stn, cm: Nid) -> GenResult<Nid> {
        let goal = if self.assume_prove_depth == 0 {
            self.current_goal
        } else {
            Nid::NULL
        };
        self.assume_prove_depth += 1;
        let depth = self.assume_prove_depth;
        let apn = self.s.new_assume_prove(tree_node.clone(), goal);
        let children = tree_node.heirs();
        let count = children.len();
        assert!(
            count.is_multiple_of(2),
            "WrongInvocationException: AssumeProve has odd number of children"
        );
        let assumptions = (count - 2) / 2;
        let prove_string = children[count - 2].image();
        let is_box = children[0].image() == "[]ASSUME";
        if is_box {
            if prove_string != "[]PROVE" {
                self.error(&children[0], "[]ASSUME matched by PROVE instead of []PROVE");
            }
        } else if prove_string != "PROVE" {
            self.error(&children[0], "ASSUME matched by []PROVE instead of PROVE");
        }
        {
            let data = self.s.assume_prove_mut(apn);
            data.is_box = is_box;
            data.assumes = vec![Nid::NULL; assumptions];
            data.in_scope_of_decl = vec![false; assumptions + 1];
        }
        self.set_in_scope_of_ap_decl(depth, false);
        if depth != 1 {
            let context = self.new_context();
            self.st.push_context(context);
        }
        let marker = Us::from("$$InAssume");
        if is_box {
            if self.st.resolve_symbol(self.s, &marker).is_some() {
                self.error(
                    &children[0],
                    "[]ASSUME used within the scope of an ordinary ASSUME's assumptions",
                );
            }
        } else if self.st.resolve_symbol(self.s, &marker).is_none() {
            self.st.add_symbol(self.s, &marker, self.in_assume_dummy);
        }
        if depth == 1 {
            self.current_goal_clause = 0;
        }
        for i in 0..assumptions {
            {
                let data = self.s.assume_prove_mut(apn);
                data.in_scope_of_decl[i + 1] = data.in_scope_of_decl[i];
            }
            let tn = &children[2 * i + 1];
            let node = match tn.kind() {
                k::N_AssumeProve => self.generate_assume_prove(tn, cm)?,
                k::N_NewSymb => {
                    let node = self.generate_new_symb(tn, cm)?;
                    self.s.assume_prove_mut(apn).in_scope_of_decl[i + 1] = true;
                    self.set_in_scope_of_ap_decl(depth, true);
                    node
                }
                _ => self.generate_expression_or_lap(tn, cm, true)?,
            };
            self.s.assume_prove_mut(apn).assumes[i] = node;
            if depth == 1 {
                self.current_goal_clause += 1;
            }
        }
        let prove = self.generate_expression(&children[count - 1], cm)?;
        self.s.assume_prove_mut(apn).prove = prove;
        if depth != 1 {
            self.st.pop_context();
        }
        self.assume_prove_depth -= 1;
        Ok(apn)
    }

    /// `generateNewSymb(treeNode, cm)`.
    fn generate_new_symb(&mut self, tree_node: &Stn, cm: Nid) -> GenResult<Nid> {
        let children = tree_node.heirs();
        let count = children.len();
        let mut set = Nid::NULL;
        if children[count - 2].kind() == k::IN {
            set = self.generate_expression(&children[count - 1], cm)?;
        }
        let mut i = usize::from(children[0].kind() == k::NEW);
        let (decl_kind, decl_level) = match children[i].kind() {
            k::CONSTANT => (NEW_CONSTANT_KIND, CONSTANT_LEVEL),
            k::VARIABLE => (NEW_VARIABLE_KIND, VARIABLE_LEVEL),
            k::STATE => (NEW_STATE_KIND, VARIABLE_LEVEL),
            k::ACTION => (NEW_ACTION_KIND, ACTION_LEVEL),
            k::TEMPORAL => (NEW_TEMPORAL_KIND, TEMPORAL_LEVEL),
            _ => {
                i = 0;
                (NEW_CONSTANT_KIND, CONSTANT_LEVEL)
            }
        };
        let decl = self.build_parameter(&children[i + 1], decl_kind, decl_level, cm, true);
        Ok(self.s.new_new_symb(decl, set, tree_node.clone()))
    }

    /// `generateLabel(stn, cm)`.
    pub(crate) fn generate_label(&mut self, stn: &Stn, cm: Nid) -> GenResult<Nid> {
        if !self.in_op_def_node() {
            self.error(stn, "Label not in definition or proof step.");
            return Ok(self.null_label);
        }
        if self.no_labels_allowed() {
            self.error(
                stn,
                "Label not allowed within scope of declaration in nested ASSUME/PROVE.",
            );
            return Ok(self.null_label);
        }
        if !(self.exc_stack.is_empty() || self.exc_spec_stack.is_empty()) {
            self.error(stn, "Labels inside EXCEPT clauses are not yet implemented.");
            return Ok(self.null_label);
        }
        let label_children = stn.heirs();
        self.push_ls();
        let mut is_assume_prove = false;
        let body = if label_children[2].kind() == k::N_AssumeProve {
            is_assume_prove = true;
            self.generate_assume_prove(&label_children[2], cm)?
        } else {
            self.generate_expression(&label_children[2], cm)?
        };
        let labels = self.pop_label_node_set();
        let name: Us;
        let mut params: Vec<Nid> = Vec::new();
        if label_children[0].kind() == k::N_GeneralId {
            name = us_of(&label_children[0].heirs()[1]);
        } else {
            assert!(
                label_children[0].kind() == k::N_OpApplication,
                "WrongInvocationException: Label has unexpected syntax tree kind."
            );
            let appl = label_children[0].heirs();
            name = us_of(&appl[0].heirs()[1]);
            let args = appl[1].heirs();
            let count = (args.len() - 1) / 2;
            for i in 0..count {
                let arg_syntax = &args[2 * i + 1];
                let arg_name = us_of(&arg_syntax.heirs()[1]);
                let node = self
                    .st
                    .resolve_symbol(self.s, &arg_name)
                    .filter(|&n| matches!(self.s.node(n).data, Data::FormalParam(_)));
                let arg = match node {
                    Some(arg) => arg,
                    None => {
                        let text = format!("Illegal parameter {arg_name} of label `{name}'.");
                        self.error(arg_syntax, &text);
                        self.s
                            .new_formal_param(&arg_name, 0, Some(arg_syntax.clone()), None, cm)
                    }
                };
                params.push(arg);
            }
        }
        let goal = self.current_goal;
        let clause = self.current_goal_clause;
        let label = self.s.new_label(
            stn.clone(),
            &name,
            params,
            goal,
            clause,
            body,
            is_assume_prove,
        );
        if let Data::Label(data) = &mut self.s.node_mut(label).data {
            data.labels = labels;
        }
        let _ = self.formal_params_equal(label);
        if !self.add_label_node_to_set(label) {
            let text = format!("Duplicate label `{name}'.");
            self.error(stn, &text);
        }
        Ok(label)
    }
}
