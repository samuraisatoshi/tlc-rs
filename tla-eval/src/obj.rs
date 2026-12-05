//! O que um contexto, a tabela de definições e os objetos de ferramenta guardam: o `Object` de Java, que é um valor ou um nó semântico (um operador definido).
//!
//! Derivado de `tlc2/util/Context.java e tlc2/tool/Defns.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use tla_sema::graph::Nid;
use tla_value::Value;

/// Um `Object` guardado ou devolvido por uma consulta: um valor (inclusive os que o avaliador
/// define) ou um nó semântico (`OpDefNode`, `OpDeclNode`, `ThmOrAssumpDefNode`, ...).
#[derive(Debug, Clone)]
pub enum Obj {
    Value(Value),
    Node(Nid),
}

impl Obj {
    /// `obj instanceof Value`: o valor, se é um.
    pub fn as_value(&self) -> Option<&Value> {
        match self {
            Obj::Value(value) => Some(value),
            Obj::Node(_) => None,
        }
    }

    /// O nó, se é um.
    pub fn as_node(&self) -> Option<Nid> {
        match self {
            Obj::Node(node) => Some(*node),
            Obj::Value(_) => None,
        }
    }

    /// Uma cópia com objetos `Arc` novos quando é um valor.
    pub fn unshared_copy(&self) -> Obj {
        match self {
            Obj::Value(value) => Obj::Value(value.unshared_copy()),
            Obj::Node(node) => Obj::Node(*node),
        }
    }
}
