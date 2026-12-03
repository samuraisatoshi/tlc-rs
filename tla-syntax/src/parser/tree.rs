//! A árvore sintática que o parser entrega: os nós em ordem de criação, cada um com os índices
//! dos filhos na ordem de `heirs()`, e o resultado de uma execução do parser.

use super::generated::node_images::KIND_NAMES;

/// Um nó da árvore (`SyntaxTreeNode`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeNode {
    pub kind: i32,
    pub image: String,
    /// `location[0..4]`: linha e coluna do início, linha e coluna do fim.
    pub location: [i32; 4],
    /// O comprimento do array `zero`, ou `None` se ele é nulo (`local()` é `zero != null`).
    pub zero_len: Option<usize>,
    pub one_len: Option<usize>,
    /// Os filhos na ordem de `heirs()`: primeiro `zero`, depois `one`. Cada um é um índice em
    /// `SyntaxTree::nodes`, ou `None` se o elemento é `null`.
    pub children: Vec<Option<usize>>,
    /// Os pré-comentários do nó (só nós de token os têm).
    pub comments: Vec<String>,
    /// O nome do módulo a que o nó pertence (`getFilename()`); `None` nos nós criados antes de o
    /// parser saber o nome do módulo.
    pub file_name: Option<String>,
    /// `originalImage`: a imagem antes de o parser trocar o número de passo de prova pelo
    /// corrigido (`<*>` e `<+>` viram o nível; zeros à esquerda saem).
    pub original_image: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxTree {
    pub nodes: Vec<TreeNode>,
    pub root: usize,
}

/// Uma exceção de Java que escapou de `parse()` (a classe e a mensagem).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaException {
    pub class: String,
    pub message: String,
}

/// O que `TLAplusParser.parse()` deixa: a árvore (se não houve erro), cada `ParseError` e o texto
/// que ele imprimiu, ou a exceção que o interrompeu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseOutcome {
    pub tree: Option<SyntaxTree>,
    pub errors: Vec<String>,
    pub stdout: String,
    pub exception: Option<JavaException>,
    /// Os módulos que `EXTENDS` e `INSTANCE` pedem (`dependencies()`).
    pub dependencies: Vec<String>,
}

/// O nome da constante de um kind: `TLAplusParserConstants` para tokens, `N_*` para nós.
pub fn kind_name(kind: i32) -> String {
    usize::try_from(kind)
        .ok()
        .and_then(|index| KIND_NAMES.get(index))
        .filter(|name| !name.is_empty())
        .map_or_else(|| format!("kind#{kind}"), |name| (*name).to_string())
}
