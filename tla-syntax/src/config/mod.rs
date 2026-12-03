//! O leitor do `.cfg` do TLC (o arquivo de configuração de um modelo). O TLC não tem gramática
//! para ele: lê os tokens do léxico de TLA+ e decide com um laço escrito à mão. Este módulo
//! reproduz o laço, com os mesmos vereditos, o mesmo conteúdo lido e as mesmas mensagens.
//!
//! Derivado de `tlc2/tool/impl/ModelConfig.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

mod error;
mod model;
mod reader;
#[cfg(test)]
mod tests;

pub use error::{ConfigFailure, FailureKind};
pub use model::{ConfigValue, ConstantLine, ModelConfig};

/// Lê o texto de um `.cfg`. Recusa o que o TLC recusaria, e do mesmo jeito.
pub fn parse_config(text: &str) -> Result<ModelConfig, ConfigFailure> {
    reader::Reader::parse(text)
}
