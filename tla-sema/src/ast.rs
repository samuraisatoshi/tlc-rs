//! As espécies dos nós semânticos (`ASTConstants`) e os nomes dos operadores embutidos que a
//! análise cria ou procura pelo nome.
//!
//! Derivado de `tla2sany/semantic/ASTConstants.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

pub const MODULE_KIND: i32 = 1;
pub const CONSTANT_DECL_KIND: i32 = 2;
pub const VARIABLE_DECL_KIND: i32 = 3;
pub const BOUND_SYMBOL_KIND: i32 = 4;
pub const USER_DEFINED_OP_KIND: i32 = 5;
pub const MODULE_INSTANCE_KIND: i32 = 6;
pub const BUILT_IN_KIND: i32 = 7;
pub const OP_ARG_KIND: i32 = 8;
pub const OP_APPL_KIND: i32 = 9;
pub const LET_IN_KIND: i32 = 10;
pub const FORMAL_PARAM_KIND: i32 = 11;
pub const THEOREM_KIND: i32 = 12;
pub const SUBST_IN_KIND: i32 = 13;
pub const ASSUME_PROVE_KIND: i32 = 14;
pub const NUMERAL_KIND: i32 = 16;
pub const DECIMAL_KIND: i32 = 17;
pub const STRING_KIND: i32 = 18;
pub const AT_NODE_KIND: i32 = 19;
pub const ASSUME_KIND: i32 = 20;
pub const INSTANCE_KIND: i32 = 21;
pub const NEW_SYMB_KIND: i32 = 22;
pub const THM_OR_ASSUMP_DEF_KIND: i32 = 23;
pub const NEW_CONSTANT_KIND: i32 = 24;
pub const NEW_VARIABLE_KIND: i32 = 25;
pub const NEW_STATE_KIND: i32 = 26;
pub const NEW_ACTION_KIND: i32 = 27;
pub const NEW_TEMPORAL_KIND: i32 = 28;
pub const LABEL_KIND: i32 = 29;
pub const AP_SUBST_IN_KIND: i32 = 30;
pub const USE_KIND: i32 = 31;
pub const HIDE_KIND: i32 = 32;
pub const LEAF_PROOF_KIND: i32 = 33;
pub const NON_LEAF_PROOF_KIND: i32 = 34;
pub const QED_STEP_KIND: i32 = 35;
pub const DEF_STEP_KIND: i32 = 36;
pub const NUMBERED_PROOF_STEP_KIND: i32 = 37;

/// `ASTConstants.kinds`: o nome de cada espécie, para as mensagens internas.
pub const KIND_NAMES: [&str; 38] = [
    "",
    "ModuleKind",
    "ConstantDeclKind",
    "VariableDeclKind",
    "BoundSymbolKind",
    "UserDefinedOpKind",
    "ModuleInstanceKind",
    "BuiltInKind",
    "OpArgKind",
    "OpApplKind",
    "LetInKind",
    "FormalParamKind",
    "TheoremKind",
    "SubstInKind",
    "AssumeProveKind",
    "ProofKind",
    "NumeralKind",
    "DecimalKind",
    "StringKind",
    "AtNodeKind",
    "AssumeKind",
    "InstanceKind",
    "NewSymbKind",
    "ThmOrAssumpDefKind",
    "NewConstantKind",
    "NewVariableKind",
    "NewStateKind",
    "NewActionKind",
    "NewTemporalKind",
    "LabelKind",
    "APSubstInKind",
    "UseKind",
    "HideKind",
    "LeafProofKind",
    "NonLeafProofKind",
    "QEDStepKind",
    "DefStepKind",
    "NumberedProofStepKind",
];

pub const OP_AA: &str = "$AngleAct";
pub const OP_BC: &str = "$BoundedChoose";
pub const OP_BE: &str = "$BoundedExists";
pub const OP_BF: &str = "$BoundedForall";
pub const OP_CASE: &str = "$Case";
pub const OP_CP: &str = "$CartesianProd";
pub const OP_CL: &str = "$ConjList";
pub const OP_DL: &str = "$DisjList";
pub const OP_EXC: &str = "$Except";
pub const OP_FA: &str = "$FcnApply";
pub const OP_FC: &str = "$FcnConstructor";
pub const OP_ITE: &str = "$IfThenElse";
pub const OP_NRFS: &str = "$NonRecursiveFcnSpec";
pub const OP_PAIR: &str = "$Pair";
pub const OP_RC: &str = "$RcdConstructor";
pub const OP_RS: &str = "$RcdSelect";
pub const OP_RFS: &str = "$RecursiveFcnSpec";
pub const OP_SEQ: &str = "$Seq";
pub const OP_SA: &str = "$SquareAct";
pub const OP_SE: &str = "$SetEnumerate";
pub const OP_SF: &str = "$SF";
pub const OP_SOA: &str = "$SetOfAll";
pub const OP_SOR: &str = "$SetOfRcds";
pub const OP_SOF: &str = "$SetOfFcns";
pub const OP_SSO: &str = "$SubsetOf";
pub const OP_TUP: &str = "$Tuple";
pub const OP_TE: &str = "$TemporalExists";
pub const OP_TF: &str = "$TemporalForall";
pub const OP_UC: &str = "$UnboundedChoose";
pub const OP_UE: &str = "$UnboundedExists";
pub const OP_UF: &str = "$UnboundedForall";
pub const OP_WF: &str = "$WF";
pub const OP_NOP: &str = "$Nop";
pub const OP_QED: &str = "$Qed";
pub const OP_PFCASE: &str = "$Pfcase";
pub const OP_HAVE: &str = "$Have";
pub const OP_TAKE: &str = "$Take";
pub const OP_PICK: &str = "$Pick";
pub const OP_WITNESS: &str = "$Witness";
pub const OP_SUFFICES: &str = "$Suffices";
pub const OP_PRIME: &str = "'";

/// `LevelConstants`.
pub const CONSTANT_LEVEL: i32 = 0;
pub const VARIABLE_LEVEL: i32 = 1;
pub const ACTION_LEVEL: i32 = 2;
pub const TEMPORAL_LEVEL: i32 = 3;
pub const MIN_LEVEL: i32 = 0;
pub const MAX_LEVEL: i32 = 3;
