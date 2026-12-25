//! Quais pares do corpus entram na régua da busca (card CD-TLARS-006) e por que os outros ficam
//! de fora. A classe de cada par sai só do que o jar fez em duas execuções iguais (`-workers 1
//! -fp 0 -seed 1`), nunca de uma marca escrita à mão.

use super::errors::{Result, XtaskError};
use super::run::RunStatus;
use super::search_summary::SearchSummary;

/// Código de saída do TLC para propriedade violada. Cobre três casos: a propriedade temporal
/// (liveness), a propriedade de estado inicial e a propriedade de ação; só o primeiro depende da
/// checagem de liveness.
const EXIT_PROPERTY_VIOLATED: i32 = 13;
const EXIT_LIVENESS_EVALUATION_FAILED: i32 = 77;

fn is_temporal_violation_message(line: &str) -> bool {
    line == "Temporal properties were violated."
        || (line.starts_with("Temporal property ") && line.ends_with(" was violated."))
        || (line.starts_with("Temporal properties ") && line.ends_with(" were violated."))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exclusion {
    /// O jar passou do prazo ou foi morto por sinal: o espaço de estados é grande ou infinito.
    Timeout,
    /// O veredito do jar é uma violação de propriedade temporal, que só o card 009 reproduz.
    LivenessViolation,
    /// O veredito do jar é uma falha de avaliação na checagem de liveness (card 009).
    LivenessEvaluationFailure,
    /// As duas execuções do jar não deram o mesmo resumo.
    Unstable,
    /// O jar carregou uma classe Java do usuário que substitui operadores da spec.
    UserJavaOverride,
}

impl Exclusion {
    pub fn label(self) -> &'static str {
        match self {
            Exclusion::Timeout => "timeout",
            Exclusion::LivenessViolation => "liveness-violation",
            Exclusion::LivenessEvaluationFailure => "liveness-evaluation-failure",
            Exclusion::Unstable => "unstable",
            Exclusion::UserJavaOverride => "user-java-override",
        }
    }

    pub fn reason(self) -> &'static str {
        match self {
            Exclusion::Timeout => "o jar passou do prazo ou foi morto por sinal",
            Exclusion::LivenessViolation => {
                "o veredito do jar é propriedade temporal violada (card 009)"
            }
            Exclusion::LivenessEvaluationFailure => {
                "o veredito do jar é falha de avaliação na liveness (card 009)"
            }
            Exclusion::Unstable => "as duas execuções do jar deram resumos diferentes",
            Exclusion::UserJavaOverride => {
                "o jar carregou uma classe Java do usuário, que o verificador novo não carrega"
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckClass {
    /// O resumo inteiro se compara.
    Compare,
    /// O resumo inteiro se compara, mas o jar checou propriedades temporais que o verificador novo
    /// não checa: a paridade vale para o lado de segurança (término, contagens, profundidade).
    CompareSafetySide,
    Excluded(Exclusion),
}

impl CheckClass {
    pub fn label(self) -> String {
        match self {
            CheckClass::Compare => "compare".to_string(),
            CheckClass::CompareSafetySide => "compare-safety-side".to_string(),
            CheckClass::Excluded(why) => format!("excluded:{}", why.label()),
        }
    }

    pub fn reason(self) -> &'static str {
        match self {
            CheckClass::Compare => "",
            CheckClass::CompareSafetySide => {
                "o jar checou propriedades temporais; o verificador novo só checa segurança"
            }
            CheckClass::Excluded(why) => why.reason(),
        }
    }

    pub fn is_compared(self) -> bool {
        !matches!(self, CheckClass::Excluded(_))
    }
}

/// Uma execução do jar sobre o par, já resumida.
#[derive(Debug, Clone)]
pub struct Attempt {
    pub status: RunStatus,
    pub summary: SearchSummary,
}

/// Classifica um par pelas suas execuções (ao menos duas, para achar a instabilidade). A ordem das
/// regras importa: o prazo vem antes do veredito, e o veredito de liveness antes da instabilidade,
/// porque a checagem periódica de liveness é a única causa de instabilidade conhecida no jar.
pub fn classify(id: &str, attempts: &[Attempt]) -> Result<CheckClass> {
    let first = attempts
        .first()
        .filter(|_| attempts.len() >= 2)
        .ok_or_else(|| {
            XtaskError::Corpus(format!(
                "{id}: a classificação precisa de ao menos duas execuções do jar"
            ))
        })?;
    if attempts
        .iter()
        .any(|a| matches!(a.status, RunStatus::TimedOut | RunStatus::Signaled))
    {
        return Ok(CheckClass::Excluded(Exclusion::Timeout));
    }
    if attempts.iter().any(|a| a.summary.user_override) {
        return Ok(CheckClass::Excluded(Exclusion::UserJavaOverride));
    }
    match first.status.exit_code() {
        Some(EXIT_PROPERTY_VIOLATED)
            if first
                .summary
                .message
                .first()
                .map(String::as_str)
                .is_some_and(is_temporal_violation_message) =>
        {
            return Ok(CheckClass::Excluded(Exclusion::LivenessViolation))
        }
        Some(EXIT_LIVENESS_EVALUATION_FAILED) => {
            return Ok(CheckClass::Excluded(Exclusion::LivenessEvaluationFailure))
        }
        _ => {}
    }
    let reference = first.summary.render();
    if attempts[1..]
        .iter()
        .any(|a| a.summary.render() != reference)
    {
        return Ok(CheckClass::Excluded(Exclusion::Unstable));
    }
    if first.summary.temporal_checked {
        Ok(CheckClass::CompareSafetySide)
    } else {
        Ok(CheckClass::Compare)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::search_summary::summarize;

    fn attempt(code: i32, stdout: &str) -> Attempt {
        let status = RunStatus::Exited(code);
        Attempt {
            summary: summarize(&status, stdout, ""),
            status,
        }
    }

    const OK: &str = "1 states generated, 1 distinct states found, 0 states left on queue.\n";

    #[test]
    fn two_equal_executions_without_temporal_checks_are_compared_whole() {
        let class = classify("A", &[attempt(0, OK), attempt(0, OK)]).expect("classe");
        assert_eq!(class, CheckClass::Compare);
        assert_eq!(class.label(), "compare");
        assert!(class.is_compared() && class.reason().is_empty());
    }

    #[test]
    fn a_temporal_check_in_a_passing_spec_is_compared_on_the_safety_side() {
        let out = format!("Checking temporal properties for the complete state space\n{OK}");
        let class = classify("A", &[attempt(0, &out), attempt(0, &out)]).expect("classe");
        assert_eq!(class, CheckClass::CompareSafetySide);
        assert_eq!(class.label(), "compare-safety-side");
        assert!(class.is_compared() && !class.reason().is_empty());
    }

    #[test]
    fn exit_13_is_liveness_only_when_the_violated_property_is_temporal() {
        let temporal = format!("Error: Temporal properties were violated.\n\n{OK}");
        let class =
            classify("A", &[attempt(13, &temporal), attempt(13, &temporal)]).expect("classe");
        assert_eq!(class.label(), "excluded:liveness-violation");
        let named = format!("Error: Temporal property Prop was violated.\n\n{OK}");
        let class = classify("A", &[attempt(13, &named), attempt(13, &named)]).expect("classe");
        assert_eq!(class.label(), "excluded:liveness-violation");
        let plural = format!("Error: Temporal properties P1 and P2 were violated.\n\n{OK}");
        let class = classify("A", &[attempt(13, &plural), attempt(13, &plural)]).expect("classe");
        assert_eq!(class.label(), "excluded:liveness-violation");
        let initial = format!("Error: Property P is violated by the initial state:\nx = 1\n\n{OK}");
        let class = classify("A", &[attempt(13, &initial), attempt(13, &initial)]).expect("classe");
        assert_eq!(
            class,
            CheckClass::Compare,
            "propriedade de estado inicial é segurança"
        );
        let action = format!("Error: Action property AP is violated.\n{OK}");
        let class = classify("A", &[attempt(13, &action), attempt(13, &action)]).expect("classe");
        assert_eq!(
            class,
            CheckClass::Compare,
            "propriedade de ação é segurança"
        );
    }

    #[test]
    fn liveness_verdicts_and_timeouts_are_excluded_with_their_reason() {
        let class = classify("A", &[attempt(77, OK), attempt(77, OK)]).expect("classe");
        assert_eq!(class.label(), "excluded:liveness-evaluation-failure");
        let timed_out = Attempt {
            status: RunStatus::TimedOut,
            summary: summarize(&RunStatus::TimedOut, "", ""),
        };
        let class = classify("A", &[timed_out, attempt(0, OK)]).expect("classe");
        assert_eq!(class, CheckClass::Excluded(Exclusion::Timeout));
        assert!(!class.is_compared());
    }

    #[test]
    fn a_java_override_loaded_by_the_jar_takes_the_pair_out() {
        let out = format!(
            "Loading Get operator override from file:/x/A.class with signature: <Java Method>.\n{OK}"
        );
        let class = classify("A", &[attempt(0, &out), attempt(0, &out)]).expect("classe");
        assert_eq!(class.label(), "excluded:user-java-override");
        assert!(!class.is_compared());
    }

    #[test]
    fn different_summaries_between_executions_are_unstable() {
        let other = "2 states generated, 1 distinct states found, 0 states left on queue.\n";
        let class = classify("A", &[attempt(0, OK), attempt(0, other)]).expect("classe");
        assert_eq!(class, CheckClass::Excluded(Exclusion::Unstable));
    }

    #[test]
    fn a_single_execution_cannot_be_classified() {
        let error = classify("A", &[attempt(0, OK)]).expect_err("precisa de duas");
        assert!(error.to_string().contains("duas execuções"), "{error}");
        assert!(classify("A", &[]).is_err());
    }
}
