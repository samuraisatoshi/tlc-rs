//! Análise semântica de TLA+, reproduzindo o front-end do SANY (`tla2sany/semantic`,
//! `modanalyzer` e `configuration`) do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

#![forbid(unsafe_code)]

pub mod accessors;
pub mod analysis;
pub mod ast;
pub mod audit;
mod audit_walk;
pub mod context;
pub mod directives;
pub mod errors;
pub mod export;
pub mod generated;
pub mod generator;
pub mod graph;
pub mod history_soundness;
mod history_walk;
pub mod init;
pub mod java;
pub mod level;
pub mod location;
pub mod matching;
pub mod module;
pub mod nodes;
pub mod nodes_literal;
pub mod nodes_proof;
pub mod ontology_core;
pub mod ontology_extract;
pub mod ontology_lean;
mod ontology_lean_atoms;
mod ontology_lean_emit;
mod ontology_lean_emit_ref;
mod ontology_lean_extract;
pub mod ontology_lean_ir;
mod ontology_lean_prove;
mod ontology_lean_sets;
mod ontology_lean_types;
pub mod ontology_port;
pub mod op_appl_util;
pub mod proof_access;
pub mod sema;
pub mod spec;
pub mod subst;
pub mod symtab;
pub mod syntax;
