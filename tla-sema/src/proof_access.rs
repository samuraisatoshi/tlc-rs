//! Leitores dos nós de teorema, hipótese e prova que o gerador consulta.
//!
//! Derivado de `AssumeProveNode` e `ThmOrAssumpDefNode` em `tla2sany/semantic` do TLA+ Tools, tag
//! v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use crate::graph::*;
use crate::sema::Sema;

impl Sema {
    /// `ThmOrAssumpDefNode.getParams()`.
    pub fn thm_params(&self, id: Nid) -> Vec<Nid> {
        self.thm_def(id).params.clone()
    }

    /// `ThmOrAssumpDefNode.getBody()`.
    pub fn thm_body(&self, id: Nid) -> Nid {
        self.thm_def(id).body
    }

    /// `AssumeProveNode.isSuffices()`.
    pub fn ap_is_suffices(&self, id: Nid) -> bool {
        self.assume_prove(id).suffices
    }

    /// `AssumeProveNode.getAssumes()`.
    pub fn ap_assumes(&self, id: Nid) -> Vec<Nid> {
        self.assume_prove(id).assumes.clone()
    }

    /// `AssumeProveNode.getProve()`.
    pub fn ap_prove(&self, id: Nid) -> Nid {
        self.assume_prove(id).prove
    }
}
