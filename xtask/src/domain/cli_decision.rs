//! A decisão que o ASB toma sobre uma execução do TLC (card CD-TLARS-007): o handler junta stdout
//! e stderr, guarda os últimos 64 KiB e chama o modelo de válido se, e só se, a frase de sucesso
//! aparece nesse texto. O código de saída não entra (`formalspec_tlc.go`, observado em
//! 2026-10-17 e relido em 2026-10-25).

use super::errors::{Result, XtaskError};
use super::run::RunStatus;

/// A frase exata que o ASB procura.
pub const SUCCESS_PHRASE: &str = "Model checking completed. No error has been found.";
/// O tanto de saída que o ASB guarda: os últimos bytes (`tlcMaxOutputBytes`).
pub const ASB_OUTPUT_TAIL_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Valid,
    Invalid,
    /// O jar passou do prazo ou foi morto por sinal: o ASB teria dado erro de tempo, e não há
    /// decisão a comparar.
    Timeout,
    /// As execuções do jar discordam entre si: não há decisão estável a comparar.
    Unstable,
}

impl Decision {
    pub fn label(self) -> &'static str {
        match self {
            Decision::Valid => "valid",
            Decision::Invalid => "invalid",
            Decision::Timeout => "excluded:timeout",
            Decision::Unstable => "excluded:unstable",
        }
    }
}

/// O texto que o ASB examina: stdout e stderr juntos, cortados nos últimos 64 KiB (sem partir um
/// caractere em dois).
pub fn asb_view(stdout: &str, stderr: &str) -> String {
    let mut combined = String::with_capacity(stdout.len() + stderr.len());
    combined.push_str(stdout);
    combined.push_str(stderr);
    if combined.len() <= ASB_OUTPUT_TAIL_BYTES {
        return combined;
    }
    let mut start = combined.len() - ASB_OUTPUT_TAIL_BYTES;
    while !combined.is_char_boundary(start) {
        start += 1;
    }
    combined[start..].to_string()
}

/// A decisão do ASB sobre uma execução.
pub fn valid_in(stdout: &str, stderr: &str) -> bool {
    asb_view(stdout, stderr).contains(SUCCESS_PHRASE)
}

/// Uma execução, como a decisão a lê: o término e as duas saídas.
pub struct Observed<'a> {
    pub status: &'a RunStatus,
    pub stdout: &'a str,
    pub stderr: &'a str,
}

/// A decisão de um par a partir de duas execuções ou mais da chamada exata do ASB.
pub fn decide(id: &str, attempts: &[Observed<'_>]) -> Result<Decision> {
    if attempts.len() < 2 {
        return Err(XtaskError::Corpus(format!(
            "{id}: a decisão precisa de ao menos duas execuções do jar"
        )));
    }
    if attempts
        .iter()
        .any(|a| matches!(a.status, RunStatus::TimedOut | RunStatus::Signaled))
    {
        return Ok(Decision::Timeout);
    }
    let first = valid_in(attempts[0].stdout, attempts[0].stderr);
    if attempts[1..]
        .iter()
        .any(|a| valid_in(a.stdout, a.stderr) != first)
    {
        return Ok(Decision::Unstable);
    }
    Ok(if first {
        Decision::Valid
    } else {
        Decision::Invalid
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen<'a>(status: &'a RunStatus, stdout: &'a str) -> Observed<'a> {
        Observed {
            status,
            stdout,
            stderr: "",
        }
    }

    #[test]
    fn the_phrase_in_stdout_or_stderr_makes_the_model_valid() {
        assert!(valid_in(
            "a\nModel checking completed. No error has been found.\nb",
            ""
        ));
        assert!(valid_in(
            "",
            "Model checking completed. No error has been found."
        ));
        assert!(!valid_in(
            "Model checking completed. 1 error has been found.",
            ""
        ));
    }

    #[test]
    fn only_the_last_64_kib_are_examined() {
        let early = format!("{SUCCESS_PHRASE}\n{}", "x".repeat(ASB_OUTPUT_TAIL_BYTES));
        assert!(!valid_in(&early, ""), "a frase ficou fora do corte");
        let late = format!("{}\n{SUCCESS_PHRASE}\n", "x".repeat(ASB_OUTPUT_TAIL_BYTES));
        assert!(valid_in(&late, ""));
        let multibyte = format!("é{}", "é".repeat(ASB_OUTPUT_TAIL_BYTES));
        assert_eq!(
            asb_view(&multibyte, "").len() % 2,
            0,
            "não parte um caractere"
        );
    }

    #[test]
    fn two_agreeing_executions_give_the_decision_and_disagreement_is_unstable() {
        let exit0 = RunStatus::Exited(0);
        let exit12 = RunStatus::Exited(12);
        let ok = SUCCESS_PHRASE;
        let valid = decide("A", &[seen(&exit0, ok), seen(&exit0, ok)]).expect("decisão");
        assert_eq!(valid, Decision::Valid);
        assert_eq!(valid.label(), "valid");
        let invalid =
            decide("A", &[seen(&exit12, "Error"), seen(&exit12, "Error")]).expect("decisão");
        assert_eq!(invalid, Decision::Invalid);
        let unstable = decide("A", &[seen(&exit0, ok), seen(&exit12, "Error")]).expect("decisão");
        assert_eq!(unstable, Decision::Unstable);
    }

    #[test]
    fn a_timeout_has_no_decision_and_one_execution_is_not_enough() {
        let timed_out = RunStatus::TimedOut;
        let exit0 = RunStatus::Exited(0);
        let class =
            decide("A", &[seen(&timed_out, ""), seen(&exit0, SUCCESS_PHRASE)]).expect("decisão");
        assert_eq!(class, Decision::Timeout);
        assert_eq!(class.label(), "excluded:timeout");
        let error = decide("A", &[seen(&exit0, SUCCESS_PHRASE)]).expect_err("uma só");
        assert!(error.to_string().contains("duas execuções"), "{error}");
    }
}
