//! Quais pares do corpus entram na régua da linha de comando (card CD-TLARS-007) e por que os
//! outros ficam de fora. Aqui a régua é a saída inteira do jar, normalizada, mais o código de
//! saída, e a classe de cada par sai só do que o jar fez em duas execuções iguais (`-workers 1
//! -fp 0 -seed 1`), nunca de uma marca escrita à mão.

use super::errors::{Result, XtaskError};
use super::normalizer::{normalize_run, normalize_run_fixed_fp};
use super::run::RunStatus;
use super::search_summary::{summarize, SearchSummary};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliExclusion {
    /// O jar passou do prazo ou foi morto por sinal: o espaço de estados é grande ou infinito.
    Timeout,
    /// O jar carregou uma classe Java do usuário que substitui operadores da spec.
    UserJavaOverride,
    /// As duas execuções do jar não deram a mesma saída normalizada.
    UnstableOutput,
}

impl CliExclusion {
    pub fn label(self) -> &'static str {
        match self {
            CliExclusion::Timeout => "timeout",
            CliExclusion::UserJavaOverride => "user-java-override",
            CliExclusion::UnstableOutput => "unstable-output",
        }
    }

    pub fn reason(self) -> &'static str {
        match self {
            CliExclusion::Timeout => "o jar passou do prazo ou foi morto por sinal",
            CliExclusion::UserJavaOverride => {
                "o jar carregou uma classe Java do usuário, que o binário novo não carrega"
            }
            CliExclusion::UnstableOutput => {
                "as duas execuções do jar deram saídas normalizadas diferentes"
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliClass {
    /// A saída inteira normalizada e o código de saída se comparam.
    Compare,
    /// O jar não repete a saída entre execuções por causa da checagem periódica (as contagens e o
    /// traço do instante em que ela dispara): comparam-se o veredito e o término, que é o que o
    /// usuário vê por padrão e o máximo que o oráculo periódico oferece.
    CompareVerdict,
    Excluded(CliExclusion),
}

impl CliClass {
    pub fn label(self) -> String {
        match self {
            CliClass::Compare => "compare".to_string(),
            CliClass::CompareVerdict => "compare:verdict".to_string(),
            CliClass::Excluded(why) => format!("excluded:{}", why.label()),
        }
    }

    pub fn reason(self) -> &'static str {
        match self {
            CliClass::Compare => "",
            CliClass::CompareVerdict => {
                "o jar não repete a saída entre execuções por causa da checagem periódica; \
                 comparam-se veredito e término"
            }
            CliClass::Excluded(why) => why.reason(),
        }
    }

    pub fn is_compared(self) -> bool {
        matches!(self, CliClass::Compare | CliClass::CompareVerdict)
    }
}

/// O que a régua guarda de uma execução: o texto canônico e o que decide a classe.
#[derive(Debug, Clone)]
pub struct CliAttempt {
    pub status: RunStatus,
    /// A saída normalizada (stdout, e o stderr depois do separador) e a linha de término.
    pub text: String,
    pub summary: SearchSummary,
}

impl CliAttempt {
    pub fn of(status: RunStatus, stdout: &str, stderr: &str, sandbox_dir: &str) -> CliAttempt {
        CliAttempt {
            text: canonical_text(&status, stdout, stderr, sandbox_dir),
            summary: summarize(&status, stdout, sandbox_dir),
            status,
        }
    }
}

/// O texto que a régua compara: a saída das duas vias normalizada pelo normalizador do card 001
/// e uma última linha com o término (`exit:N`, `timeout` ou `signal`). A régua roda o jar e o
/// binário novo com `-workers 1 -fp 0 -seed 1`, então as duas linhas de probabilidade ficam no
/// texto (CD-TLARS-109). Uma rodada do jar sem `-fp` dá valores diferentes nas duas execuções e o
/// par sai do censo como instável.
pub fn canonical_text(status: &RunStatus, stdout: &str, stderr: &str, sandbox_dir: &str) -> String {
    let mut text = normalize_run_fixed_fp(stdout, stderr, sandbox_dir);
    text.push_str(&format!("status {}\n", status.label()));
    text
}

/// Como `canonical_text`, para uma execução cuja linha de comando o chamador não fixa (os casos
/// dirigidos): sem `-fp` o jar sorteia o polinômio, o valor das impressões reais muda a cada
/// execução, e as duas linhas de probabilidade ficam mascaradas.
pub fn canonical_text_masked(
    status: &RunStatus,
    stdout: &str,
    stderr: &str,
    sandbox_dir: &str,
) -> String {
    let mut text = normalize_run(stdout, stderr, sandbox_dir);
    text.push_str(&format!("status {}\n", status.label()));
    text
}

/// A saída sem o que depende do instante em que a checagem periódica dispara: as linhas dela e o
/// total de estados em que a busca parou. Serve para decidir se a instabilidade é só da periódica.
pub fn without_periodic_liveness(text: &str) -> String {
    text.lines()
        .filter(|line| {
            let current =
                line.starts_with("Checking ") && line.contains("for the current state space");
            let finished = line.starts_with("Finished checking temporal properties");
            let totals = line.contains(" generated, ")
                && line.contains(" distinct state")
                && line.ends_with(" left on queue.");
            !current && !finished && !totals
        })
        .map(|line| format!("{line}\n"))
        .collect()
}

/// O texto que a classe `compare:verdict` compara: o veredito e o término, e nada mais. O traço
/// de um contraexemplo apontado pela checagem periódica depende do instante em que ela dispara —
/// medido: o próprio jar escolhe traços diferentes em execuções concorrentes (718/719/731/829
/// estados na periódica) —, então compará-lo seria de novo teste de relógio (CD-TLARS-052).
pub fn verdict_text(status: &RunStatus, stdout: &str) -> String {
    format!(
        "verdict {}\nstatus {}\n",
        super::verdict::classify_for(super::run::Tool::Tlc, status, stdout).label(),
        status.label()
    )
}

/// Classifica um par pelas suas execuções (ao menos duas, para achar a instabilidade). A ordem
/// importa: o prazo vem antes de tudo, a classe Java do usuário depois (o binário não a carrega em
/// nenhum caso) e, por fim, a instabilidade — que é o que a checagem periódica de liveness
/// produz: as contagens do instante em que ela dispara mudam entre execuções.
pub fn classify(id: &str, attempts: &[CliAttempt]) -> Result<CliClass> {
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
        return Ok(CliClass::Excluded(CliExclusion::Timeout));
    }
    if attempts.iter().any(|a| a.summary.user_override) {
        return Ok(CliClass::Excluded(CliExclusion::UserJavaOverride));
    }
    if attempts[1..].iter().any(|a| a.text != first.text) {
        let reduced = without_periodic_liveness(&first.text);
        let stable = attempts[1..]
            .iter()
            .all(|a| without_periodic_liveness(&a.text) == reduced);
        return Ok(if stable {
            CliClass::CompareVerdict
        } else {
            CliClass::Excluded(CliExclusion::UnstableOutput)
        });
    }
    Ok(CliClass::Compare)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempt(code: i32, stdout: &str) -> CliAttempt {
        CliAttempt::of(RunStatus::Exited(code), stdout, "", "")
    }

    const OK: &str = "Model checking completed. No error has been found.\n6 states generated, 4 distinct states found, 0 states left on queue.\n";

    #[test]
    fn the_canonical_text_is_the_normalized_output_and_the_status_line() {
        let text = canonical_text(
            &RunStatus::Exited(12),
            "Parsing file /work/A.tla\nFinished in 01s at (2026-10-25 14:42:26)\n",
            "boom\n",
            "/work",
        );
        assert_eq!(
            text,
            "Parsing file <SPECDIR>/A.tla\nFinished in <DURATION> at (<DATETIME>)\n--- stderr ---\nboom\nstatus exit:12\n"
        );
    }

    #[test]
    fn two_equal_executions_that_never_used_liveness_are_compared() {
        let class = classify("A", &[attempt(0, OK), attempt(0, OK)]).expect("classe");
        assert_eq!(class, CliClass::Compare);
        assert_eq!(class.label(), "compare");
        assert!(class.is_compared() && class.reason().is_empty());
    }

    #[test]
    fn a_stable_temporal_run_is_compared_like_any_other() {
        let out = format!("Checking temporal properties for the complete state space\n{OK}");
        let class = classify("A", &[attempt(0, &out), attempt(0, &out)]).expect("classe");
        assert_eq!(class, CliClass::Compare);
        let violated = "Error: Temporal properties were violated.\n\n";
        let class = classify("A", &[attempt(13, violated), attempt(13, violated)]).expect("classe");
        assert_eq!(class, CliClass::Compare);
        let class = classify("A", &[attempt(77, OK), attempt(77, OK)]).expect("classe");
        assert_eq!(class, CliClass::Compare);
    }

    /// O jar não repete as contagens da periódica; o máximo de paridade é veredito e traço.
    #[test]
    fn only_the_periodic_counts_differing_is_a_verdict_comparison() {
        let first = format!(
            "Checking temporal properties for the current state space with 100 total distinct states at (x)\nFinished checking temporal properties in 00s at (x)\n{OK}"
        );
        let second = format!(
            "Checking temporal properties for the current state space with 120 total distinct states at (y)\nFinished checking temporal properties in 01s at (y)\n{OK}"
        );
        let class = classify("A", &[attempt(0, &first), attempt(0, &second)]).expect("classe");
        assert_eq!(class, CliClass::CompareVerdict);
        assert_eq!(class.label(), "compare:verdict");
        assert!(class.is_compared() && !class.reason().is_empty());
    }

    /// Duas execuções que diferem numa linha de veredito continuam fora: não é só o relógio.
    #[test]
    fn a_difference_outside_the_periodic_lines_is_still_unstable() {
        let first = format!(
            "Checking temporal properties for the current state space with 100 total distinct states at (x)\n{OK}"
        );
        let second = "Checking temporal properties for the current state space with 120 total distinct states at (x)\nState 2: <A line 1, col 1 to line 1, col 2 of module A>\nx = 1\n".to_string();
        let class = classify("A", &[attempt(0, &first), attempt(0, &second)]).expect("classe");
        assert_eq!(class, CliClass::Excluded(CliExclusion::UnstableOutput));
    }

    #[test]
    fn a_property_of_the_initial_state_is_safety_and_stays_in_the_ruler() {
        let initial = "Error: Property P is violated by the initial state:\nx = 1\n\n";
        let class = classify("A", &[attempt(13, initial), attempt(13, initial)]).expect("classe");
        assert_eq!(class, CliClass::Compare);
    }

    #[test]
    fn timeouts_and_java_overrides_take_the_pair_out_before_anything_else() {
        let timed_out = CliAttempt::of(RunStatus::TimedOut, "", "", "");
        let class = classify("A", &[timed_out, attempt(0, OK)]).expect("classe");
        assert_eq!(class, CliClass::Excluded(CliExclusion::Timeout));
        assert!(!class.is_compared());
        let out = format!(
            "Loading Get operator override from file:/x/A.class with signature: <Java Method>.\n{OK}"
        );
        let class = classify("A", &[attempt(0, &out), attempt(0, &out)]).expect("classe");
        assert_eq!(class.label(), "excluded:user-java-override");
    }

    #[test]
    fn different_normalized_outputs_between_executions_are_unstable() {
        let other = "Error: Invariant Inv is violated.\n\nState 1: <Init line 1, col 1 to line 1, col 2 of module A>\nx = 1\n";
        let class = classify("A", &[attempt(0, OK), attempt(0, other)]).expect("classe");
        assert_eq!(class, CliClass::Excluded(CliExclusion::UnstableOutput));
        assert_eq!(class.label(), "excluded:unstable-output");
    }

    #[test]
    fn a_single_execution_cannot_be_classified() {
        let error = classify("A", &[attempt(0, OK)]).expect_err("precisa de duas");
        assert!(error.to_string().contains("duas execuções"), "{error}");
        assert!(classify("A", &[]).is_err());
    }

    const ESTIMATES: &str = "Model checking completed. No error has been found.\n  Estimates of the probability that TLC did not check all reachable states\n  because two distinct states had the same fingerprint:\n  calculated (optimistic):  val = 7.9E-8\n  based on the actual fingerprints:  val = ";

    /// CD-TLARS-109: a régua roda com `-fp 0`, então o texto canônico guarda o valor das
    /// impressões reais. Com a máscara de antes, 4.3E-8 (jar) e 3.2E-7 (port) davam o mesmo texto.
    #[test]
    fn the_canonical_text_keeps_the_actual_fingerprints_value_of_a_fixed_fp_run() {
        let ok = RunStatus::Exited(0);
        let jar = canonical_text(&ok, &format!("{ESTIMATES}4.3E-8\n"), "", "");
        let port = canonical_text(&ok, &format!("{ESTIMATES}3.2E-7\n"), "", "");
        assert_ne!(jar, port);
        assert!(jar.contains("based on the actual fingerprints:  val = 4.3E-8"));
        assert!(jar.contains("calculated (optimistic):  val = 7.9E-8"));
    }

    /// Uma rodada do jar feita sem `-fp` sorteia o polinômio: o valor muda entre as duas
    /// execuções e o par sai do censo como instável, em vez de entrar com um valor sorteado.
    #[test]
    fn two_jar_runs_with_different_actual_values_are_unstable_not_compared() {
        let first = format!("{ESTIMATES}4.3E-8\n");
        let second = format!("{ESTIMATES}9.1E-9\n");
        let class = classify("A", &[attempt(0, &first), attempt(0, &second)]).expect("classe");
        assert_eq!(class, CliClass::Excluded(CliExclusion::UnstableOutput));
    }

    /// Os casos dirigidos rodam linhas de comando que quase nunca fixam o `-fp`: o jar sorteia o
    /// polinômio e o valor muda a cada execução. O texto deles mascara as duas linhas.
    #[test]
    fn the_masked_canonical_text_hides_both_probability_values() {
        let ok = RunStatus::Exited(0);
        let one = canonical_text_masked(&ok, &format!("{ESTIMATES}4.3E-8\n"), "", "");
        let two = canonical_text_masked(&ok, &format!("{ESTIMATES}3.2E-7\n"), "", "");
        assert_eq!(one, two);
        assert!(one.contains("calculated (optimistic):  val = <PROB>"));
        assert!(one.contains("based on the actual fingerprints:  val = <PROB>"));
    }
}
