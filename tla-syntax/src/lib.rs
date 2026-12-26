//! Sintaxe de TLA+ e do `.cfg` para o tla-rs. Esta camada traz o léxico e o leitor de `.cfg`
//! (card CD-TLARS-002); o parser e a árvore sintática vêm depois. Não depende de nenhuma crate
//! externa.
//!
//! Derivado do analisador léxico do TLA+ Tools (SANY) e do leitor de `.cfg` do TLC, tag v1.7.4,
//! licença MIT: veja NOTICE.

#![forbid(unsafe_code)]

pub mod config;
pub mod lexer;
pub mod parser;
pub mod standard_modules;
pub mod token;
mod token_kind;
