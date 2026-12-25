//! O selo de integridade dos textos que o `tlc-rs` imprime para agents LLM (card CD-TLARS-022): o SHA-256, o formato do conjunto de textos (tópicos e apelidos), o manifesto de hashes e a conferência que o programa faz antes de imprimir.
//!
//! O que o selo protege: a edição simples do texto dentro do binário. O programa recalcula o hash do conjunto e o do tópico e os confere com o manifesto embutido; se não baterem, o texto não é impresso. O que o selo não protege: quem troca o texto e o manifesto embutido juntos, ou muda o código que confere, não é detectado de dentro do binário; isso exige uma âncora de fora (o manifesto versionado em `golden/`, o SHA-256 do executável fixado por quem chama).

#![forbid(unsafe_code)]

mod corpus;
mod manifest;
mod sha256;
mod verify;

pub use corpus::{Corpus, Topic};
pub use manifest::{Manifest, Row, CORPUS_ROW};
pub use sha256::{sha256_hex, to_hex, Sha256};
pub use verify::{verify, Sealed, Tamper, Verified};
