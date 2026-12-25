//! Os códigos dos operadores embutidos que o avaliador distingue (`OPCODE_*`) e a tabela que leva o nome de um operador ao seu código (`BuiltInOPs`).
//!
//! Derivado de `tlc2/tool/ToolGlobals.java e BuiltInOPs.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

pub const OPCODE_BC: i32 = 1;
pub const OPCODE_BE: i32 = 2;
pub const OPCODE_BF: i32 = 3;
pub const OPCODE_CASE: i32 = 4;
pub const OPCODE_CP: i32 = 5;
pub const OPCODE_CL: i32 = 6;
pub const OPCODE_DL: i32 = 7;
pub const OPCODE_EXC: i32 = 8;
pub const OPCODE_FA: i32 = 9;
pub const OPCODE_FC: i32 = 10;
pub const OPCODE_ITE: i32 = 11;
pub const OPCODE_NRFS: i32 = 12;
pub const OPCODE_PAIR: i32 = 13;
pub const OPCODE_RC: i32 = 14;
pub const OPCODE_RS: i32 = 15;
pub const OPCODE_RFS: i32 = 16;
pub const OPCODE_SEQ: i32 = 17;
pub const OPCODE_SE: i32 = 18;
pub const OPCODE_SOA: i32 = 19;
pub const OPCODE_SOR: i32 = 20;
pub const OPCODE_SOF: i32 = 21;
pub const OPCODE_SSO: i32 = 22;
pub const OPCODE_TUP: i32 = 23;
pub const OPCODE_UC: i32 = 24;
pub const OPCODE_UE: i32 = 25;
pub const OPCODE_UF: i32 = 26;
pub const OPCODE_LNOT: i32 = OPCODE_UF + 1;
pub const OPCODE_NEG: i32 = OPCODE_UF + 2;
pub const OPCODE_SUBSET: i32 = OPCODE_UF + 3;
pub const OPCODE_UNION: i32 = OPCODE_UF + 4;
pub const OPCODE_DOMAIN: i32 = OPCODE_UF + 5;
pub const OPCODE_ENABLED: i32 = OPCODE_UF + 8;
pub const OPCODE_EQ: i32 = OPCODE_ENABLED + 1;
pub const OPCODE_LAND: i32 = OPCODE_ENABLED + 2;
pub const OPCODE_LOR: i32 = OPCODE_ENABLED + 3;
pub const OPCODE_IMPLIES: i32 = OPCODE_ENABLED + 4;
pub const OPCODE_EQUIV: i32 = OPCODE_ENABLED + 5;
pub const OPCODE_NOTEQ: i32 = OPCODE_ENABLED + 6;
pub const OPCODE_SUBSETEQ: i32 = OPCODE_ENABLED + 7;
pub const OPCODE_IN: i32 = OPCODE_ENABLED + 8;
pub const OPCODE_NOTIN: i32 = OPCODE_ENABLED + 9;
pub const OPCODE_SETDIFF: i32 = OPCODE_ENABLED + 10;
pub const OPCODE_CAP: i32 = OPCODE_ENABLED + 11;
pub const OPCODE_NOP: i32 = OPCODE_ENABLED + 12;
pub const OPCODE_CUP: i32 = OPCODE_ENABLED + 13;
pub const OPCODE_PRIME: i32 = OPCODE_CUP + 1;
pub const OPCODE_UNCHANGED: i32 = OPCODE_CUP + 2;
pub const OPCODE_AA: i32 = OPCODE_CUP + 3;
pub const OPCODE_SA: i32 = OPCODE_CUP + 4;
pub const OPCODE_CDOT: i32 = OPCODE_CUP + 5;
pub const OPCODE_SF: i32 = OPCODE_CDOT + 1;
pub const OPCODE_WF: i32 = OPCODE_CDOT + 2;
pub const OPCODE_TE: i32 = OPCODE_CDOT + 3;
pub const OPCODE_TF: i32 = OPCODE_CDOT + 4;
pub const OPCODE_LEADTO: i32 = OPCODE_CDOT + 5;
pub const OPCODE_ARROW: i32 = OPCODE_CDOT + 6;
pub const OPCODE_BOX: i32 = OPCODE_CDOT + 7;
pub const OPCODE_DIAMOND: i32 = OPCODE_CDOT + 8;

/// `BuiltInOPs.getOpCode(name)`: o código do operador embutido de nome `name`; 0 para qualquer
/// outro nome (os operadores definidos pelo usuário).
pub fn op_code(name: &str) -> i32 {
    match name {
        "$AngleAct" => OPCODE_AA,
        "$BoundedChoose" => OPCODE_BC,
        "$BoundedExists" => OPCODE_BE,
        "$BoundedForall" => OPCODE_BF,
        "$Case" => OPCODE_CASE,
        "$CartesianProd" => OPCODE_CP,
        "$ConjList" => OPCODE_CL,
        "$DisjList" => OPCODE_DL,
        "$Except" => OPCODE_EXC,
        "$FcnApply" => OPCODE_FA,
        "$FcnConstructor" => OPCODE_FC,
        "$IfThenElse" => OPCODE_ITE,
        "$NonRecursiveFcnSpec" => OPCODE_NRFS,
        "$Pair" => OPCODE_PAIR,
        "$RcdConstructor" => OPCODE_RC,
        "$RcdSelect" => OPCODE_RS,
        "$RecursiveFcnSpec" => OPCODE_RFS,
        "$Seq" => OPCODE_SEQ,
        "$SquareAct" => OPCODE_SA,
        "$SetEnumerate" => OPCODE_SE,
        "$SF" => OPCODE_SF,
        "$SetOfAll" => OPCODE_SOA,
        "$SetOfRcds" => OPCODE_SOR,
        "$SetOfFcns" => OPCODE_SOF,
        "$SubsetOf" => OPCODE_SSO,
        "$Tuple" => OPCODE_TUP,
        "$TemporalExists" => OPCODE_TE,
        "$TemporalForall" => OPCODE_TF,
        "$UnboundedChoose" => OPCODE_UC,
        "$UnboundedExists" => OPCODE_UE,
        "$UnboundedForall" => OPCODE_UF,
        "$WF" => OPCODE_WF,
        "\\lnot" => OPCODE_LNOT,
        "SUBSET" => OPCODE_SUBSET,
        "UNION" => OPCODE_UNION,
        "DOMAIN" => OPCODE_DOMAIN,
        "[]" => OPCODE_BOX,
        "<>" => OPCODE_DIAMOND,
        "ENABLED" => OPCODE_ENABLED,
        "UNCHANGED" => OPCODE_UNCHANGED,
        "=" => OPCODE_EQ,
        "\\land" => OPCODE_LAND,
        "\\lor" => OPCODE_LOR,
        "=>" => OPCODE_IMPLIES,
        "\\cdot" => OPCODE_CDOT,
        "\\equiv" => OPCODE_EQUIV,
        "~>" => OPCODE_LEADTO,
        "-+->" => OPCODE_ARROW,
        "/=" => OPCODE_NOTEQ,
        "\\subseteq" => OPCODE_SUBSETEQ,
        "\\in" => OPCODE_IN,
        "\\notin" => OPCODE_NOTIN,
        "\\" => OPCODE_SETDIFF,
        "\\intersect" => OPCODE_CAP,
        "$Nop" => OPCODE_NOP,
        "\\union" => OPCODE_CUP,
        "'" => OPCODE_PRIME,
        _ => 0,
    }
}

/// `BuiltInOPs.isTemporal(opcode)`.
pub fn is_temporal(opcode: i32) -> bool {
    (OPCODE_SF..=OPCODE_DIAMOND).contains(&opcode)
}

/// `BuiltInOPs.isAction(opcode)`.
pub fn is_action(opcode: i32) -> bool {
    (OPCODE_PRIME..=OPCODE_CDOT).contains(&opcode)
}

/// `EvalControl`: as marcas que a avaliação carrega.
pub mod eval_control {
    pub const KEEP_LAZY: i32 = 1;
    pub const PRIMED: i32 = 1 << 1;
    pub const ENABLED: i32 = 1 << 2;
    pub const INIT: i32 = 1 << 3;
    pub const CLEAR: i32 = 0;
    pub const IGNORED_CACHE_FLAGS: i32 = KEEP_LAZY | INIT;

    #[inline]
    pub fn semantically_equivalent(c1: i32, c2: i32) -> bool {
        (c1 & !IGNORED_CACHE_FLAGS) == (c2 & !IGNORED_CACHE_FLAGS)
    }

    fn is_set(control: i32, constant: i32) -> bool {
        (control & constant) > 0
    }

    pub fn is_keep_lazy(control: i32) -> bool {
        is_set(control, KEEP_LAZY)
    }

    pub fn set_keep_lazy(control: i32) -> i32 {
        control | KEEP_LAZY
    }

    pub fn is_primed(control: i32) -> bool {
        is_set(control, PRIMED)
    }

    pub fn set_primed(control: i32) -> i32 {
        control | PRIMED
    }

    pub fn set_primed_if_enabled(control: i32) -> i32 {
        if is_enabled(control) {
            set_primed(control)
        } else {
            control
        }
    }

    pub fn is_enabled(control: i32) -> bool {
        is_set(control, ENABLED)
    }

    pub fn is_init(control: i32) -> bool {
        is_set(control, INIT)
    }
}
