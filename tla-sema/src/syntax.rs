//! O acesso da análise semântica à árvore sintática: um nó do parser (que mora na árvore de um
//! módulo) ou um nó sintético que o próprio SANY cria (os embutidos, `nullSTN`, os nós de `@`).
//!
//! Derivado de `tla2sany/parser/SyntaxTreeNode.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use std::sync::Arc;

use tla_syntax::parser::SyntaxTree;

use crate::location::{Location, BUILTINS_MODULE};

/// Um nó sintético, sem árvore: o que `new SyntaxTreeNode(...)` cria dentro da análise.
#[derive(Debug)]
pub struct Synthetic {
    pub kind: i32,
    pub image: String,
    pub file_name: Option<String>,
    pub location: [i32; 4],
    pub zero: Option<Vec<Stn>>,
    pub one: Option<Vec<Stn>>,
}

/// Um `SyntaxTreeNode` para a análise. Barato de copiar.
#[derive(Debug, Clone)]
pub enum Stn {
    Tree { tree: Arc<SyntaxTree>, index: usize },
    Synthetic(Arc<Synthetic>),
}

impl Stn {
    pub fn root(tree: &Arc<SyntaxTree>) -> Stn {
        Stn::Tree {
            tree: Arc::clone(tree),
            index: tree.root,
        }
    }

    /// `new SyntaxTreeNode(us)`: o nó de um operador embutido (`kind` 0, módulo
    /// `--TLA+ BUILTINS--`, posição zerada, sem filhos).
    pub fn builtin(image: &str) -> Stn {
        Stn::Synthetic(Arc::new(Synthetic {
            kind: 0,
            image: image.to_string(),
            file_name: Some(BUILTINS_MODULE.to_string()),
            location: [0; 4],
            zero: Some(Vec::new()),
            one: Some(Vec::new()),
        }))
    }

    /// `SyntaxTreeNode.nullSTN`.
    pub fn null_stn() -> Stn {
        Stn::builtin("***I do not exist***")
    }

    pub fn synthetic(
        kind: i32,
        image: &str,
        file_name: Option<String>,
        zero: Option<Vec<Stn>>,
        one: Option<Vec<Stn>>,
    ) -> Stn {
        let mut stn = Synthetic {
            kind,
            image: image.to_string(),
            file_name,
            location: [0; 4],
            zero,
            one,
        };
        stn.location = location_of_children(&stn.zero, &stn.one);
        Stn::Synthetic(Arc::new(stn))
    }

    pub fn kind(&self) -> i32 {
        match self {
            Stn::Tree { tree, index } => tree.nodes[*index].kind,
            Stn::Synthetic(node) => node.kind,
        }
    }

    pub fn is_kind(&self, kind: i32) -> bool {
        self.kind() == kind
    }

    /// `getImage()` e `getUS()`.
    pub fn image(&self) -> String {
        match self {
            Stn::Tree { tree, index } => tree.nodes[*index].image.clone(),
            Stn::Synthetic(node) => node.image.clone(),
        }
    }

    /// `originalImage`: a imagem antes de o parser trocar o número de passo de prova.
    pub fn original_image(&self) -> Option<String> {
        match self {
            Stn::Tree { tree, index } => tree.nodes[*index].original_image.clone(),
            Stn::Synthetic(_) => None,
        }
    }

    /// `getFilename()`.
    pub fn file_name(&self) -> Option<String> {
        match self {
            Stn::Tree { tree, index } => tree.nodes[*index].file_name.clone(),
            Stn::Synthetic(node) => node.file_name.clone(),
        }
    }

    /// `location[0..4]`: linha e coluna do início, linha e coluna do fim.
    pub fn coordinates(&self) -> [i32; 4] {
        match self {
            Stn::Tree { tree, index } => tree.nodes[*index].location,
            Stn::Synthetic(node) => node.location,
        }
    }

    /// `getLocation()`.
    pub fn location(&self) -> Location {
        let [bl, bc, el, ec] = self.coordinates();
        Location::new(self.file_name(), bl, bc, el, ec)
    }

    /// `heirs()`: `zero` seguido de `one`.
    pub fn heirs(&self) -> Vec<Stn> {
        match self {
            Stn::Tree { tree, index } => tree.nodes[*index]
                .children
                .iter()
                .map(|child| Stn::Tree {
                    tree: Arc::clone(tree),
                    index: child.expect("NullPointerException: filho nulo na árvore sintática"),
                })
                .collect(),
            Stn::Synthetic(node) => {
                let mut all = Vec::new();
                all.extend(node.zero.iter().flatten().cloned());
                all.extend(node.one.iter().flatten().cloned());
                all
            }
        }
    }

    fn part(&self, take_zero: bool) -> Option<Vec<Stn>> {
        match self {
            Stn::Tree { tree, index } => {
                let node = &tree.nodes[*index];
                let (len, other) = if take_zero {
                    (node.zero_len, 0)
                } else {
                    (node.one_len, node.zero_len.unwrap_or(0))
                };
                let len = len?;
                let start = if take_zero { 0 } else { other };
                Some(
                    node.children[start..start + len]
                        .iter()
                        .map(|child| Stn::Tree {
                            tree: Arc::clone(tree),
                            index: child
                                .expect("NullPointerException: filho nulo na árvore sintática"),
                        })
                        .collect(),
                )
            }
            Stn::Synthetic(node) => {
                if take_zero {
                    node.zero.clone()
                } else {
                    node.one.clone()
                }
            }
        }
    }

    /// `zero()`: nulo (`None`) quando o array é nulo.
    pub fn zero(&self) -> Option<Vec<Stn>> {
        self.part(true)
    }

    /// `one()`.
    pub fn one(&self) -> Option<Vec<Stn>> {
        self.part(false)
    }

    /// `local()`: `zero != null`.
    pub fn local(&self) -> bool {
        self.zero().is_some()
    }

    /// Mesmo nó (`==` de Java).
    pub fn same(&self, other: &Stn) -> bool {
        match (self, other) {
            (Stn::Tree { tree: a, index: i }, Stn::Tree { tree: b, index: j }) => {
                Arc::ptr_eq(a, b) && i == j
            }
            (Stn::Synthetic(a), Stn::Synthetic(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

/// `updateLocation()` de um nó criado pela análise: do começo mais cedo ao fim mais tarde.
fn location_of_children(zero: &Option<Vec<Stn>>, one: &Option<Vec<Stn>>) -> [i32; 4] {
    let mut location = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
    for child in zero.iter().chain(one.iter()).flatten() {
        let c = child.coordinates();
        if c[0] < location[0] || (c[0] == location[0] && c[1] < location[1]) {
            location[0] = c[0];
            location[1] = c[1];
        }
        if c[2] > location[2] || (c[2] == location[2] && c[3] > location[3]) {
            location[2] = c[2];
            location[3] = c[3];
        }
    }
    location
}
