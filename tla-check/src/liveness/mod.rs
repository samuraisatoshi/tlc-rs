//! Liveness: representação, tableau, ordens de solução e verificador em memória, sem avaliação de predicados.

pub(crate) mod action_mask;
pub mod assume_guarantee;
pub(crate) mod assume_guarantee_fair;
pub mod ast_to_live;
mod ast_to_live_arrow;
pub mod be_graph;
pub mod bt_graph;
pub(crate) mod compact_bits;
pub(crate) mod compact_check;
mod compact_fp;
pub mod compact_graph;
#[cfg(test)]
mod compact_order_tests;
pub(crate) mod compact_product;
#[cfg(test)]
mod compact_tests;
pub(crate) mod compact_trace;
pub(crate) mod compact_view;
pub(crate) mod ext_temporal;
pub(crate) mod ext_views;
pub mod lasso_eval;
pub(crate) mod late_states;
#[cfg(test)]
mod late_tests;
pub mod live_check;
pub mod live_expr;
pub mod machine_closure;
pub mod machine_closure_diag;
pub(crate) mod machine_closure_product;
pub(crate) mod machine_closure_scc;
pub mod pem;
mod product_parts;
pub mod scc;
pub mod solution;
pub(crate) mod sym_emerson_sistla;
pub(crate) mod sym_quotient;
pub mod tb_graph;
pub mod tb_par;
pub mod te_liveness;
pub mod temporal_exists;
pub mod while_plus;
#[cfg(test)]
mod while_plus_tests;

pub use assume_guarantee::{
    verify_modular_assume_guarantee, ComponentContract, DischargeSpec, ModularVerdict,
};
pub use live_check::{Counterexample, LiveWorker};
pub use live_expr::LiveExpr;
pub use machine_closure_diag::{CausalClosureDiagnosis, CausalClosureKind};
pub use pem::ActionClassifyMode;
pub use solution::{
    process_liveness, process_liveness_with_ext, process_liveness_with_mode, OrderOfSolution,
};
