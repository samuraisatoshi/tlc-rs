//! A trava dos campos mutáveis do avaliador e do estado: a mesma trava dos valores com estado
//! (`tla_value::spin`). O original é uma JVM de uma thread só; aqui um valor (`OpLambdaValue`,
//! `FcnLambdaValue`, ...) pode ser lido por várias threads de verificação, então cada campo
//! mutável guarda a sua própria trava.

pub use tla_value::spin::{lock, Spin, SpinGuard};
