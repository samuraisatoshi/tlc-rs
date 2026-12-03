//! As receitas de mutação: o que cada uma reescreve e com que bytes. Toda escolha (linha, token,
//! byte) sai de um xorshift semeado com o id do caso e o nome da receita, nunca do relógio nem da
//! ordem de geração.

use crate::domain::spec_case::SpecCase;

use super::{Mutant, MutantFile, SEED};

mod edit;
mod pluscal;

use edit::{
    bare_name, delete_line, drop_token, duplicate_definition, duplicate_line,
    duplicate_specification, inject_invalid_byte, insert_in_body, insert_line, missing_constant,
    nested_expression, no_init, swap_chars, synthetic_module, truncate_lines, unary_operator,
    wrong_type_constant,
};

/// O arquivo que a mutação reescreve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Target {
    Tla,
    Cfg,
}

/// A receita de mutação. Quinze tipos por spec: os que quebram sintaxe, os que quebram o `.cfg`
/// e os que forçam limite do analisador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MutationKind {
    Truncate25,
    Truncate50,
    Truncate75,
    DeleteLine,
    DropToken,
    DuplicateLine,
    SwapChars,
    CfgBadKey,
    CfgDropLine,
    CfgEmpty,
    TlaEmpty,
    DeepNesting,
    GiantNumber,
    NonUtf8,
    Unicode,
    UnicodeIdent,
    UnicodeCfg,
    BigInteger,
    DuplicateDefinition,
    MissingModule,
    CfgMissingConstant,
    CfgNoInit,
    CfgDuplicateSpec,
    CfgWrongType,
    WrongArity,
    PcalBreakAlgorithm,
    PcalDropEndAlgorithm,
    PcalDropEndIf,
    PcalDropEndWhile,
    PcalDropOr,
    PcalDuplicateLabel,
    PcalGotoMissing,
    PcalMacroArity,
    PcalCallMissing,
    PcalAwaitForWhen,
    PcalDuplicateGlobalVar,
}

impl MutationKind {
    /// A receita inteira, na ordem em que a régua a gera.
    pub fn all() -> [MutationKind; 36] {
        [
            MutationKind::Truncate25,
            MutationKind::Truncate50,
            MutationKind::Truncate75,
            MutationKind::DeleteLine,
            MutationKind::DropToken,
            MutationKind::DuplicateLine,
            MutationKind::SwapChars,
            MutationKind::CfgBadKey,
            MutationKind::CfgDropLine,
            MutationKind::CfgEmpty,
            MutationKind::TlaEmpty,
            MutationKind::DeepNesting,
            MutationKind::GiantNumber,
            MutationKind::NonUtf8,
            MutationKind::Unicode,
            MutationKind::UnicodeIdent,
            MutationKind::UnicodeCfg,
            MutationKind::BigInteger,
            MutationKind::DuplicateDefinition,
            MutationKind::MissingModule,
            MutationKind::CfgMissingConstant,
            MutationKind::CfgNoInit,
            MutationKind::CfgDuplicateSpec,
            MutationKind::CfgWrongType,
            MutationKind::WrongArity,
            MutationKind::PcalBreakAlgorithm,
            MutationKind::PcalDropEndAlgorithm,
            MutationKind::PcalDropEndIf,
            MutationKind::PcalDropEndWhile,
            MutationKind::PcalDropOr,
            MutationKind::PcalDuplicateLabel,
            MutationKind::PcalGotoMissing,
            MutationKind::PcalMacroArity,
            MutationKind::PcalCallMissing,
            MutationKind::PcalAwaitForWhen,
            MutationKind::PcalDuplicateGlobalVar,
        ]
    }

    /// As receitas que só editam o bloco `--algorithm`: elas valem quando o módulo tem uma.
    pub fn is_pluscal(self) -> bool {
        matches!(
            self,
            MutationKind::PcalBreakAlgorithm
                | MutationKind::PcalDropEndAlgorithm
                | MutationKind::PcalDropEndIf
                | MutationKind::PcalDropEndWhile
                | MutationKind::PcalDropOr
                | MutationKind::PcalDuplicateLabel
                | MutationKind::PcalGotoMissing
                | MutationKind::PcalMacroArity
                | MutationKind::PcalCallMissing
                | MutationKind::PcalAwaitForWhen
                | MutationKind::PcalDuplicateGlobalVar
        )
    }

    /// As receitas escolhidas por `--mutations`: cada fragmento é comparado com o rótulo, como o
    /// filtro de corpus. Sem fragmento, a família inteira.
    pub fn selected(only: Option<&[String]>) -> Vec<MutationKind> {
        MutationKind::all()
            .into_iter()
            .filter(|kind| match only {
                None => true,
                Some(fragments) => fragments
                    .iter()
                    .any(|fragment| kind.label().contains(fragment.as_str())),
            })
            .collect()
    }

    pub fn label(self) -> &'static str {
        match self {
            MutationKind::Truncate25 => "truncate-25",
            MutationKind::Truncate50 => "truncate-50",
            MutationKind::Truncate75 => "truncate-75",
            MutationKind::DeleteLine => "delete-line",
            MutationKind::DropToken => "drop-token",
            MutationKind::DuplicateLine => "duplicate-line",
            MutationKind::SwapChars => "swap-chars",
            MutationKind::CfgBadKey => "cfg-bad-key",
            MutationKind::CfgDropLine => "cfg-drop-line",
            MutationKind::CfgEmpty => "cfg-empty",
            MutationKind::TlaEmpty => "tla-empty",
            MutationKind::DeepNesting => "deep-nesting",
            MutationKind::GiantNumber => "giant-number",
            MutationKind::NonUtf8 => "non-utf8",
            MutationKind::Unicode => "unicode",
            MutationKind::UnicodeIdent => "unicode-ident",
            MutationKind::UnicodeCfg => "unicode-cfg",
            MutationKind::BigInteger => "big-integer",
            MutationKind::DuplicateDefinition => "duplicate-definition",
            MutationKind::MissingModule => "missing-module",
            MutationKind::CfgMissingConstant => "cfg-missing-constant",
            MutationKind::CfgNoInit => "cfg-no-init",
            MutationKind::CfgDuplicateSpec => "cfg-duplicate-spec",
            MutationKind::CfgWrongType => "cfg-wrong-type",
            MutationKind::WrongArity => "wrong-arity",
            MutationKind::PcalBreakAlgorithm => "pcal-break-algorithm",
            MutationKind::PcalDropEndAlgorithm => "pcal-drop-end-algorithm",
            MutationKind::PcalDropEndIf => "pcal-drop-end-if",
            MutationKind::PcalDropEndWhile => "pcal-drop-end-while",
            MutationKind::PcalDropOr => "pcal-drop-or",
            MutationKind::PcalDuplicateLabel => "pcal-duplicate-label",
            MutationKind::PcalGotoMissing => "pcal-goto-missing",
            MutationKind::PcalMacroArity => "pcal-macro-arity",
            MutationKind::PcalCallMissing => "pcal-call-missing",
            MutationKind::PcalAwaitForWhen => "pcal-await-for-when",
            MutationKind::PcalDuplicateGlobalVar => "pcal-duplicate-global-var",
        }
    }

    pub fn target(self) -> Target {
        match self {
            MutationKind::CfgBadKey
            | MutationKind::CfgDropLine
            | MutationKind::CfgEmpty
            | MutationKind::UnicodeCfg
            | MutationKind::CfgMissingConstant
            | MutationKind::CfgNoInit
            | MutationKind::CfgDuplicateSpec
            | MutationKind::CfgWrongType => Target::Cfg,
            _ => Target::Tla,
        }
    }
}

/// As mutações das receitas escolhidas por `--mutations` (um fragmento do rótulo basta). Receita
/// que não tem o que editar (as de PlusCal num módulo sem `--algorithm`, por exemplo) não vira caso.
pub fn mutations_selected(
    case: &SpecCase,
    tla: &[u8],
    cfg: &[u8],
    only: Option<&[String]>,
) -> Vec<Mutant> {
    MutationKind::selected(only)
        .into_iter()
        .filter_map(|kind| {
            let mut rng = Rng::new(seed_for(&case.id, kind.label()));
            let files = files_for(kind, case, tla, cfg, &mut rng);
            (!files.is_empty()).then(|| Mutant {
                id: format!("{}#{}", case.id, kind.label()),
                source: case.id.clone(),
                source_dir: case.dir.clone(),
                kind: kind.label(),
                tla_name: case.tla.clone(),
                cfg_name: case.cfg.clone(),
                files,
            })
        })
        .collect()
}

/// Os arquivos que a receita reescreve. As duas receitas de limite trocam também o `.cfg`: o
/// `.cfg` da spec de origem fala de operadores que o módulo sintético não tem, e o erro de
/// configuração esconderia o limite que a receita quer medir.
fn files_for(
    kind: MutationKind,
    case: &SpecCase,
    tla: &[u8],
    cfg: &[u8],
    rng: &mut Rng,
) -> Vec<MutantFile> {
    if kind.is_pluscal() {
        let text = String::from_utf8_lossy(tla).into_owned();
        return match pluscal::edit(kind, &text) {
            Some(bytes) => vec![MutantFile {
                name: case.tla.clone(),
                bytes,
            }],
            None => Vec::new(),
        };
    }
    match kind {
        MutationKind::DeepNesting | MutationKind::GiantNumber => {
            let expression = if kind == MutationKind::DeepNesting {
                nested_expression(50_000)
            } else {
                "9".repeat(4000)
            };
            vec![
                MutantFile {
                    name: case.tla.clone(),
                    bytes: synthetic_module(bare_name(&case.tla), &expression),
                },
                MutantFile {
                    name: case.cfg.clone(),
                    bytes: b"INIT Init\nNEXT Next\n".to_vec(),
                },
            ]
        }
        _ => match kind.target() {
            Target::Tla => vec![MutantFile {
                name: case.tla.clone(),
                bytes: mutate_tla(kind, tla, &case.tla, rng),
            }],
            Target::Cfg => vec![MutantFile {
                name: case.cfg.clone(),
                bytes: mutate_cfg(kind, cfg, rng),
            }],
        },
    }
}

fn mutate_tla(kind: MutationKind, bytes: &[u8], name: &str, rng: &mut Rng) -> Vec<u8> {
    let text = String::from_utf8_lossy(bytes).into_owned();
    match kind {
        MutationKind::Truncate25 => truncate_lines(&text, 25),
        MutationKind::Truncate50 => truncate_lines(&text, 50),
        MutationKind::Truncate75 => truncate_lines(&text, 75),
        MutationKind::DeleteLine => delete_line(&text, rng),
        MutationKind::DropToken => drop_token(&text, rng),
        MutationKind::DuplicateLine => duplicate_line(&text, rng),
        MutationKind::SwapChars => swap_chars(&text, rng),
        MutationKind::TlaEmpty => Vec::new(),
        MutationKind::DeepNesting => synthetic_module(bare_name(name), &nested_expression(50_000)),
        MutationKind::GiantNumber => synthetic_module(bare_name(name), &"9".repeat(4000)),
        MutationKind::NonUtf8 => inject_invalid_byte(&text, rng),
        MutationKind::Unicode => insert_line(&text, "\\* αβγ — ✓ 𝄞", rng),
        MutationKind::UnicodeIdent => insert_in_body(&text, "vαr == 1"),
        MutationKind::BigInteger => {
            insert_in_body(&text, "Big == 18446744073709551616\nASSUME Big > 0")
        }
        MutationKind::DuplicateDefinition => duplicate_definition(&text),
        MutationKind::MissingModule => insert_in_body(
            &text,
            &format!(
                "SELF == INSTANCE {}\nMISSING == INSTANCE ModuloAusenteXYZ",
                bare_name(name)
            ),
        ),
        MutationKind::WrongArity => insert_in_body(
            &text,
            &format!(
                "ASSUME {}(1, 2)",
                unary_operator(&text).unwrap_or_else(|| "Cardinality".to_string())
            ),
        ),
        MutationKind::CfgBadKey
        | MutationKind::CfgDropLine
        | MutationKind::CfgEmpty
        | MutationKind::UnicodeCfg
        | MutationKind::CfgMissingConstant
        | MutationKind::CfgNoInit
        | MutationKind::CfgDuplicateSpec
        | MutationKind::CfgWrongType => text.into_bytes(),
        // As de PlusCal são editadas em `pluscal::edit`, antes deste `match`.
        MutationKind::PcalBreakAlgorithm
        | MutationKind::PcalDropEndAlgorithm
        | MutationKind::PcalDropEndIf
        | MutationKind::PcalDropEndWhile
        | MutationKind::PcalDropOr
        | MutationKind::PcalDuplicateLabel
        | MutationKind::PcalGotoMissing
        | MutationKind::PcalMacroArity
        | MutationKind::PcalCallMissing
        | MutationKind::PcalAwaitForWhen
        | MutationKind::PcalDuplicateGlobalVar => text.into_bytes(),
    }
}

fn mutate_cfg(kind: MutationKind, bytes: &[u8], rng: &mut Rng) -> Vec<u8> {
    let text = String::from_utf8_lossy(bytes).into_owned();
    match kind {
        MutationKind::CfgBadKey => format!("BOGUSKEY\n{text}").into_bytes(),
        MutationKind::CfgDropLine => delete_line(&text, rng),
        MutationKind::CfgEmpty => Vec::new(),
        MutationKind::UnicodeCfg => format!("{text}\nCONSTANT\nvαr = 1\n").into_bytes(),
        MutationKind::CfgMissingConstant => missing_constant(&text),
        MutationKind::CfgNoInit => no_init(&text),
        MutationKind::CfgDuplicateSpec => duplicate_specification(&text),
        MutationKind::CfgWrongType => wrong_type_constant(&text, rng),
        _ => text.into_bytes(),
    }
}

/// xorshift64: pequeno, determinístico e sem dependência externa.
pub(super) struct Rng(u64);

impl Rng {
    pub(super) fn new(seed: u64) -> Rng {
        Rng(seed | 1)
    }

    pub(super) fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    pub(super) fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next() % n as u64) as usize
        }
    }
}

/// FNV-1a de 64 bits: a semente de cada mutação não depende da ordem de geração.
fn fnv1a(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x1000_0000_01b3);
    }
    hash
}

fn seed_for(id: &str, kind: &str) -> u64 {
    SEED ^ fnv1a(id) ^ fnv1a(kind)
}

#[cfg(test)]
mod tests;
