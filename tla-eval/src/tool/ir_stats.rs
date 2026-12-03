//! Os contadores do IR. Dois gêmeos, escolhidos em tempo de compilação pela feature `ir-stats`
//! (desligada por padrão): `on.rs` conta e relata, `off.rs` compila para nada (CD-TLARS-089).

#[cfg(feature = "ir-stats")]
mod on;

#[cfg(feature = "ir-stats")]
pub use on::*;

#[cfg(not(feature = "ir-stats"))]
mod off;

#[cfg(not(feature = "ir-stats"))]
pub use off::*;
