//! Os operadores de TLA+ que o parser consulta: precedência, associatividade e posição. A tabela
//! vem de `ConfigConstants.defaultConfig`, como o SANY a carrega em `Configuration.load`.
//!
//! Derivado de `tla2sany/parser/Operator.java` e `Operators.java` do TLA+ Tools, tag v1.7.4
//! (commit 5a47802b). Licença MIT do original: veja NOTICE.

use std::collections::HashMap;
use std::sync::Arc;

use super::generated::operator_table::{OPERATORS, SYNONYMS};
use super::handles::Op;

pub(crate) const ASSOC_NONE: i32 = 0;
pub(crate) const ASSOC_LEFT: i32 = 1;
pub(crate) const ASSOC_RIGHT: i32 = 2;

pub(crate) const PREFIX: i32 = 1;
pub(crate) const POSTFIX: i32 = 2;
pub(crate) const INFIX: i32 = 3;
pub(crate) const NFIX: i32 = 4;

#[derive(Debug)]
pub(crate) struct Operator {
    id: String,
    low: i32,
    high: i32,
    assoc: i32,
    fix: i32,
}

impl Operator {
    pub(crate) fn identifier(&self) -> &str {
        &self.id
    }

    pub(crate) fn is_prefix(&self) -> bool {
        self.fix == PREFIX
    }

    pub(crate) fn is_infix(&self) -> bool {
        self.fix == INFIX || self.fix == NFIX
    }

    pub(crate) fn is_postfix(&self) -> bool {
        self.fix == POSTFIX
    }

    pub(crate) fn is_nfix(&self) -> bool {
        self.fix == NFIX
    }

    pub(crate) fn assoc_left(&self) -> bool {
        self.assoc == ASSOC_LEFT
    }

    pub(crate) fn assoc_right(&self) -> bool {
        self.assoc == ASSOC_RIGHT
    }

    /// `Operator.succ(left, right)`.
    pub(crate) fn succ(left: &Operator, right: &Operator) -> bool {
        left.low > right.high
    }

    /// `Operator.prec(left, right)`.
    pub(crate) fn prec(left: &Operator, right: &Operator) -> bool {
        left.high < right.low
    }
}

/// `Operators.resolveSynonym(name)`: o identificador do operador de `name` (`/\` vira `\land`),
/// ou o próprio `name` se ele não é operador da tabela.
pub fn resolve_synonym(name: &str) -> String {
    for &(template, matched) in SYNONYMS {
        if template == name && OPERATORS.iter().any(|entry| entry.0 == matched) {
            return matched.to_string();
        }
    }
    name.to_string()
}

/// A tabela de operadores (`Operators.DefinitionTable`) e o operador vazio.
pub(crate) struct Operators {
    table: HashMap<String, Arc<Operator>>,
    void: Arc<Operator>,
}

impl Operators {
    /// A tabela de `ConfigConstants.defaultConfig`, com os sinônimos apontando para o mesmo
    /// `Operator` do original.
    pub(crate) fn standard() -> Operators {
        let mut table = HashMap::new();
        for &(name, low, high, assoc, fix) in OPERATORS {
            let assoc = match assoc {
                "Left" => ASSOC_LEFT,
                "Right" => ASSOC_RIGHT,
                "None" => ASSOC_NONE,
                other => panic!("associatividade desconhecida na tabela de operadores: {other}"),
            };
            let fix = match fix {
                "infix" => INFIX,
                "prefix" => PREFIX,
                "postfix" => POSTFIX,
                "nfix" => NFIX,
                other => panic!("posição desconhecida na tabela de operadores: {other}"),
            };
            let op = Operator {
                id: name.to_string(),
                low,
                high,
                assoc,
                fix,
            };
            table.insert(name.to_string(), Arc::new(op));
        }
        for &(template, matched) in SYNONYMS {
            if let Some(op) = table.get(matched).cloned() {
                table.insert(template.to_string(), op);
            }
        }
        let void = Arc::new(Operator {
            id: "$$_void".to_string(),
            low: 0,
            high: 0,
            assoc: ASSOC_NONE,
            fix: INFIX,
        });
        Operators { table, void }
    }

    /// `Operators.getOperator(name)`.
    pub(crate) fn get(&self, name: &str) -> Op {
        self.table.get(name).cloned()
    }

    /// `Operator.VoidOperator()`: o operador vazio nasce na primeira chamada e interna o seu nome.
    pub(crate) fn void(&self) -> Arc<Operator> {
        tla_intern::intern(&self.void.id);
        Arc::clone(&self.void)
    }

    /// `Operators.getMixfix(op)`.
    pub(crate) fn mixfix(&self, op: &Arc<Operator>) -> Op {
        if op.is_prefix() {
            Some(Arc::clone(op))
        } else {
            let mixfix = format!("{}.", op.identifier());
            tla_intern::intern(&mixfix);
            self.get(&mixfix)
        }
    }
}
