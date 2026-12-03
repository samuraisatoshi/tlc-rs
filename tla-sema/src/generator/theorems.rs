//! `THEOREM`, `ASSUME`, `USE`/`HIDE` e as provas de uma linha (`BY`, `OBVIOUS`, `OMITTED`).
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use tla_syntax::parser::kinds as k;

use super::{us_of, GenResult, Generator};
use crate::ast::*;
use crate::graph::*;
use crate::syntax::Stn;

impl Generator<'_> {
    /// `processTheorem(stn, cm)`.
    pub(crate) fn process_theorem(&mut self, stn: &Stn, cm: Nid) -> GenResult<()> {
        let heirs = stn.heirs();
        let mut body_index = heirs.len() - 1;
        let has_proof = heirs[body_index].kind() == k::N_Proof
            || heirs[body_index].kind() == k::N_TerminalProof;
        if has_proof {
            body_index -= 1;
        }
        let mut tadn = Nid::NULL;
        if body_index > 1 {
            self.push_ls();
            let name = us_of(&heirs[1]);
            tadn = self.s.new_thm_or_assump_placeholder(&name, stn.clone());
        }
        let zero = stn
            .zero()
            .expect("NullPointerException: THEOREM sem filhos");
        let is_assume_prove = zero[body_index].is_kind(k::N_AssumeProve);
        let body;
        if is_assume_prove {
            self.current_goal = tadn;
            let context = self.new_context();
            self.st.push_context(context);
            body = self.generate_assume_prove(&heirs[body_index], cm)?;
            self.current_goal = Nid::NULL;
        } else {
            body = self.generate_expression(&heirs[body_index], cm)?;
        }
        if body_index > 1 {
            let mut assume_context = None;
            if is_assume_prove {
                assume_context = Some(self.st.context());
                self.st.pop_context();
            }
            self.s
                .thm_or_assump_construct(tadn, true, body, cm, Some(&self.st), None);
            let labels = self.pop_label_node_set();
            self.s.thm_def_mut(tadn).labels = labels;
            self.s.append_def(cm, tadn);
            if let Some(context) = assume_context {
                self.st.push_context(context);
            }
        }
        let mut proof = Nid::NULL;
        if has_proof {
            proof = self.generate_proof(&heirs[body_index + 1], cm)?;
        }
        if is_assume_prove {
            self.st.pop_context();
            self.s.assume_prove_mut(body).in_proof = false;
        }
        self.s.add_theorem(cm, stn.clone(), body, proof, tadn);
        Ok(())
    }

    /// `processAssumption(stn, cm)`.
    pub(crate) fn process_assumption(&mut self, stn: &Stn, cm: Nid) -> GenResult<()> {
        let heirs = stn.heirs();
        let last = heirs.len() - 1;
        if last > 1 {
            self.push_ls();
        }
        let expr = self.generate_expression(&heirs[last], cm)?;
        let mut tadn = Nid::NULL;
        if last > 1 {
            let name = us_of(&heirs[1]);
            tadn = self.s.new_thm_or_assump_def(
                &name,
                false,
                expr,
                cm,
                Some(&self.st),
                stn.clone(),
                None,
                Nid::NULL,
                Nid::NULL,
            );
            let labels = self.pop_label_node_set();
            self.s.thm_def_mut(tadn).labels = labels;
            self.s.append_def(cm, tadn);
        }
        self.s.add_assumption(cm, stn.clone(), expr, tadn);
        Ok(())
    }

    /// `UseOrHideNode.factCheck()`.
    pub(crate) fn use_or_hide_fact_check(&mut self, node: Nid) -> GenResult<()> {
        if self.s.kind(node) == USE_KIND {
            return Ok(());
        }
        let facts = match &self.s.node(node).data {
            Data::UseOrHide(u) => u.facts.clone(),
            other => panic!("ClassCastException: {other:?} não é UseOrHideNode"),
        };
        for fact in facts {
            if self.s.kind(fact) == OP_APPL_KIND {
                let operator = self.s.op_appl(fact).operator;
                if self.s.kind(operator) != THM_OR_ASSUMP_DEF_KIND {
                    let location = self.s.tree_location(fact);
                    self.s.errors.add_error(
                        &location,
                        "The only expression allowed as a fact in a HIDE is \nthe name of a theorem, assumption, or step.",
                    );
                }
            }
        }
        Ok(())
    }

    /// `facts.length + defs.length` de um `UseOrHideNode`.
    pub(crate) fn use_or_hide_size(&self, node: Nid) -> usize {
        match &self.s.node(node).data {
            Data::UseOrHide(u) => u.facts.len() + u.defs.len(),
            other => panic!("ClassCastException: {other:?} não é UseOrHideNode"),
        }
    }

    /// Um módulo nomeado numa lista de fatos ou definições de `USE`/`HIDE`/`BY`.
    fn use_module_reference(&mut self, name_node: &Stn, cm: Nid) -> Option<Nid> {
        let module_id = us_of(name_node);
        let mut module = self.st.resolve_module(self.s, &module_id);
        if module.is_none() && module_id == self.s.name(cm) {
            module = Some(cm);
        }
        if module.is_none() {
            let text = format!("Module `{module_id}' used without being extended or instantiated.");
            self.error(name_node, &text);
        }
        module
    }

    /// `generateUseOrHide(stn, cm)`.
    pub(crate) fn generate_use_or_hide(&mut self, stn: &Stn, cm: Nid) -> GenResult<Nid> {
        let heirs = stn.heirs();
        let kind = if heirs[0].kind() == k::HIDE {
            HIDE_KIND
        } else {
            USE_KIND
        };
        let mut next = 1;
        if heirs[0].kind() == k::PROOF {
            next += 1;
        }
        if next >= heirs.len() {
            self.error(stn, "Empty BY, USE, or HIDE");
            return Ok(self
                .s
                .new_use_or_hide(kind, stn.clone(), Vec::new(), Vec::new(), false));
        }
        let mut is_only = false;
        if heirs[next].kind() == k::ONLY {
            is_only = true;
            next += 1;
        }
        let mut facts: Vec<Nid> = Vec::new();
        while next < heirs.len() && heirs[next].kind() != k::DF {
            if heirs[next].kind() == k::MODULE {
                next += 1;
                if let Some(module) = self.use_module_reference(&heirs[next], cm) {
                    facts.push(module);
                }
            } else if heirs[next].kind() == k::N_GeneralId {
                let selector = self.gen_id_to_selector(&heirs[next])?;
                facts.push(self.selector_to_node(&selector, 0, true, false, cm)?);
            } else if heirs[next].kind() == k::N_AssumeProve {
                facts.push(self.generate_assume_prove(&heirs[next], cm)?);
            } else {
                facts.push(self.generate_expression(&heirs[next], cm)?);
            }
            next += 1;
            if next < heirs.len() && heirs[next].kind() == k::COMMA {
                next += 1;
            }
        }
        let mut defs: Vec<Nid> = Vec::new();
        if next < heirs.len() {
            next += 1;
            while next < heirs.len() {
                if heirs[next].kind() == k::MODULE {
                    next += 1;
                    if let Some(module) = self.use_module_reference(&heirs[next], cm) {
                        defs.push(module);
                    }
                } else {
                    let selector = self.gen_id_to_selector(&heirs[next])?;
                    let found = self.selector_to_node(&selector, -1, false, true, cm)?;
                    let acceptable = self.s.is_op_def(found)
                        || (matches!(self.s.node(found).data, Data::ThmOrAssumpDef(_))
                            && !self.s.name(found).starts_with('<'));
                    if acceptable {
                        defs.push(found);
                    } else {
                        self.error(
                            &heirs[next],
                            "DEF clause entry should describe a defined operator.",
                        );
                    }
                }
                next += 1;
                if next < heirs.len() && heirs[next].kind() == k::COMMA {
                    next += 1;
                }
            }
        }
        Ok(self
            .s
            .new_use_or_hide(kind, stn.clone(), facts, defs, is_only))
    }

    /// `generateLeafProof(stn, cm)`: `BY ...`, `OBVIOUS` e `OMITTED`.
    pub(crate) fn generate_leaf_proof(&mut self, stn: &Stn, cm: Nid) -> GenResult<Nid> {
        let heirs = stn.heirs();
        let mut next = 0;
        if heirs[0].kind() == k::PROOF {
            next += 1;
        }
        let mut omitted = false;
        let mut is_only = false;
        let (facts, defs);
        if heirs[next].kind() == k::BY {
            let use_or_hide = self.generate_use_or_hide(stn, cm)?;
            let (f, d, only) = match &self.s.node(use_or_hide).data {
                Data::UseOrHide(u) => (u.facts.clone(), u.defs.clone(), u.is_only),
                other => panic!("ClassCastException: {other:?} não é UseOrHideNode"),
            };
            is_only = only;
            if f.len() + d.len() == 0 {
                self.error(stn, "Empty BY");
            }
            facts = f;
            defs = d;
        } else {
            facts = Vec::new();
            defs = Vec::new();
            if heirs[next].kind() == k::OMITTED {
                omitted = true;
            }
        }
        Ok(self
            .s
            .new_leaf_proof(stn.clone(), facts, defs, omitted, is_only))
    }
}
