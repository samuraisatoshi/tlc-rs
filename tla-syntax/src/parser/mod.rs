//! O parser de TLA+: o do SANY (`tla2sany.parser.TLAplusParser`) reproduzido em Rust. As
//! produções e o lookahead sintático vêm do código que o JavaCC gerou (`generated/`, traduzido por
//! `xtask/generators/translate_parser.py`); o restante é o que a gramática chama (`helpers`,
//! `op_stack`, `proofs`...) e a maquinaria do JavaCC (`lookahead`, `errors`).
//!
//! O resultado de `parse` é conferido contra a árvore e as mensagens do jar pinado pelo comando
//! `parser-check` do xtask.
//!
//! Derivado de `javacc/tla+.jj` e do gerado `TLAplusParser.java` do TLA+ Tools, tag v1.7.4
//! (commit 5a47802b). Licença MIT do original: veja NOTICE.

mod bracket_stack;
mod driver;
mod errors;
mod fail;
mod generated;
mod handles;
mod helpers;
mod lookahead;
mod node;
mod op_stack;
mod operators;
mod proofs;
mod state;
#[cfg(test)]
mod tests;
mod tokens;
mod tree;
mod wrappers;

pub use driver::{install_quiet_hook, java_exception, parse};
/// As constantes de kind dos tokens (`TLAplusParserConstants`) e dos nós (`SyntaxTreeConstants`).
pub use generated::kinds;
pub use operators::resolve_synonym;
pub use tree::{kind_name, JavaException, ParseOutcome, SyntaxTree, TreeNode};

pub(crate) use fail::{Fail, PResult};
pub(crate) use handles::{java_substring, op_identifier, op_same, Arr, Op, Tok, N, NULL_TOK};
pub(crate) use state::Parser;
