//! Os construtores dos nós de teorema, hipótese e prova, e as listas do módulo que os guardam.
//!
//! Derivado de `AssumeProveNode`, `NewSymbNode`, `TheoremNode`, `AssumeNode`, `UseOrHideNode`,
//! `LeafProofNode`, `NonLeafProofNode`, `DefStepNode` e `ModuleNode` em `tla2sany/semantic` do
//! TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use crate::ast::*;
use crate::context::Cid;
use crate::graph::*;
use crate::sema::Sema;
use crate::syntax::Stn;

impl Sema {
    /// `new AssumeProveNode(stn, gl)`.
    pub fn new_assume_prove(&mut self, stn: Stn, goal: Nid) -> Nid {
        self.new_node(
            ASSUME_PROVE_KIND,
            Some(stn),
            Data::AssumeProve(Box::new(AssumeProve {
                assumes: Vec::new(),
                prove: Nid::NULL,
                in_scope_of_decl: Vec::new(),
                in_proof: true,
                suffices: false,
                is_box: false,
                goal,
            })),
        )
    }

    pub(crate) fn assume_prove(&self, id: Nid) -> &AssumeProve {
        match &self.node(id).data {
            Data::AssumeProve(ap) => ap,
            other => panic!("ClassCastException: {other:?} não é AssumeProveNode"),
        }
    }

    pub(crate) fn assume_prove_mut(&mut self, id: Nid) -> &mut AssumeProve {
        match &mut self.node_mut(id).data {
            Data::AssumeProve(ap) => ap,
            other => panic!("ClassCastException: {other:?} não é AssumeProveNode"),
        }
    }

    /// `new NewSymbNode(opDeclNode, set, stn)`.
    pub fn new_new_symb(&mut self, op_decl: Nid, set: Nid, stn: Stn) -> Nid {
        self.new_node(
            NEW_SYMB_KIND,
            Some(stn),
            Data::NewSymb(NewSymb { op_decl, set }),
        )
    }

    /// `new TheoremNode(stn, theorem, mn, pf, opd)`: o nome do teorema passa a apontar para ele.
    pub fn new_theorem(&mut self, stn: Stn, expr: Nid, module: Nid, proof: Nid, def: Nid) -> Nid {
        let id = self.new_node(
            THEOREM_KIND,
            Some(stn),
            Data::Theorem(Box::new(Theorem {
                module,
                expr,
                def,
                suffices: false,
                proof,
                checked: 0,
            })),
        );
        if !def.is_null() {
            self.thm_def_mut(def).thm_or_assump = id;
        }
        id
    }

    /// `new AssumeNode(stn, expr, mn, opd)`.
    pub fn new_assume(&mut self, stn: Stn, expr: Nid, module: Nid, def: Nid) -> Nid {
        let is_axiom = stn.heirs()[0].image() == "AXIOM";
        let id = self.new_node(
            ASSUME_KIND,
            Some(stn),
            Data::Assume(Box::new(Assume {
                module,
                expr,
                def,
                is_axiom,
                checked: 0,
            })),
        );
        if !def.is_null() {
            self.thm_def_mut(def).thm_or_assump = id;
        }
        id
    }

    /// `new UseOrHideNode(kind, stn, theFacts, theDefs, only)`.
    pub fn new_use_or_hide(
        &mut self,
        kind: i32,
        stn: Stn,
        facts: Vec<Nid>,
        defs: Vec<Nid>,
        is_only: bool,
    ) -> Nid {
        self.new_node(
            kind,
            Some(stn),
            Data::UseOrHide(Box::new(UseOrHide {
                facts,
                defs,
                is_only,
                step_name: None,
            })),
        )
    }

    /// `new LeafProofNode(stn, theFacts, theDefs, omit, only)`.
    pub fn new_leaf_proof(
        &mut self,
        stn: Stn,
        facts: Vec<Nid>,
        defs: Vec<Nid>,
        omitted: bool,
        is_only: bool,
    ) -> Nid {
        self.new_node(
            LEAF_PROOF_KIND,
            Some(stn),
            Data::LeafProof(Box::new(LeafProof {
                facts,
                defs,
                omitted,
                is_only,
            })),
        )
    }

    /// `new NonLeafProofNode(stn, stps, inst, ctxt)`.
    pub fn new_non_leaf_proof(
        &mut self,
        stn: Stn,
        steps: Vec<Nid>,
        insts: Vec<Nid>,
        context: Cid,
    ) -> Nid {
        self.new_node(
            NON_LEAF_PROOF_KIND,
            Some(stn),
            Data::NonLeafProof(Box::new(NonLeafProof {
                steps,
                insts,
                context,
            })),
        )
    }

    /// `new DefStepNode(stn, stepNum, theDefs)`.
    pub fn new_def_step(&mut self, stn: Stn, step_number: Option<Us>, defs: Vec<Nid>) -> Nid {
        self.new_node(
            DEF_STEP_KIND,
            Some(stn),
            Data::DefStep(DefStep { step_number, defs }),
        )
    }

    /// `ModuleNode.addAssumption(stn, ass, st, tadn)`.
    pub fn add_assumption(&mut self, module: Nid, stn: Stn, expr: Nid, def: Nid) {
        let node = self.new_assume(stn, expr, module, def);
        let m = self.module_mut(module);
        m.assumptions.push(node);
        m.top_level.push(node);
    }

    /// `ModuleNode.addTheorem(stn, thm, pf, tadn)`.
    pub fn add_theorem(&mut self, module: Nid, stn: Stn, thm: Nid, proof: Nid, def: Nid) {
        let node = self.new_theorem(stn, thm, module, proof, def);
        let m = self.module_mut(module);
        m.theorems.push(node);
        m.top_level.push(node);
    }

    /// `ThmOrAssumpDefNode.construct(thm, exp, oModNode, st, parms)`.
    pub fn thm_or_assump_construct(
        &mut self,
        id: Nid,
        theorem: bool,
        body: Nid,
        module: Nid,
        table: Option<&crate::symtab::SymbolTable>,
        params: Option<Vec<Nid>>,
    ) {
        let name = self.name(id);
        {
            let def = self.thm_def_mut(id);
            def.theorem = theorem;
            def.body = body;
            def.originally_defined_in = module;
        }
        if let Some(table) = table {
            table.add_symbol(self, &name, id);
        }
        if let Some(params) = params {
            let def = self.thm_def_mut(id);
            def.arity = params.len() as i32;
            def.params = params;
        }
    }

    /// `new ThmOrAssumpDefNode(name, stn)`: o nó marcador do gerador.
    pub fn new_thm_or_assump_placeholder(&mut self, name: &Us, stn: Stn) -> Nid {
        self.new_thm_or_assump_def(
            name,
            true,
            Nid::NULL,
            Nid::NULL,
            None,
            stn,
            None,
            Nid::NULL,
            Nid::NULL,
        )
    }
}
