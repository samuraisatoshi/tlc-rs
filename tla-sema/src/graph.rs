//! Os nós do grafo semântico: uma arena de `Node`, cada um com os dados de nível comuns
//! (`LevelNode`) e os dados da sua espécie. Uma referência entre nós é um `Nid`.
//!
//! Derivado das classes de `tla2sany/semantic` (`SemanticNode`, `LevelNode`, `OpDefNode`,
//! `OpApplNode`, `ModuleNode`, ...) do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::ast::*;
use crate::java::JavaHashtable;
use crate::syntax::Stn;

/// Uma referência a um nó da arena. `Nid::NULL` não é um nó (o `null` de Java).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Nid(pub u32);

impl Nid {
    pub const NULL: Nid = Nid(u32::MAX);

    pub fn is_null(self) -> bool {
        self == Nid::NULL
    }
}

/// `UniqueString`: texto interno, comparado por conteúdo.
pub type Us = Arc<str>;

/// `ParamAndPosition`: um parâmetro e a posição de um argumento dele.
pub type ParamAndPosition = (Nid, i32);

/// `ArgLevelParam`: o operador, a posição do argumento e o parâmetro.
pub type ArgLevelParam = (Nid, i32, Nid);

/// Os dados que todo `LevelNode` carrega e que `levelCheck` calcula.
#[derive(Debug, Clone)]
pub struct Level {
    pub correct: bool,
    pub level: i32,
    pub params: BTreeSet<Nid>,
    /// `SetOfLevelConstraints`: `put` guarda o mínimo.
    pub constraints: BTreeMap<Nid, i32>,
    /// `SetOfArgLevelConstraints`: `put` guarda o máximo.
    pub arg_constraints: BTreeMap<ParamAndPosition, i32>,
    pub arg_params: BTreeSet<ArgLevelParam>,
    pub all_params: BTreeSet<Nid>,
    pub non_leibniz_params: BTreeSet<Nid>,
    pub checked: i32,
}

impl Default for Level {
    fn default() -> Level {
        Level {
            correct: true,
            level: CONSTANT_LEVEL,
            params: BTreeSet::new(),
            constraints: BTreeMap::new(),
            arg_constraints: BTreeMap::new(),
            arg_params: BTreeSet::new(),
            all_params: BTreeSet::new(),
            non_leibniz_params: BTreeSet::new(),
            checked: 0,
        }
    }
}

impl Level {
    /// `SetOfLevelConstraints.put`.
    pub fn put_constraint(&mut self, param: Nid, level: i32) {
        let old = self.constraints.get(&param).copied().unwrap_or(MAX_LEVEL);
        self.constraints.insert(param, level.min(old));
    }

    /// `SetOfArgLevelConstraints.put`.
    pub fn put_arg_constraint(&mut self, key: ParamAndPosition, level: i32) {
        let old = self.arg_constraints.get(&key).copied().unwrap_or(MIN_LEVEL);
        self.arg_constraints.insert(key, level.max(old));
    }
}

/// Os campos de `OpDefOrDeclNode` e `SymbolNode`.
#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: Us,
    pub arity: i32,
    pub originally_defined_in: Nid,
}

#[derive(Debug, Clone)]
pub struct OpDecl {
    pub sym: Symbol,
}

#[derive(Debug, Clone)]
pub struct FormalParam {
    pub name: Us,
    pub arity: i32,
    pub module: Nid,
}

/// `OpDefNode`: definição de usuário, operador embutido, instância de módulo ou passo numerado.
#[derive(Debug, Clone)]
pub struct OpDef {
    pub sym: Symbol,
    pub local: bool,
    pub body: Nid,
    pub params: Option<Vec<Nid>>,
    pub step_node: Nid,
    pub let_in_level: i32,
    pub in_recursive: bool,
    pub in_recursive_section: bool,
    pub recursive_section: i32,
    pub is_defined: bool,
    pub labels: Option<JavaHashtable<Us, Nid>>,
    pub source: Nid,
    pub max_levels: Vec<i32>,
    pub weights: Vec<i32>,
    pub min_max_level: Option<Vec<Vec<i32>>>,
    pub is_leibniz_arg: Vec<bool>,
    pub is_leibniz: bool,
    pub op_level_cond: Option<Vec<Vec<Vec<bool>>>>,
}

#[derive(Debug, Clone)]
pub struct OpAppl {
    pub operator: Nid,
    pub operands: Vec<Nid>,
    pub unbounded_bound_symbols: Option<Vec<Nid>>,
    pub bounded_bound_symbols: Option<Vec<Vec<Nid>>>,
    pub ranges: Vec<Nid>,
    pub tuple_ors: Option<Vec<bool>>,
    pub sub_expression_of: Nid,
}

#[derive(Debug, Clone)]
pub struct OpArg {
    pub op: Nid,
    pub name: Us,
    pub arity: i32,
    pub module: Nid,
}

/// Um número inteiro: o valor cabe em `i32` (`big` vazio) ou fica em `big`, em decimal.
#[derive(Debug, Clone)]
pub struct Numeral {
    pub value: i32,
    pub big: Option<String>,
    pub image: String,
}

#[derive(Debug, Clone)]
pub struct Decimal {
    pub mantissa: i64,
    pub exponent: i32,
    pub big: Option<(String, i32)>,
    pub image: String,
}

#[derive(Debug, Clone)]
pub struct LetIn {
    pub op_defs: Vec<Nid>,
    pub insts: Vec<Nid>,
    pub body: Nid,
    pub context: crate::context::Cid,
}

#[derive(Debug, Clone)]
pub struct Label {
    pub name: Us,
    pub arity: i32,
    pub params: Vec<Nid>,
    pub is_assume_prove: bool,
    pub body: Nid,
    pub labels: Option<JavaHashtable<Us, Nid>>,
    pub goal: Nid,
    pub goal_clause: i32,
    pub sub_expression_of: Nid,
}

/// `Subst`: a substituição de um parâmetro de um módulo instanciado.
#[derive(Debug, Clone)]
pub struct Subst {
    pub op: Nid,
    pub expr: Nid,
    pub expr_stn: Option<Stn>,
    pub implicit: bool,
}

#[derive(Debug, Clone)]
pub struct SubstIn {
    pub substs: Vec<Subst>,
    pub body: Nid,
    pub instantiating_module: Nid,
    pub instantiated_module: Nid,
}

#[derive(Debug, Clone)]
pub struct Module {
    pub name: Us,
    pub context: crate::context::Cid,
    pub extendees: Vec<Nid>,
    pub constant_decls: Option<Vec<Nid>>,
    pub variable_decls: Option<Vec<Nid>>,
    pub definitions: Vec<Nid>,
    pub recursive_decls: Vec<Nid>,
    pub op_defs_in_recursive_section: Vec<Nid>,
    pub nesting_level: i32,
    pub op_defs: Option<Vec<Nid>>,
    pub thm_or_ass_defs: Option<Vec<Nid>>,
    pub assumptions: Vec<Nid>,
    pub theorems: Vec<Nid>,
    pub instances: Vec<Nid>,
    pub top_level: Vec<Nid>,
    pub recursive_op_def_nodes: Vec<Nid>,
    pub is_instantiated: bool,
    pub is_standard: bool,
}

/// Os dados de cada espécie de nó. As espécies de prova, teorema e instância entram com as
/// tarefas que as implementam.
#[derive(Debug, Clone)]
pub enum Data {
    Module(Box<Module>),
    OpDecl(OpDecl),
    OpDef(Box<OpDef>),
    FormalParam(FormalParam),
    OpAppl(OpAppl),
    OpArg(OpArg),
    Numeral(Numeral),
    Decimal(Decimal),
    Str {
        value: Us,
    },
    At {
        except_ref: Nid,
        except_component_ref: Nid,
    },
    LetIn(LetIn),
    Label(Box<Label>),
    SubstIn(SubstIn),
    ApSubstIn(SubstIn),
    /// `ThmOrAssumpDefNode`: o nome de um teorema ou hipótese.
    ThmOrAssumpDef(Box<ThmOrAssumpDef>),
    /// `InstanceNode`.
    Instance(Box<Instance>),
    AssumeProve(Box<AssumeProve>),
    NewSymb(NewSymb),
    Theorem(Box<Theorem>),
    Assume(Box<Assume>),
    /// `UseOrHideNode`: `USE` (`USE_KIND`) ou `HIDE` (`HIDE_KIND`), de passo ou de `BY`.
    UseOrHide(Box<UseOrHide>),
    LeafProof(Box<LeafProof>),
    NonLeafProof(Box<NonLeafProof>),
    DefStep(DefStep),
}

/// `AssumeProveNode`: `ASSUME ... PROVE ...`.
#[derive(Debug, Clone)]
pub struct AssumeProve {
    pub assumes: Vec<Nid>,
    pub prove: Nid,
    pub in_scope_of_decl: Vec<bool>,
    pub in_proof: bool,
    pub suffices: bool,
    pub is_box: bool,
    pub goal: Nid,
}

/// `NewSymbNode`: um `NEW` de um `ASSUME`.
#[derive(Debug, Clone)]
pub struct NewSymb {
    pub op_decl: Nid,
    pub set: Nid,
}

/// `TheoremNode`: teorema do módulo ou passo de prova.
#[derive(Debug, Clone)]
pub struct Theorem {
    pub module: Nid,
    pub expr: Nid,
    pub def: Nid,
    pub suffices: bool,
    pub proof: Nid,
    /// `TheoremNode.levelChecked`: o campo próprio do teorema, distinto do `levelChecked` que
    /// `levelCheckSubnodes` usa.
    pub checked: i32,
}

/// `AssumeNode`.
#[derive(Debug, Clone)]
pub struct Assume {
    pub module: Nid,
    pub expr: Nid,
    pub def: Nid,
    pub is_axiom: bool,
    /// `AssumeNode.levelChecked`.
    pub checked: i32,
}

#[derive(Debug, Clone)]
pub struct UseOrHide {
    pub facts: Vec<Nid>,
    pub defs: Vec<Nid>,
    pub is_only: bool,
    pub step_name: Option<Us>,
}

#[derive(Debug, Clone)]
pub struct LeafProof {
    pub facts: Vec<Nid>,
    pub defs: Vec<Nid>,
    pub omitted: bool,
    pub is_only: bool,
}

#[derive(Debug, Clone)]
pub struct NonLeafProof {
    pub steps: Vec<Nid>,
    pub insts: Vec<Nid>,
    pub context: crate::context::Cid,
}

#[derive(Debug, Clone)]
pub struct DefStep {
    pub step_number: Option<Us>,
    pub defs: Vec<Nid>,
}

/// `InstanceNode`: um `INSTANCE M WITH ...` com as substituições já completas.
#[derive(Debug, Clone)]
pub struct Instance {
    pub name: Option<Us>,
    pub params: Vec<Nid>,
    pub module: Nid,
    pub substs: Vec<Subst>,
    pub local: bool,
    pub step_name: Option<Us>,
}

/// `ThmOrAssumpDefNode`: o nome de um teorema ou hipótese.
#[derive(Debug, Clone)]
pub struct ThmOrAssumpDef {
    pub name: Us,
    pub theorem: bool,
    pub body: Nid,
    pub originally_defined_in: Nid,
    pub suffices: bool,
    pub labels: Option<JavaHashtable<Us, Nid>>,
    pub arity: i32,
    pub params: Vec<Nid>,
    pub proof: Nid,
    pub instantiated_from: Nid,
    pub source: Nid,
    pub local: bool,
    /// `thmOrAssump`: o `TheoremNode` ou `AssumeNode` que ele nomeia.
    pub thm_or_assump: Nid,
    pub max_levels: Vec<i32>,
    pub weights: Vec<i32>,
    pub min_max_level: Option<Vec<Vec<i32>>>,
    pub is_leibniz_arg: Vec<bool>,
    pub is_leibniz: bool,
    pub op_level_cond: Option<Vec<Vec<Vec<bool>>>>,
}

#[derive(Debug, Clone)]
pub struct Node {
    /// `myUID`: o contador global de criação.
    pub uid: u32,
    pub kind: i32,
    pub stn: Option<Stn>,
    pub lvl: Level,
    pub data: Data,
}
