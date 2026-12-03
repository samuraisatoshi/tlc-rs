//! Os tipos pequenos que o código gerado do parser usa no lugar dos objetos Java: o nó da árvore
//! (`N`, um índice na arena do parser), o array de nós (`Arr`, anulável como em Java), o token
//! (`Tok`, um índice no buffer de tokens) e o operador.
//!
//! Derivado de `tla2sany/parser/SyntaxTreeNode.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use std::sync::Arc;

use super::operators::Operator;

/// Um token do buffer do parser: o índice dele. `NULL_TOK` é o `null` de Java.
pub(crate) type Tok = i32;
pub(crate) const NULL_TOK: Tok = -1;

/// Um nó da árvore sintática: o índice dele na arena. `N::NULL` é o `null` de Java.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct N(pub(crate) i32);

impl N {
    pub(crate) const NULL: N = N(-1);

    pub(crate) fn is_null(self) -> bool {
        self.0 < 0
    }

    /// O índice do nó; usar um `null` é o `NullPointerException` de Java.
    pub(crate) fn index(self) -> usize {
        assert!(!self.is_null(), "NullPointerException: nó nulo");
        self.0 as usize
    }
}

/// Um `SyntaxTreeNode[]` de Java: pode ser nulo, e os elementos também.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Arr(Option<Vec<N>>);

impl Arr {
    pub(crate) fn null() -> Arr {
        Arr(None)
    }

    pub(crate) fn empty() -> Arr {
        Arr(Some(Vec::new()))
    }

    /// `new SyntaxTreeNode[n]`: `n` elementos nulos.
    pub(crate) fn new(len: i32) -> Arr {
        assert!(len >= 0, "NegativeArraySizeException: {len}");
        Arr(Some(vec![N::NULL; len as usize]))
    }

    pub(crate) fn from_vec(items: Vec<N>) -> Arr {
        Arr(Some(items))
    }

    pub(crate) fn is_null(&self) -> bool {
        self.0.is_none()
    }

    pub(crate) fn items(&self) -> &[N] {
        self.0.as_deref().expect("NullPointerException: array nulo")
    }

    pub(crate) fn to_option(&self) -> Option<&Vec<N>> {
        self.0.as_ref()
    }

    pub(crate) fn len(&self) -> i32 {
        self.items().len() as i32
    }

    pub(crate) fn get(&self, index: i32) -> N {
        let items = self.items();
        assert!(
            index >= 0 && (index as usize) < items.len(),
            "ArrayIndexOutOfBoundsException: índice {index}, tamanho {}",
            items.len()
        );
        items[index as usize]
    }

    pub(crate) fn set(&mut self, index: i32, node: N) {
        let items = self.0.as_mut().expect("NullPointerException: array nulo");
        assert!(
            index >= 0 && (index as usize) < items.len(),
            "ArrayIndexOutOfBoundsException: índice {index}, tamanho {}",
            items.len()
        );
        items[index as usize] = node;
    }
}

/// Um `Operator` ou `null`. A identidade (`==` de Java) é a do ponteiro: sinônimos como `/\` e
/// `\land` apontam para o mesmo objeto.
pub(crate) type Op = Option<Arc<Operator>>;

/// `a == b` de Java entre dois `Operator`.
pub(crate) fn op_same(a: &Op, b: &Op) -> bool {
    match (a, b) {
        (Some(x), Some(y)) => Arc::ptr_eq(x, y),
        (None, None) => true,
        _ => false,
    }
}

/// `op.getIdentifier()`; um operador nulo é `NullPointerException`.
pub(crate) fn op_identifier(op: &Op) -> String {
    op.as_ref()
        .expect("NullPointerException: operador nulo")
        .identifier()
        .to_string()
}

/// `String.substring(begin, end)` sobre texto que o léxico produziu (unidades UTF-16 em Java; as
/// imagens que o parser corta são ASCII, ou o corte cairia fora delas).
pub(crate) fn java_substring(text: &str, begin: i32, end: i32) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    assert!(
        begin >= 0 && begin <= end && (end as usize) <= units.len(),
        "StringIndexOutOfBoundsException: begin {begin}, end {end}, length {}",
        units.len()
    );
    String::from_utf16_lossy(&units[begin as usize..end as usize])
}
