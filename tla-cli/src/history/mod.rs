//! O histórico de execuções do `tlc-rs` (card CD-TLARS-020): cada execução, quando pedido, é guardada numa pasta gerenciada associada ao hash do trabalho, e o histórico se lista e se limpa por comando. Recurso novo do tla-rs, opcional e desligado por padrão (decisão D22), sem nada do ASB (D21).

pub mod command;
pub mod home;
pub mod id;
pub mod job;
pub mod live_cmd;
pub mod meta;
pub mod recorder;
pub mod request;
pub mod retention;
pub mod runs;
#[cfg(test)]
pub(crate) mod testing;
pub mod wiring;
