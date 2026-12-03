//! Leitores pequenos dos dados de cada espécie de nó que o gerador usa.
//!
//! Derivado de `LabelNode`, `LetInNode`, `SubstInNode` e `ExprNode` em `tla2sany/semantic` do
//! TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use crate::ast::*;
use crate::context::Cid;
use crate::graph::*;
use crate::sema::Sema;

impl Sema {
    /// `getLabel(us)` de `OpDefNode`, `LabelNode` e `ThmOrAssumpDefNode`.
    pub fn node_label(&self, id: Nid, name: &Us) -> Option<Nid> {
        let table = match &self.node(id).data {
            Data::OpDef(def) => def.labels.as_ref(),
            Data::Label(label) => label.labels.as_ref(),
            Data::ThmOrAssumpDef(def) => def.labels.as_ref(),
            other => panic!("ClassCastException: {other:?} não é OpDefOrLabelNode"),
        };
        table.and_then(|labels| labels.get(name).copied())
    }

    fn label_data(&self, id: Nid) -> &Label {
        match &self.node(id).data {
            Data::Label(label) => label,
            other => panic!("ClassCastException: {other:?} não é LabelNode"),
        }
    }

    /// `LabelNode.params`.
    pub fn label_params(&self, id: Nid) -> Vec<Nid> {
        self.label_data(id).params.clone()
    }

    /// `LabelNode.getBody()`.
    pub fn label_body(&self, id: Nid) -> Nid {
        self.label_data(id).body
    }

    /// `LabelNode.isAssumeProve`.
    pub fn label_is_assume_prove(&self, id: Nid) -> bool {
        self.label_data(id).is_assume_prove
    }

    /// `LetInNode.context`.
    pub fn let_in_context(&self, id: Nid) -> Cid {
        match &self.node(id).data {
            Data::LetIn(let_in) => let_in.context,
            other => panic!("ClassCastException: {other:?} não é LetInNode"),
        }
    }

    /// `LetInNode.getBody()`.
    pub fn let_in_body(&self, id: Nid) -> Nid {
        match &self.node(id).data {
            Data::LetIn(let_in) => let_in.body,
            other => panic!("ClassCastException: {other:?} não é LetInNode"),
        }
    }

    /// `SubstInNode.getBody()` e `APSubstInNode.getBody()`.
    pub fn subst_in_body(&self, id: Nid) -> Nid {
        match &self.node(id).data {
            Data::SubstIn(subst) | Data::ApSubstIn(subst) => subst.body,
            other => panic!("ClassCastException: {other:?} não é SubstInNode"),
        }
    }

    /// `((OpArgNode) node).getOp()`.
    pub fn op_arg_target(&self, id: Nid) -> Nid {
        match &self.node(id).data {
            Data::OpArg(arg) => arg.op,
            other => panic!("ClassCastException: {other:?} não é OpArgNode"),
        }
    }

    /// `node instanceof OpArgNode` (falso para `null`).
    pub fn is_op_arg(&self, id: Nid) -> bool {
        !id.is_null() && matches!(self.node(id).data, Data::OpArg(_))
    }

    /// `instanceof ExprNode`.
    pub fn is_expr_node(&self, id: Nid) -> bool {
        matches!(
            self.kind(id),
            OP_APPL_KIND
                | LET_IN_KIND
                | SUBST_IN_KIND
                | AT_NODE_KIND
                | LABEL_KIND
                | NUMERAL_KIND
                | DECIMAL_KIND
                | STRING_KIND
        )
    }

    /// `new SubstInNode(subst.stn, subst.getSubsts(), body, ...)` com as substituições de
    /// `prefix` (um `SubstInNode` ou `APSubstInNode`) em volta de `body`.
    pub fn subst_in_around(&mut self, prefix: Nid, body: Nid) -> Nid {
        let (substs, instantiating, instantiated) = match &self.node(prefix).data {
            Data::SubstIn(s) | Data::ApSubstIn(s) => (
                s.substs.clone(),
                s.instantiating_module,
                s.instantiated_module,
            ),
            other => panic!("ClassCastException: {other:?} não é SubstInNode"),
        };
        let stn = self
            .node(prefix)
            .stn
            .clone()
            .expect("NullPointerException: SubstInNode sem árvore");
        self.new_subst_in(stn, substs, body, instantiating, instantiated)
    }

    /// `new SubstInNode(treeNode, subs, expr, ingmn, edmn)`.
    pub fn new_subst_in(
        &mut self,
        stn: crate::syntax::Stn,
        substs: Vec<Subst>,
        body: Nid,
        instantiating: Nid,
        instantiated: Nid,
    ) -> Nid {
        if body.is_null() {
            let location = stn.location();
            self.errors.add_error(
                &location,
                "Substitution error, probably due to error \nin module being instantiated.",
            );
        }
        self.new_node(
            SUBST_IN_KIND,
            Some(stn),
            Data::SubstIn(SubstIn {
                substs,
                body,
                instantiating_module: instantiating,
                instantiated_module: instantiated,
            }),
        )
    }
}
