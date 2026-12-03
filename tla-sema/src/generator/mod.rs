//! O gerador: percorre a árvore sintática de um módulo e cria o grafo semântico, preenchendo a
//! tabela de símbolos e relatando os erros de nome, aridade e definição. Cada função daqui
//! corresponde a um método de `tla2sany/semantic/Generator.java`, na mesma ordem de passos e com
//! as mesmas mensagens.
//!
//! Derivado de `Generator.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

mod assume_prove;
mod decls;
mod expr;
mod forms;
mod instance;
mod labels;
mod module_definition;
mod operator;
mod proofs;
mod recursion;
mod selector;
mod selector_finish;
mod selector_node;
mod selector_subexpr;
mod theorems;

use crate::context::Cid;
use crate::errors::AbortException;
use crate::graph::*;
use crate::java::JavaHashtable;
use crate::sema::{Sema, Sink};
use crate::symtab::SymbolTable;
use crate::syntax::Stn;

/// O resultado de uma etapa que pode abortar a análise (`throws AbortException`).
pub type GenResult<T> = Result<T, AbortException>;

pub const MAX_LET_IN_LEVEL: usize = 100;
pub const MAX_AP_DEPTH: usize = 100;

pub struct Generator<'a> {
    pub s: &'a mut Sema,
    pub(crate) st: SymbolTable,
    pub(crate) context: Cid,
    /// `functions`: a pilha de funções recursivas em definição (`Function`).
    pub(crate) functions: Vec<(Us, Nid)>,
    pub(crate) exc_stack: Vec<Nid>,
    pub(crate) exc_spec_stack: Vec<Nid>,
    pub(crate) null_odn: Nid,
    pub(crate) null_oan: Nid,
    pub(crate) null_op_arg: Nid,
    pub(crate) null_label: Nid,
    /// `LSlabels` e `LSparamSeq`: a pilha de conjuntos de rótulos e de parâmetros formais de
    /// cada definição em andamento.
    pub(crate) ls_labels: Vec<Option<JavaHashtable<Us, Nid>>>,
    pub(crate) ls_param_seq: Vec<Vec<Vec<Nid>>>,
    pub(crate) cur_level: usize,
    pub(crate) unresolved_cnt: [i32; MAX_LET_IN_LEVEL],
    pub(crate) unresolved_sum: i32,
    pub(crate) recursive_section_count: i32,
    pub(crate) module_nesting_level: i32,
    /// `assumeProveDepth`, `currentGoal`, `currentGoalClause` e `inScopeOfAPDecl`: onde a
    /// geração está dentro de `ASSUME/PROVE` aninhados.
    pub(crate) assume_prove_depth: usize,
    pub(crate) current_goal: Nid,
    pub(crate) current_goal_clause: i32,
    pub(crate) in_scope_of_ap_decl: [bool; MAX_AP_DEPTH],
    /// `InAssumeDummyNode`: o símbolo `$$InAssume` que marca estar nas hipóteses de um `ASSUME`.
    pub(crate) in_assume_dummy: Nid,
}

pub fn us_of(stn: &Stn) -> Us {
    Us::from(stn.image())
}

impl<'a> Generator<'a> {
    /// `new Generator(moduleTable, errs)`.
    pub fn new(sema: &'a mut Sema) -> Generator<'a> {
        // Os campos estáticos da classe `Generator`, internados na primeira vez que ela é usada, e
        // os nomes que o construtor interna (decisão D20).
        tla_intern::once("Generator", || {
            for name in [
                "\\E",
                "\\exists",
                "\\A",
                "\\always",
                "\\EE",
                "\\AA",
                "<<",
                "[",
                "SF_",
                "WF_",
                "@",
                "LAMBDA",
                "$Subexpression",
                "$$InAssume",
            ] {
                tla_intern::intern(name);
            }
        });
        // `final UniqueString AtUS = uniqueStringOf("@")`, o campo de instância.
        tla_intern::intern("@");
        tla_intern::intern("nullODN");
        tla_intern::intern("nullOpArg");
        tla_intern::intern("nullLabelNode");
        let null_odn = sema.new_null_op_def("nullODN");
        let null_oan = sema.new_null_op_appl(null_odn);
        let null_op_arg = sema.new_null_op_arg("nullOpArg");
        let null_label = sema.new_null_label(null_oan);
        let in_assume_dummy = sema.new_op_decl(
            &Us::from("$$InAssume"),
            0,
            0,
            0,
            Nid::NULL,
            None,
            Stn::null_stn(),
        );
        let st = SymbolTable::new(sema);
        let context = st.context();
        Generator {
            s: sema,
            st,
            context,
            functions: Vec::new(),
            exc_stack: Vec::new(),
            exc_spec_stack: Vec::new(),
            null_odn,
            null_oan,
            null_op_arg,
            null_label,
            ls_labels: Vec::new(),
            ls_param_seq: Vec::new(),
            cur_level: 0,
            unresolved_cnt: [0; MAX_LET_IN_LEVEL],
            unresolved_sum: 0,
            recursive_section_count: 0,
            module_nesting_level: -1,
            assume_prove_depth: 0,
            current_goal: Nid::NULL,
            current_goal_clause: 0,
            in_scope_of_ap_decl: [false; MAX_AP_DEPTH],
            in_assume_dummy,
        }
    }

    pub fn symbol_table(&self) -> &SymbolTable {
        &self.st
    }

    /// `errors.addError(stn.getLocation(), text)`.
    pub(crate) fn error(&mut self, stn: &Stn, text: &str) {
        let location = stn.location();
        self.s.errors.add_error(&location, text);
    }

    /// `errors.addAbort(stn.getLocation(), text)`: aborta.
    pub(crate) fn abort<T>(&mut self, stn: &Stn, text: &str) -> GenResult<T> {
        let location = stn.location();
        self.s.errors.add_abort(&location, text, true)?;
        unreachable!("addAbort com abort=true sempre devolve a exceção")
    }

    /// `errors.addAbort(stn.getLocation(), text, abort)` com `abort == false`: só registra.
    pub(crate) fn abort_soft(&mut self, stn: &Stn, text: &str) {
        let location = stn.location();
        let _ = self.s.errors.add_abort(&location, text, false);
    }

    /// `new Context(moduleTable, errors)`: um contexto cujas mensagens vão para a fase semântica.
    pub(crate) fn new_context(&mut self) -> Cid {
        self.s.new_context(Sink::Semantic)
    }

    /// `generate(treeNode)`: só um nó `N_Module` gera módulo.
    pub fn generate(&mut self, tree_node: &Stn) -> GenResult<Option<Nid>> {
        if tree_node.is_kind(tla_syntax::parser::kinds::N_Module) {
            self.context = self.st.context();
            return Ok(Some(self.generate_module(tree_node, Nid::NULL)?));
        }
        Ok(None)
    }

    /// `getContext(us)`: o contexto do módulo de nome `us`, aninhado ou externo.
    pub(crate) fn module_context(&self, name: &Us) -> Option<Cid> {
        match self.st.resolve_module(self.s, name) {
            None => self.s.modules.context(name),
            Some(module) => Some(self.s.module(module).context),
        }
    }
}
