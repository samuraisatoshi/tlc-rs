//! Veredito de uma execução do oráculo, deduzido do status do processo.
//!
//! Origem: `tlc2/output/EC.java`, linhas 305-323 da tag v1.7.4 (tabela de códigos de saída do
//! TLC). O código de saída é a classificação do próprio TLC. O texto só serve para diagnosticar
//! um código fora da tabela (por exemplo, o 255 da exceção inesperada).

use super::run::{RunStatus, Tool};

/// Frase pela qual o ASB decide que uma execução é "válida" (`formalspec_tlc.go`, `runTLCJob`).
pub const ASB_SUCCESS_PHRASE: &str = "Model checking completed. No error has been found.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Verdict {
    Success,
    ViolationAssumption,
    ViolationDeadlock,
    ViolationSafety,
    ViolationLiveness,
    ViolationAssert,
    FailureSpecEval,
    FailureSafetyEval,
    FailureLivenessEval,
    ErrorSpecParse,
    ErrorConfigParse,
    ErrorStatespaceTooLarge,
    ErrorSystem,
    /// Código de saída que não está na tabela oficial.
    OtherExit,
    TimedOut,
    Signaled,
    /// SANY: `.tla` aceito pelo parser e pela análise semântica.
    SanyAccepted,
    /// SANY: `***Parse Error***`.
    SanyParseError,
    /// SANY: aborto (`Fatal errors while parsing` / `Fatal errors in semantic processing`),
    /// como módulo importado ausente ou nome de arquivo diferente do nome do módulo.
    SanyFatalError,
    /// SANY: `Semantic errors:`.
    SanySemanticError,
}

impl Verdict {
    pub fn label(self) -> &'static str {
        match self {
            Verdict::Success => "success",
            Verdict::ViolationAssumption => "violation-assumption",
            Verdict::ViolationDeadlock => "violation-deadlock",
            Verdict::ViolationSafety => "violation-safety",
            Verdict::ViolationLiveness => "violation-liveness",
            Verdict::ViolationAssert => "violation-assert",
            Verdict::FailureSpecEval => "failure-spec-eval",
            Verdict::FailureSafetyEval => "failure-safety-eval",
            Verdict::FailureLivenessEval => "failure-liveness-eval",
            Verdict::ErrorSpecParse => "error-spec-parse",
            Verdict::ErrorConfigParse => "error-config-parse",
            Verdict::ErrorStatespaceTooLarge => "error-statespace-too-large",
            Verdict::ErrorSystem => "error-system",
            Verdict::OtherExit => "other-exit",
            Verdict::TimedOut => "timed-out",
            Verdict::Signaled => "signaled",
            Verdict::SanyAccepted => "sany-accepted",
            Verdict::SanyParseError => "sany-parse-error",
            Verdict::SanyFatalError => "sany-fatal-error",
            Verdict::SanySemanticError => "sany-semantic-error",
        }
    }
}

pub fn classify(status: &RunStatus) -> Verdict {
    match status {
        RunStatus::TimedOut => Verdict::TimedOut,
        RunStatus::Signaled => Verdict::Signaled,
        RunStatus::Exited(code) => from_exit_code(*code),
    }
}

/// Veredito do SANY, tirado do texto da saída: o código de saída dele não indica erro
/// semântico (observado: sai com 0 mesmo com `Semantic errors:`). As marcas vêm de
/// `tla2sany/drivers/SANY.java` (v1.7.4): `***Parse Error***` (erro de sintaxe), `Fatal errors
/// while parsing` e `Fatal errors in semantic processing` (aborto: módulo ausente, nome de
/// arquivo diferente do módulo) e `Semantic errors:` com contador de erros. O aborto vale mais
/// do que os erros semânticos impressos antes dele, e uma spec só com avisos é aceita. Só o
/// que não casa com nenhuma marca e sai com código diferente de 0 vira `OtherExit`.
pub fn classify_sany(status: &RunStatus, stdout: &str) -> Verdict {
    match status {
        RunStatus::TimedOut => Verdict::TimedOut,
        RunStatus::Signaled => Verdict::Signaled,
        RunStatus::Exited(code) => {
            if stdout.contains("***Parse Error***") {
                Verdict::SanyParseError
            } else if stdout.contains("Fatal errors while parsing")
                || stdout.contains("Fatal errors in semantic processing")
            {
                Verdict::SanyFatalError
            } else if has_semantic_errors(stdout) {
                Verdict::SanySemanticError
            } else if *code == 0 {
                Verdict::SanyAccepted
            } else {
                Verdict::OtherExit
            }
        }
    }
}

pub fn classify_for(tool: Tool, status: &RunStatus, stdout: &str) -> Verdict {
    match tool {
        Tool::Tlc => classify(status),
        Tool::Sany => classify_sany(status, stdout),
    }
}

/// `SANY.java` imprime `Semantic errors:` sempre que há qualquer mensagem semântica, avisos
/// inclusive, mas só marca erro quando há aborto ou erro (`getNumAbortsAndErrors() > 0`). O
/// contador `*** Errors: N` ou `*** Abort messages: N` de `Errors.toString` só aparece nesse
/// caso, então é ele que decide. `Semantic errors in global context:` (nível de erro 3 no
/// SANY) vale por si; não aparece no corpus, a regra vem do código-fonte.
fn has_semantic_errors(stdout: &str) -> bool {
    stdout.contains("Semantic errors in global context:")
        || (stdout.contains("Semantic errors:")
            && stdout
                .lines()
                .any(|l| l.starts_with("*** Errors: ") || l.starts_with("*** Abort messages: ")))
}

fn from_exit_code(code: i32) -> Verdict {
    match code {
        0 => Verdict::Success,
        10 => Verdict::ViolationAssumption,
        11 => Verdict::ViolationDeadlock,
        12 => Verdict::ViolationSafety,
        13 => Verdict::ViolationLiveness,
        14 => Verdict::ViolationAssert,
        75 => Verdict::FailureSpecEval,
        76 => Verdict::FailureSafetyEval,
        77 => Verdict::FailureLivenessEval,
        150 => Verdict::ErrorSpecParse,
        151 => Verdict::ErrorConfigParse,
        152 => Verdict::ErrorStatespaceTooLarge,
        153 => Verdict::ErrorSystem,
        _ => Verdict::OtherExit,
    }
}

/// O que o ASB entende por "válido": a frase de sucesso aparece na saída, sem olhar o código.
pub fn asb_considers_valid(stdout: &str) -> bool {
    stdout.contains(ASB_SUCCESS_PHRASE)
}

/// Marca da checagem de liveness periódica do TLC, disparada conforme o tempo no meio da busca.
/// Quando ela ocorre o oráculo não é determinístico: a spec pode ser achada em pontos diferentes
/// e os totais finais variam. A versão `for the complete state space` é a final e não conta.
pub fn has_periodic_liveness_check(stdout: &str) -> bool {
    stdout.contains("Checking temporal properties for the current state space")
}

/// Primeira linha `Error:` da saída; útil para diagnosticar um código fora da tabela.
pub fn first_error_line(stdout: &str) -> Option<&str> {
    stdout
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("Error:"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sany_verdict_comes_from_the_text_and_not_from_the_exit_code() {
        let semantic = "Semantic errors:\n\n*** Errors: 1\n";
        assert_eq!(
            classify_sany(&RunStatus::Exited(0), semantic),
            Verdict::SanySemanticError
        );
        let parse = "***Parse Error***\nEncountered \"====\" at line 4, column 1";
        assert_eq!(
            classify_sany(&RunStatus::Exited(255), parse),
            Verdict::SanyParseError
        );
        let ok = "Semantic processing of module Good\n";
        assert_eq!(
            classify_sany(&RunStatus::Exited(0), ok),
            Verdict::SanyAccepted
        );
        assert_eq!(
            classify_sany(&RunStatus::Exited(3), "algo estranho"),
            Verdict::OtherExit
        );
        assert_eq!(classify_sany(&RunStatus::TimedOut, ""), Verdict::TimedOut);
        assert_eq!(classify_sany(&RunStatus::Signaled, ""), Verdict::Signaled);
    }

    #[test]
    fn a_fatal_abort_of_sany_is_its_own_verdict_for_both_causes_seen_in_the_corpus() {
        let name_mismatch = "Fatal errors while parsing TLA+ spec in file FindOp.tla\n\n\
            tla2sany.semantic.AbortException\n*** Abort messages: 1\n\n\
            File name 'FindOp' does not match the name 'FindOpWithoutPrint' of the top level module it contains.\n";
        assert_eq!(
            classify_sany(&RunStatus::Exited(255), name_mismatch),
            Verdict::SanyFatalError
        );
        let missing = "Fatal errors while parsing TLA+ spec in file TE.tla\n\n\
            Cannot find source file for module FindOpWithoutPrint imported in module TE.\n";
        assert_eq!(
            classify_sany(&RunStatus::Exited(255), missing),
            Verdict::SanyFatalError
        );
        let semantic_abort = "Fatal errors in semantic processing of TLA spec X.tla\n";
        assert_eq!(
            classify_sany(&RunStatus::Exited(255), semantic_abort),
            Verdict::SanyFatalError
        );
    }

    #[test]
    fn a_fatal_abort_wins_over_the_semantic_errors_printed_before_it() {
        let both = "Semantic errors detected before the unexpected exception:\n\
            Semantic errors:\n\nFatal errors in semantic processing of TLA spec X.tla\n";
        assert_eq!(
            classify_sany(&RunStatus::Exited(255), both),
            Verdict::SanyFatalError
        );
    }

    #[test]
    fn a_warning_only_semantic_report_is_not_an_error() {
        // `SANY.java` imprime o cabeçalho com qualquer mensagem, mas só marca erro com aborto
        // ou erro: uma spec com só avisos continua aceita.
        let warnings = "Semantic errors:\n\n*** Warnings: 1\n\nUnused definition\n";
        assert_eq!(
            classify_sany(&RunStatus::Exited(0), warnings),
            Verdict::SanyAccepted
        );
        let abort_count = "Semantic errors:\n\n*** Abort messages: 1\n";
        assert_eq!(
            classify_sany(&RunStatus::Exited(0), abort_count),
            Verdict::SanySemanticError
        );
    }

    #[test]
    fn semantic_errors_in_the_global_context_count_as_a_semantic_error() {
        let global = "Semantic errors in global context:\n\nbad builtin\n";
        assert_eq!(
            classify_sany(&RunStatus::Exited(0), global),
            Verdict::SanySemanticError
        );
    }

    #[test]
    fn classify_for_dispatches_by_tool() {
        let status = RunStatus::Exited(0);
        assert_eq!(
            classify_for(Tool::Tlc, &status, "Semantic errors:"),
            Verdict::Success
        );
        assert_eq!(
            classify_for(Tool::Sany, &status, "Semantic errors:\n\n*** Errors: 1\n"),
            Verdict::SanySemanticError
        );
    }

    #[test]
    fn sany_labels_are_distinct_from_the_tlc_ones() {
        for verdict in [
            Verdict::SanyAccepted,
            Verdict::SanyParseError,
            Verdict::SanyFatalError,
            Verdict::SanySemanticError,
        ] {
            assert!(verdict.label().starts_with("sany-"));
        }
    }

    #[test]
    fn every_code_of_the_official_table_has_its_verdict() {
        let table = [
            (0, Verdict::Success),
            (10, Verdict::ViolationAssumption),
            (11, Verdict::ViolationDeadlock),
            (12, Verdict::ViolationSafety),
            (13, Verdict::ViolationLiveness),
            (14, Verdict::ViolationAssert),
            (75, Verdict::FailureSpecEval),
            (76, Verdict::FailureSafetyEval),
            (77, Verdict::FailureLivenessEval),
            (150, Verdict::ErrorSpecParse),
            (151, Verdict::ErrorConfigParse),
            (152, Verdict::ErrorStatespaceTooLarge),
            (153, Verdict::ErrorSystem),
        ];
        for (code, verdict) in table {
            assert_eq!(classify(&RunStatus::Exited(code)), verdict, "código {code}");
        }
    }

    #[test]
    fn the_observed_255_is_outside_the_official_table() {
        assert_eq!(classify(&RunStatus::Exited(255)), Verdict::OtherExit);
        assert_eq!(classify(&RunStatus::Exited(1)), Verdict::OtherExit);
    }

    #[test]
    fn timeout_and_signal_are_their_own_verdicts() {
        assert_eq!(classify(&RunStatus::TimedOut), Verdict::TimedOut);
        assert_eq!(classify(&RunStatus::Signaled), Verdict::Signaled);
    }

    #[test]
    fn labels_are_unique() {
        let all = [
            Verdict::Success,
            Verdict::ViolationAssumption,
            Verdict::ViolationDeadlock,
            Verdict::ViolationSafety,
            Verdict::ViolationLiveness,
            Verdict::ViolationAssert,
            Verdict::FailureSpecEval,
            Verdict::FailureSafetyEval,
            Verdict::FailureLivenessEval,
            Verdict::ErrorSpecParse,
            Verdict::ErrorConfigParse,
            Verdict::ErrorStatespaceTooLarge,
            Verdict::ErrorSystem,
            Verdict::OtherExit,
            Verdict::TimedOut,
            Verdict::Signaled,
        ];
        let labels: std::collections::BTreeSet<&str> = all.iter().map(|v| v.label()).collect();
        assert_eq!(labels.len(), all.len());
    }

    #[test]
    fn the_asb_decision_looks_only_at_the_success_phrase() {
        assert!(asb_considers_valid(
            "x\nModel checking completed. No error has been found.\ny"
        ));
        assert!(!asb_considers_valid(
            "Model checking completed. Errors were found."
        ));
    }

    #[test]
    fn only_the_periodic_liveness_check_marks_timing_dependence() {
        let periodic = "Checking temporal properties for the current state space with 7596 total distinct states at (x)";
        let final_check = "Checking temporal properties for the complete state space with 31092 total distinct states at (x)";
        assert!(has_periodic_liveness_check(periodic));
        assert!(!has_periodic_liveness_check(final_check));
        assert!(!has_periodic_liveness_check("nada de liveness"));
    }

    #[test]
    fn first_error_line_is_trimmed() {
        assert_eq!(
            first_error_line("a\n  Error: boom\nError: later\n"),
            Some("Error: boom")
        );
        assert_eq!(first_error_line("no errors here"), None);
    }
}
