//! A busca em largura do TLC com um worker: fila de estados, conjunto de impressões digitais, registro do predecessor de cada estado (o traço), a busca com as paradas por erro e o ponto de entrada que verifica uma especificação e o `.cfg` dela.
//!
//! Derivado de `tlc2/tool/ModelChecker.java`, `Worker.java`, `TLCTrace.java`, `ConcurrentTLCTrace.java`, `tlc2/tool/queue/StateQueue.java`, `tlc2/tool/fp/FPSet.java` e `tlc2/TLC.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

#![forbid(unsafe_code)]

mod cdcl_lrat;
pub mod cdcl_oracle;
mod checker;
pub mod checkpoint;
mod engine;
pub mod exit_status;
pub mod inductive;
pub mod liveness;
pub mod mermaid_dump;
mod options;
mod post_parse;
pub mod probability;
pub mod proof_cert;
mod replay;
mod report;
mod run;
pub mod simulator;
pub mod store;
pub mod symbolic;
pub mod threads;
pub mod trace_validate;
mod trace_validate_match;
pub mod witness_port;
pub mod witness_waypoints;
mod writer;

pub use checker::{CheckOutcome, Checker};
pub use engine::{
    last_report, last_vacuity_checked, last_vacuity_count, proof_cert_count,
    refinement_witness_count, sym_quotient_used, temporal_exists_used, used_ee_liveness,
    EngineChoice, EngineFactory, EngineKind, EngineReport,
};
pub use mermaid_dump::{MermaidCollector, MermaidGraph};
pub use run::{
    check_spec, probe_recover, process, CheckRequest, CheckRun, Defect, DumpOptions, ExtOptions,
    LnCheck, Mode, Outcome, ProcessOptions, ProcessRequest, RecoverProbe, VacuityMode,
};
