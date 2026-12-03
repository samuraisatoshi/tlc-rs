//! Seção de determinismo do relatório e o gate que a resume.

use super::build_report::Report;
use super::report_render::line;

/// Gate de determinismo. Uma divergência é "explicada" quando a saída tem a checagem de liveness
/// periódica do TLC, que dispara conforme o tempo; sem essa marca é suspeita de bug do
/// normalizador. Nas specs com a marca a paridade compara só o veredito, então o veredito
/// precisa ser estável entre as execuções. O SANY nunca emite essa marca: toda divergência dele
/// fica sem explicação.
pub(super) fn determinism_section(out: &mut String, report: &Report) {
    let checked: Vec<_> = report
        .specs
        .iter()
        .filter(|s| s.deterministic.is_some())
        .collect();
    let divergent: Vec<_> = checked
        .iter()
        .filter(|s| s.deterministic == Some(false))
        .collect();
    let unexplained = divergent.iter().filter(|s| !s.periodic_liveness).count();
    let verdict_only: Vec<_> = report
        .specs
        .iter()
        .filter(|s| s.periodic_liveness)
        .collect();
    let unstable = report
        .specs
        .iter()
        .filter(|s| s.verdict_stable == Some(false))
        .count();
    line(out, "");
    line(
        out,
        "## Determinismo (duas execuções concluídas, saída normalizada)",
    );
    line(out, format!("- verificadas: {}", checked.len()));
    line(
        out,
        format!("- idênticas: {}", checked.len() - divergent.len()),
    );
    line(out, format!("- divergentes: {}", divergent.len()));
    line(
        out,
        format!(
            "  - explicadas pela checagem periódica de liveness do TLC (depende do tempo): {}",
            divergent.len() - unexplained
        ),
    );
    line(
        out,
        format!("  - sem explicação conhecida (investigar o normalizador): {unexplained}"),
    );
    for spec in divergent {
        let note = if spec.periodic_liveness {
            "periódica"
        } else {
            "SEM EXPLICAÇÃO"
        };
        line(out, format!("  - {} ({note})", spec.id));
    }
    line(
        out,
        format!(
            "- specs comparadas só pelo veredito (com a marca periódica): {}",
            verdict_only.len()
        ),
    );
    line(
        out,
        format!("  - veredito instável entre execuções (qualquer spec): {unstable}"),
    );
    let gate = if unexplained == 0 && unstable == 0 {
        "ATENDIDO"
    } else {
        "NÃO ATENDIDO"
    };
    line(
        out,
        format!(
            "- gate de determinismo (divergências todas explicadas e vereditos estáveis): {gate}"
        ),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::test_support::{report_of, spec_report};
    use crate::domain::run::{RunStatus, Tool};
    use crate::domain::verdict::Verdict;

    fn rendered(report: &Report) -> String {
        let mut out = String::new();
        determinism_section(&mut out, report);
        out
    }

    #[test]
    fn the_gate_fails_when_a_verdict_only_spec_changes_its_verdict() {
        let mut unstable = spec_report(
            "suite/U",
            Verdict::ViolationLiveness,
            RunStatus::Exited(13),
            Some(false),
        );
        unstable.periodic_liveness = true;
        unstable.verdict_stable = Some(false);
        let text = rendered(&report_of(Tool::Tlc, vec![unstable]));
        assert!(text.contains("  - veredito instável entre execuções (qualquer spec): 1"));
        assert!(text.contains("NÃO ATENDIDO"));
    }

    #[test]
    fn the_gate_passes_when_everything_is_explained_and_stable() {
        let mut explained = spec_report(
            "suite/E",
            Verdict::ViolationLiveness,
            RunStatus::Exited(13),
            Some(false),
        );
        explained.periodic_liveness = true;
        let identical = spec_report(
            "suite/A",
            Verdict::Success,
            RunStatus::Exited(0),
            Some(true),
        );
        let text = rendered(&report_of(Tool::Tlc, vec![identical, explained]));
        assert!(text.contains("  - veredito instável entre execuções (qualquer spec): 0"));
        assert!(text.contains("): ATENDIDO"));
        assert!(!text.contains("NÃO ATENDIDO"));
    }

    #[test]
    fn the_gate_also_fails_for_an_unmarked_spec_whose_verdict_flips() {
        let mut flaky = spec_report("suite/F", Verdict::TimedOut, RunStatus::TimedOut, None);
        flaky.verdict_stable = Some(false);
        let identical = spec_report(
            "suite/A",
            Verdict::Success,
            RunStatus::Exited(0),
            Some(true),
        );
        let text = rendered(&report_of(Tool::Tlc, vec![identical, flaky]));
        assert!(text.contains("  - veredito instável entre execuções (qualquer spec): 1"));
        assert!(text.contains("NÃO ATENDIDO"));
    }

    #[test]
    fn a_sany_divergence_has_no_explanation_because_sany_has_no_periodic_check() {
        let divergent = spec_report(
            "suite/S",
            Verdict::SanyAccepted,
            RunStatus::Exited(0),
            Some(false),
        );
        let text = rendered(&report_of(Tool::Sany, vec![divergent]));
        assert!(text.contains("  - suite/S (SEM EXPLICAÇÃO)"));
        assert!(text.contains("NÃO ATENDIDO"));
    }
}
