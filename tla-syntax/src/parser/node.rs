//! O nó da árvore sintática (`SyntaxTreeNode`) e a arena onde o parser os guarda.
//!
//! Derivado de `tla2sany/parser/SyntaxTreeNode.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use super::generated::node_images::SYNTAX_NODE_IMAGE;
use super::handles::{Arr, N};
use super::tokens::Tk;

/// Um nó. `zero` e `one` são os dois arrays de filhos de Java; nulo e vazio são diferentes
/// (`local()` é `zero != null`).
#[derive(Debug, Clone)]
pub(crate) struct Stn {
    pub(crate) kind: i32,
    pub(crate) image: String,
    pub(crate) zero: Option<Vec<N>>,
    pub(crate) one: Option<Vec<N>>,
    pub(crate) location: [i32; 4],
    pub(crate) file_name: Option<String>,
    pub(crate) pre_comments: Vec<String>,
    pub(crate) original_image: Option<String>,
}

/// A imagem que `SyntaxNodeImage[kind]` dá a um nó de gramática. A primeira vez que a tabela é
/// lida, o inicializador de `SyntaxTreeConstants` interna as imagens de todos os kinds, na ordem da
/// tabela (decisão D20).
pub(crate) fn node_image(kind: i32) -> String {
    tla_intern::once("SyntaxTreeConstants", || {
        for image in SYNTAX_NODE_IMAGE {
            tla_intern::intern(image);
        }
    });
    assert!(
        kind >= 0 && (kind as usize) < SYNTAX_NODE_IMAGE.len(),
        "ArrayIndexOutOfBoundsException: kind {kind}"
    );
    SYNTAX_NODE_IMAGE[kind as usize].to_string()
}

impl Stn {
    fn bare(kind: i32, image: String, file_name: Option<String>) -> Stn {
        Stn {
            kind,
            image,
            zero: None,
            one: None,
            location: [0; 4],
            file_name,
            pre_comments: Vec::new(),
            original_image: None,
        }
    }

    /// Os construtores `(fn, Token)` e `(fn, kind, Token)`: um nó de token, com os dois arrays
    /// vazios (`nullArray`) e os pré-comentários do token.
    pub(crate) fn from_token(file_name: Option<String>, kind: i32, token: &Tk) -> Stn {
        // `this.image = UniqueString.uniqueStringOf(t.image)`
        tla_intern::intern(token.image());
        let mut node = Stn::bare(kind, token.image().to_string(), file_name);
        node.zero = Some(Vec::new());
        node.one = Some(Vec::new());
        node.location = [
            token.begin_line,
            token.begin_column,
            token.end_line,
            token.end_column,
        ];
        node.pre_comments = token.comments.clone();
        node
    }

    pub(crate) fn with_children(
        file_name: Option<String>,
        kind: i32,
        zero: Option<Vec<N>>,
        one: Option<Vec<N>>,
    ) -> Stn {
        let mut node = Stn::bare(kind, node_image(kind), file_name);
        node.zero = zero;
        node.one = one;
        node
    }

    /// `updateLocation()`: do começo mais cedo ao fim mais tarde entre os filhos; sem filhos de
    /// verdade a posição fica nos valores sentinela.
    pub(crate) fn update_location(&mut self, nodes: &[Stn]) {
        let mut location = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
        for list in [&self.zero, &self.one].into_iter().flatten() {
            for child in list {
                let child = &nodes[child.index()].location;
                if child[0] < location[0] || (child[0] == location[0] && child[1] < location[1]) {
                    location[0] = child[0];
                    location[1] = child[1];
                }
                if child[2] > location[2] || (child[2] == location[2] && child[3] > location[3]) {
                    location[2] = child[2];
                    location[3] = child[3];
                }
            }
        }
        self.location = location;
    }

    /// `heirs()`: `zero` seguido de `one`; um array vazio se ambos forem nulos.
    pub(crate) fn heirs(&self) -> Arr {
        match (&self.zero, &self.one) {
            (None, None) => Arr::empty(),
            (zero, one) => {
                let mut all = Vec::new();
                all.extend(zero.iter().flatten());
                all.extend(one.iter().flatten());
                Arr::from_vec(all)
            }
        }
    }
}
