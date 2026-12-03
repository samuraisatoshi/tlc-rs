//! O token que o léxico entrega ao parser: a espécie, o texto e a posição no fonte.

pub use crate::token_kind::TokenKind;

/// Um token com o texto exato que casou e a linha e a coluna (a partir de 1) do primeiro e do
/// último caractere. A coluna conta como o JavaCC: a tabulação avança até o próximo múltiplo
/// de 8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub image: String,
    pub begin_line: u32,
    pub begin_column: u32,
    pub end_line: u32,
    pub end_column: u32,
    /// Os comentários (`SPECIAL_TOKEN`) que vêm logo antes do token, na ordem do texto, cada um
    /// com a imagem que o JavaCC lhe dá: tudo desde o fim do token anterior (os comentários
    /// aninhados chegam em pedaços). O parser os usa como pré-comentários do nó do token.
    pub comments: Vec<String>,
}
