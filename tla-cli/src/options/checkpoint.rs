//! O `-checkpoint N`: o intervalo do ponto de checagem, em minutos, lido como o
//! `TLC.handleParameters` o lê (`Integer.parseInt` e a multiplicação que estoura em `int`).
//!
//! Derivado de `tlc2/TLC.java` (`handleParameters`) do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use super::numbers::parse_int;
use super::{usage, Stop};

impl super::Reader<'_> {
    /// `-checkpoint N`.
    pub(super) fn checkpoint(&mut self) -> Result<(), Stop> {
        let Some(text) = self.value() else {
            return usage("Error: checkpoint interval required.");
        };
        match parse_int(&text) {
            Some(minutes) => {
                // `chkptDuration = Integer.parseInt(args) * 1000 * 60` num `int`: o estouro muda o
                // sinal e o jar recusa.
                if minutes.wrapping_mul(1000).wrapping_mul(60) < 0 {
                    return usage("Error: expect a nonnegative integer for -checkpoint option.");
                }
                self.checkpoint = Some(minutes);
                self.hashed
                    .push(("-checkpoint".to_string(), minutes.to_string()));
            }
            None => {
                return usage(format!(
                    "Error: An integer for checkpoint interval is required. But encountered {text}"
                ))
            }
        }
        Ok(())
    }
}
