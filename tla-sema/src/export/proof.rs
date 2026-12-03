//! A exportação dos nós de teorema, hipótese e prova.
//!
//! Derivado de `AssumeProveNode`, `NewSymbNode`, `TheoremNode`, `AssumeNode`, `UseOrHideNode`,
//! `LeafProofNode`, `NonLeafProofNode`, `DefStepNode` e `ThmOrAssumpDefNode` em
//! `tla2sany/semantic` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original:
//! veja NOTICE.

use super::{Element, Exporter};
use crate::ast::*;
use crate::graph::*;

impl Exporter<'_> {
    fn list(&mut self, tag: &str, items: &[Nid]) -> Element {
        let mut e = Element::new(tag);
        for &item in items {
            e.push(self.export(item));
        }
        e
    }

    /// `getLevelElement` dos nós de teorema, hipótese e prova (os que o despacho geral não
    /// cobre). Teorema e hipótese são exportados como referência, com a definição na tabela.
    pub(super) fn proof_node_element(&mut self, id: Nid) -> Element {
        match self.sema.node(id).data.clone() {
            Data::AssumeProve(ap) => {
                let mut e = Element::new("AssumeProveNode");
                let assumes = self.list("assumes", &ap.assumes);
                let mut prove = Element::new("prove");
                prove.push(self.export(ap.prove));
                e.push(assumes);
                e.push(prove);
                if ap.suffices {
                    e.push(Element::new("suffices"));
                }
                if ap.is_box {
                    e.push(Element::new("boxed"));
                }
                e
            }
            Data::NewSymb(symb) => {
                let mut e = Element::new("NewSymbNode");
                e.push(self.export(symb.op_decl));
                if !symb.set.is_null() {
                    e.push(self.export(symb.set));
                }
                e
            }
            Data::UseOrHide(use_or_hide) => {
                let mut e = Element::new("UseOrHideNode");
                e.push(self.list("facts", &use_or_hide.facts));
                e.push(self.list("defs", &use_or_hide.defs));
                if use_or_hide.is_only {
                    e.push(Element::new("only"));
                }
                if self.sema.kind(id) == HIDE_KIND {
                    e.push(Element::new("hide"));
                }
                e
            }
            Data::LeafProof(leaf) => {
                if leaf.omitted {
                    Element::new("omitted")
                } else if leaf.facts.is_empty() && leaf.defs.is_empty() {
                    Element::new("obvious")
                } else {
                    let mut e = Element::new("by");
                    e.push(self.list("facts", &leaf.facts));
                    e.push(self.list("defs", &leaf.defs));
                    if leaf.is_only {
                        e.push(Element::new("only"));
                    }
                    e
                }
            }
            Data::NonLeafProof(proof) => self.list("steps", &proof.steps),
            Data::DefStep(step) => {
                let mut e = Element::new("DefStepNode");
                for def in step.defs {
                    e.push(self.export(def));
                }
                e
            }
            Data::Theorem(theorem) => {
                let mut e = Element::new("TheoremNode");
                let mut body = Element::new("body");
                if !theorem.def.is_null() {
                    let mut definition = Element::new("definition");
                    definition.push(self.export(theorem.def));
                    e.push(definition);
                }
                body.push(self.export(theorem.expr));
                e.push(body);
                if !theorem.proof.is_null() {
                    e.push(self.export(theorem.proof));
                }
                if theorem.suffices {
                    e.push(Element::new("suffices"));
                }
                e
            }
            Data::Assume(assume) => {
                let mut e = Element::new("AssumeNode");
                if !assume.def.is_null() {
                    let mut definition = Element::new("definition");
                    definition.push(self.export(assume.def));
                    e.push(definition);
                }
                let mut body = Element::new("body");
                body.push(self.export(assume.expr));
                e.push(body);
                e
            }
            other => panic!(
                "UnsupportedOperationException: xml export is not yet supported for {other:?}"
            ),
        }
    }

    /// `ThmOrAssumpDefNode.getSymbolElement`.
    pub(super) fn thm_or_assump_def_element(&mut self, id: Nid) -> Element {
        let def = self.sema.thm_def(id).clone();
        assert!(
            !def.body.is_null(),
            "AssertionError: ThmOrAssumpDefNode sem corpo"
        );
        let mut e = Element::new(if def.theorem {
            "TheoremDefNode"
        } else {
            "AssumeDef"
        });
        e.push(Element::text("uniquename", &def.name));
        e.push(self.export(def.body));
        e
    }
}
