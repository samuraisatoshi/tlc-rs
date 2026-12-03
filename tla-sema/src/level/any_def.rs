//! As consultas de `AnyDefNode`: o que a checagem de nível pergunta a uma definição, seja ela de
//! operador ou de teorema/hipótese.
//!
//! Derivado de `AnyDefNode.java` em `tla2sany/semantic` do TLA+ Tools, tag v1.7.4 (commit
//! 5a47802b). Licença MIT do original: veja NOTICE.

use crate::graph::*;
use crate::sema::Sema;

impl Sema {
    /// As consultas de `AnyDefNode`: a definição de operador ou a de teorema/hipótese.
    pub(super) fn any_def_max_level(&self, def: Nid, i: i32) -> i32 {
        match &self.node(def).data {
            Data::OpDef(_) => self.op_def_max_level(def, i),
            Data::ThmOrAssumpDef(_) => self.thm_max_level(def, i),
            other => panic!("ClassCastException: {other:?} não é AnyDefNode"),
        }
    }

    pub(super) fn any_def_weight(&self, def: Nid, i: i32) -> i32 {
        match &self.node(def).data {
            Data::OpDef(_) => self.op_def_weight(def, i),
            Data::ThmOrAssumpDef(_) => self.thm_weight(def, i),
            other => panic!("ClassCastException: {other:?} não é AnyDefNode"),
        }
    }

    pub(super) fn any_def_min_max_level(&self, def: Nid, i: i32, j: i32) -> i32 {
        match &self.node(def).data {
            Data::OpDef(_) => self.op_def_min_max_level(def, i, j),
            Data::ThmOrAssumpDef(_) => self.thm_min_max_level(def, i, j),
            other => panic!("ClassCastException: {other:?} não é AnyDefNode"),
        }
    }

    pub(super) fn any_def_op_level_cond(&self, def: Nid, i: i32, j: i32, k: i32) -> bool {
        match &self.node(def).data {
            Data::OpDef(_) => self.op_def_op_level_cond(def, i, j, k),
            Data::ThmOrAssumpDef(_) => self.thm_op_level_cond(def, i, j, k),
            other => panic!("ClassCastException: {other:?} não é AnyDefNode"),
        }
    }

    pub(super) fn any_def_is_leibniz(&self, def: Nid) -> bool {
        match &self.node(def).data {
            Data::OpDef(d) => d.is_leibniz,
            Data::ThmOrAssumpDef(d) => d.is_leibniz,
            other => panic!("ClassCastException: {other:?} não é AnyDefNode"),
        }
    }

    pub(super) fn any_def_is_leibniz_arg(&self, def: Nid) -> Vec<bool> {
        match &self.node(def).data {
            Data::OpDef(d) => d.is_leibniz_arg.clone(),
            Data::ThmOrAssumpDef(d) => d.is_leibniz_arg.clone(),
            other => panic!("ClassCastException: {other:?} não é AnyDefNode"),
        }
    }

    pub(super) fn is_any_def(&self, id: Nid) -> bool {
        matches!(self.node(id).data, Data::OpDef(_) | Data::ThmOrAssumpDef(_))
    }
}
