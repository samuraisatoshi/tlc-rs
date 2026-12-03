//! O cálculo e a checagem de níveis (`levelCheck`): o nível de cada nó (constante, estado, ação,
//! temporal) e os conjuntos de parâmetros e restrições que dele decorrem. Cada espécie de nó tem a
//! sua regra, nos submódulos; este arquivo tem o despacho e os leitores comuns.
//!
//! Derivado de `tla2sany/semantic/LevelNode.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

mod any_def;
mod instance;
mod misc;
mod module;
mod op_appl;
mod op_def;
mod proof;

use std::collections::{BTreeMap, BTreeSet};

use crate::ast::*;
use crate::graph::*;
use crate::sema::Sema;

fn not_checked(what: &str) -> ! {
    panic!("WrongInvocationException: {what} called before levelCheck")
}

impl Sema {
    /// `levelCheck(iter)`: a regra da espécie do nó.
    pub fn level_check(&mut self, id: Nid, iter: i32) -> bool {
        match &self.node(id).data {
            Data::OpDecl(_) => true,
            Data::FormalParam(_) => self.formal_param_level_check(id, iter),
            Data::OpDef(_) => self.op_def_level_check(id, iter),
            Data::OpAppl(_) => self.op_appl_level_check(id, iter),
            Data::OpArg(_) => self.op_arg_level_check(id, iter),
            Data::Numeral(_) | Data::Decimal(_) | Data::Str { .. } => {
                self.node_mut(id).lvl.checked = iter;
                true
            }
            Data::At { .. } => self.at_level_check(id, iter),
            Data::LetIn(_) => self.let_in_level_check(id, iter),
            Data::Label(_) => self.label_level_check(id, iter),
            Data::SubstIn(_) | Data::ApSubstIn(_) => self.subst_in_level_check(id, iter),
            Data::Module(_) => self.module_level_check(id, iter),
            Data::Instance(_) => self.instance_level_check(id, iter),
            Data::ThmOrAssumpDef(_) => self.thm_or_assump_def_level_check(id, iter),
            Data::AssumeProve(_) => self.assume_prove_level_check(id, iter),
            Data::NewSymb(_) => self.new_symb_level_check(id, iter),
            Data::Theorem(_) => self.theorem_level_check(id, iter),
            Data::Assume(_) => self.assume_level_check(id, iter),
            Data::UseOrHide(_) | Data::LeafProof(_) | Data::NonLeafProof(_) | Data::DefStep(_) => {
                self.proof_level_check(id, iter)
            }
        }
    }

    fn checked(&self, id: Nid, what: &str) {
        if self.node(id).lvl.checked == 0 {
            not_checked(what);
        }
    }

    /// Para os nós que repassam os dados de nível ao corpo (`LabelNode`).
    fn level_source(&self, id: Nid) -> Nid {
        let mut current = id;
        loop {
            current = match &self.node(current).data {
                Data::Label(label) => label.body,
                Data::Assume(assume) => assume.expr,
                _ => return current,
            };
        }
    }

    /// `getLevel()`.
    pub fn get_level(&self, id: Nid) -> i32 {
        self.checked(id, "getLevel");
        if matches!(self.node(id).data, Data::Module(_)) {
            panic!(
                "WrongInvocationException: Internal Error: Should never call ModuleNode.getLevel()"
            );
        }
        self.node(self.level_source(id)).lvl.level
    }

    /// `getLevelParams()`.
    pub fn get_level_params(&self, id: Nid) -> BTreeSet<Nid> {
        self.checked(id, "getLevelParams");
        self.node(self.level_source(id)).lvl.params.clone()
    }

    /// `getAllParams()`.
    pub fn get_all_params(&self, id: Nid) -> BTreeSet<Nid> {
        self.checked(id, "getAllParams");
        self.node(self.level_source(id)).lvl.all_params.clone()
    }

    /// `getNonLeibnizParams()`.
    pub fn get_non_leibniz_params(&self, id: Nid) -> BTreeSet<Nid> {
        self.checked(id, "getNonLeibnizParams");
        // `LabelNode` e `AssumeNode` repassam os outros getters ao corpo, mas não este: o conjunto
        // que vale é o do próprio nó.
        self.node(id).lvl.non_leibniz_params.clone()
    }

    /// `getLevelConstraints()`.
    pub fn get_level_constraints(&self, id: Nid) -> BTreeMap<Nid, i32> {
        self.checked(id, "getLevelConstraints");
        self.node(self.level_source(id)).lvl.constraints.clone()
    }

    /// `getArgLevelConstraints()`.
    pub fn get_arg_level_constraints(&self, id: Nid) -> BTreeMap<ParamAndPosition, i32> {
        self.checked(id, "getArgLevelConstraints");
        self.node(self.level_source(id)).lvl.arg_constraints.clone()
    }

    /// `getArgLevelParams()`.
    pub fn get_arg_level_params(&self, id: Nid) -> BTreeSet<ArgLevelParam> {
        self.checked(id, "getArgLevelParams");
        self.node(self.level_source(id)).lvl.arg_params.clone()
    }

    /// `SetOfLevelConstraints.putAll` sobre o nó.
    pub(crate) fn put_all_constraints(&mut self, id: Nid, source: &BTreeMap<Nid, i32>) {
        for (&param, &level) in source {
            self.node_mut(id).lvl.put_constraint(param, level);
        }
    }

    /// `SetOfArgLevelConstraints.putAll` sobre o nó.
    pub(crate) fn put_all_arg_constraints(
        &mut self,
        id: Nid,
        source: &BTreeMap<ParamAndPosition, i32>,
    ) {
        for (&key, &level) in source {
            self.node_mut(id).lvl.put_arg_constraint(key, level);
        }
    }

    /// `levelCheckSubnodes(iter, sub)`: junta os dados de nível dos filhos. Como em Java, quem
    /// já marcou `levelChecked` antes de chamar volta sem juntar nada.
    pub fn level_check_subnodes(&mut self, id: Nid, iter: i32, subs: &[Nid]) -> bool {
        if self.node(id).lvl.checked >= iter {
            return self.node(id).lvl.correct;
        }
        self.node_mut(id).lvl.checked = iter;
        for &sub in subs {
            let kind = self.kind(sub);
            if kind != MODULE_KIND && kind != MODULE_INSTANCE_KIND {
                let ok = self.level_check(sub, iter);
                let level = self.get_level(sub);
                let params = self.get_level_params(sub);
                let constraints = self.get_level_constraints(sub);
                let arg_constraints = self.get_arg_level_constraints(sub);
                let arg_params = self.get_arg_level_params(sub);
                let all = self.get_all_params(sub);
                let non_leibniz = self.get_non_leibniz_params(sub);
                let node = self.node_mut(id);
                node.lvl.correct = ok && node.lvl.correct;
                node.lvl.level = node.lvl.level.max(level);
                node.lvl.params.extend(params);
                node.lvl.arg_params.extend(arg_params);
                node.lvl.all_params.extend(all);
                node.lvl.non_leibniz_params.extend(non_leibniz);
                self.put_all_constraints(id, &constraints);
                self.put_all_arg_constraints(id, &arg_constraints);
            }
        }
        self.node(id).lvl.correct
    }
}
