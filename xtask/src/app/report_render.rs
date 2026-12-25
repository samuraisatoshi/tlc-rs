//! Formatação do relatório: uma tabela TSV por spec, um resumo em texto com as contagens e, para
//! o SANY, a lista das specs que ele aceita.

use std::collections::BTreeMap;

use super::build_report::Report;
use super::report_determinism::determinism_section;
use crate::domain::run::Tool;
use crate::domain::verdict::Verdict;

pub fn render_tsv(report: &Report) -> String {
    let header = [
        "id",
        "pairing",
        "scope",
        "verdict",
        "asb_valid",
        "status",
        "elapsed_ms",
        "deterministic",
        "periodic_liveness",
        "verdict_stable",
        "stderr_bytes",
        "features",
    ];
    let mut out = header.join("\t");
    out.push('\n');
    for spec in &report.specs {
        let row = [
            spec.id.clone(),
            spec.pairing.label().to_string(),
            spec.scope.to_string(),
            spec.verdict.label().to_string(),
            asb_cell(report.tool, spec.asb_valid),
            spec.status.label(),
            spec.elapsed_ms.to_string(),
            tri(spec.deterministic).to_string(),
            yes_no(spec.periodic_liveness),
            tri(spec.verdict_stable).to_string(),
            spec.stderr_bytes.to_string(),
            spec.features.join(","),
        ];
        out.push_str(&row.join("\t"));
        out.push('\n');
    }
    out
}

/// As specs que o SANY aceita, uma por linha e em ordem: o contrato mínimo do analisador novo
/// (toda spec desta lista tem de ser aceita por ele). Quem muda de veredito entre execuções fica
/// de fora, porque o oráculo não garante nada sobre ela.
pub fn render_accepted(report: &Report) -> String {
    let mut ids: Vec<&str> = report
        .specs
        .iter()
        .filter(|s| s.verdict == Verdict::SanyAccepted && s.verdict_stable != Some(false))
        .map(|s| s.id.as_str())
        .collect();
    ids.sort_unstable();
    ids.iter().map(|id| format!("{id}\n")).collect()
}

/// A frase de sucesso do ASB é do TLC: para o SANY a coluna não se aplica.
fn asb_cell(tool: Tool, asb_valid: bool) -> String {
    match tool {
        Tool::Tlc => yes_no(asb_valid),
        Tool::Sany => "n/a".to_string(),
    }
}

fn yes_no(value: bool) -> String {
    if value { "yes" } else { "no" }.to_string()
}

fn tri(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "yes",
        Some(false) => "NO",
        None => "n/a",
    }
}

pub fn render_summary(report: &Report) -> String {
    let tool = report.tool;
    let mut out = String::new();
    line(
        &mut out,
        format!(
            "# Relatório do oráculo ({}): jar pinado (TLC 1.8.0, rev 8650790)",
            tool.label().to_uppercase()
        ),
    );
    line(&mut out, "");
    line(&mut out, counts_line(report));
    count_section(
        &mut out,
        match tool {
            Tool::Tlc => "Vereditos (código de saída oficial do TLC)",
            Tool::Sany => "Vereditos (texto da saída do SANY; o código de saída dele não basta)",
        },
        tally(report.specs.iter().map(|s| s.verdict.label().to_string())),
    );
    count_section(
        &mut out,
        "Status do processo e veredito",
        tally(
            report
                .specs
                .iter()
                .map(|s| format!("{} / {}", s.status.label(), s.verdict.label())),
        ),
    );
    if tool == Tool::Tlc {
        asb_section(&mut out, report);
        count_section(
            &mut out,
            "Escopo do projeto",
            tally(report.specs.iter().map(|s| s.scope.to_string())),
        );
        count_section(
            &mut out,
            "Pareamento do .cfg",
            tally(report.specs.iter().map(|s| s.pairing.label().to_string())),
        );
    }
    determinism_section(&mut out, report);
    count_section(
        &mut out,
        "Recursos (tags)",
        tally(report.specs.iter().flat_map(|s| s.features.iter().cloned())),
    );
    list_section(
        &mut out,
        match tool {
            Tool::Tlc => "Código de saída fora da tabela oficial (primeira linha de erro)",
            Tool::Sany => {
                "Código de saída diferente de 0 sem marca conhecida (primeira linha de erro)"
            }
        },
        report
            .specs
            .iter()
            .filter(|s| s.verdict == Verdict::OtherExit)
            .map(|s| {
                format!(
                    "{}: {}",
                    s.id,
                    s.first_error.as_deref().unwrap_or("(sem linha Error:)")
                )
            })
            .collect(),
    );
    list_section(
        &mut out,
        "Estouraram o prazo",
        report
            .specs
            .iter()
            .filter(|s| s.verdict == Verdict::TimedOut)
            .map(|s| s.id.clone())
            .collect(),
    );
    if tool == Tool::Tlc {
        list_section(
            &mut out,
            ".cfg sem par .tla (não executados)",
            report.unpaired.clone(),
        );
    }
    list_section(
        &mut out,
        "Casos do corpus não executados nesta rodada",
        report.not_run.clone(),
    );
    out
}

fn counts_line(report: &Report) -> String {
    let executed = report.specs.len();
    let with_stderr = report.specs.iter().filter(|s| s.stderr_bytes > 0).count();
    match report.tool {
        Tool::Tlc => format!(
            "Specs executadas: {executed} | .cfg sem par .tla: {} | não executadas: {} | com stderr não vazio: {with_stderr}",
            report.unpaired.len(),
            report.not_run.len()
        ),
        Tool::Sany => format!(
            "Specs executadas: {executed} | não executadas: {} | com stderr não vazio: {with_stderr}",
            report.not_run.len()
        ),
    }
}

/// Cruza o código de saída do TLC com a decisão do ASB (frase de sucesso na saída combinada).
fn asb_section(out: &mut String, report: &Report) {
    count_section(
        out,
        "Código de saída e decisão do ASB (frase de sucesso na saída)",
        tally(
            report
                .specs
                .iter()
                .filter(|s| s.status.exit_code().is_some())
                .map(|s| {
                    let exit = if s.status.exit_code() == Some(0) {
                        "saída 0"
                    } else {
                        "saída diferente de 0"
                    };
                    let asb = if s.asb_valid {
                        "ASB: válido"
                    } else {
                        "ASB: não válido"
                    };
                    format!("{exit} / {asb}")
                }),
        ),
    );
}

fn tally(items: impl Iterator<Item = String>) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for item in items {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts
}

fn count_section(out: &mut String, title: &str, counts: BTreeMap<String, usize>) {
    line(out, "");
    line(out, format!("## {title}"));
    for (key, count) in counts {
        line(out, format!("- {key}: {count}"));
    }
}

fn list_section(out: &mut String, title: &str, items: Vec<String>) {
    line(out, "");
    line(out, format!("## {title} ({})", items.len()));
    for item in items {
        line(out, format!("- {item}"));
    }
}

pub(super) fn line(out: &mut String, text: impl AsRef<str>) {
    out.push_str(text.as_ref());
    out.push('\n');
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::test_support::{report_of, spec_report as spec};
    use crate::domain::run::RunStatus;

    fn sample() -> Report {
        let mut odd = spec(
            "suite/Odd",
            Verdict::OtherExit,
            RunStatus::Exited(255),
            None,
        );
        odd.first_error = Some("Error: strange".to_string());
        odd.stderr_bytes = 12;
        let mut mismatch = spec(
            "suite/Mismatch",
            Verdict::ViolationSafety,
            RunStatus::Exited(12),
            None,
        );
        mismatch.asb_valid = true;
        let mut timed = spec(
            "suite/B",
            Verdict::Success,
            RunStatus::Exited(0),
            Some(false),
        );
        timed.periodic_liveness = true;
        let mut report = report_of(
            Tool::Tlc,
            vec![
                spec(
                    "suite/A",
                    Verdict::Success,
                    RunStatus::Exited(0),
                    Some(true),
                ),
                timed,
                spec(
                    "suite/C",
                    Verdict::Success,
                    RunStatus::Exited(0),
                    Some(false),
                ),
                spec("suite/Slow", Verdict::TimedOut, RunStatus::TimedOut, None),
                odd,
                mismatch,
            ],
        );
        report.unpaired = vec!["orphan".to_string()];
        report
    }

    fn sany_sample() -> Report {
        let accepted = |id: &str| spec(id, Verdict::SanyAccepted, RunStatus::Exited(0), Some(true));
        let mut flaky = accepted("suite/Flaky");
        flaky.verdict_stable = Some(false);
        report_of(
            Tool::Sany,
            vec![
                accepted("suite/B"),
                accepted("suite/A"),
                flaky,
                spec(
                    "suite/Semantic",
                    Verdict::SanySemanticError,
                    RunStatus::Exited(0),
                    Some(true),
                ),
                spec(
                    "suite/Syntax",
                    Verdict::SanyParseError,
                    RunStatus::Exited(255),
                    Some(true),
                ),
            ],
        )
    }

    #[test]
    fn tsv_has_a_header_and_one_row_per_spec() {
        let tsv = render_tsv(&sample());
        let rows: Vec<&str> = tsv.lines().collect();
        assert_eq!(rows.len(), 7);
        assert!(rows[0].starts_with("id\tpairing\tscope\tverdict\tasb_valid"));
        assert_eq!(
            rows[1],
            "suite/A\tsame-name\tL1+L2\tsuccess\tyes\texit:0\t7\tyes\tno\tyes\t0\tcfg:INVARIANT,dir:suite"
        );
        assert!(
            rows[2].contains("\tNO\tyes\t"),
            "B diverge e tem a marca periódica"
        );
        assert!(rows[4].contains("\ttimed-out\tno\ttimeout\t"));
    }

    #[test]
    fn summary_counts_verdicts_exit_codes_and_the_asb_cross_check() {
        let text = render_summary(&sample());
        assert!(text.contains(
            "Specs executadas: 6 | .cfg sem par .tla: 1 | não executadas: 0 | com stderr não vazio: 1"
        ));
        assert!(text.contains("- success: 3"));
        assert!(text.contains("- exit:0 / success: 3"));
        assert!(text.contains("- exit:255 / other-exit: 1"));
        assert!(text.contains("- saída 0 / ASB: válido: 3"));
        assert!(text.contains("- saída diferente de 0 / ASB: válido: 1"));
        assert!(text.contains("- saída diferente de 0 / ASB: não válido: 1"));
        assert!(text.contains("- cfg:INVARIANT: 6"));
    }

    #[test]
    fn divergences_are_split_into_explained_and_unexplained() {
        let text = render_summary(&sample());
        assert!(text.contains("- verificadas: 3"));
        assert!(text.contains("- idênticas: 1"));
        assert!(text.contains("- divergentes: 2"));
        assert!(text.contains("(depende do tempo): 1"));
        assert!(text.contains("(investigar o normalizador): 1"));
        assert!(text.contains("  - suite/B (periódica)"));
        assert!(text.contains("  - suite/C (SEM EXPLICAÇÃO)"));
    }

    #[test]
    fn summary_reports_the_lists() {
        let text = render_summary(&sample());
        assert!(text.contains("- suite/Odd: Error: strange"));
        assert!(text.contains("## Estouraram o prazo (1)\n- suite/Slow"));
        assert!(text.contains("## .cfg sem par .tla (não executados) (1)\n- orphan"));
    }

    #[test]
    fn the_determinism_gate_fails_on_an_unexplained_divergence() {
        let text = render_summary(&sample());
        assert!(text.contains("- specs comparadas só pelo veredito (com a marca periódica): 1"));
        assert!(text.contains("- gate de determinismo"));
        assert!(text.contains("NÃO ATENDIDO"));
    }

    #[test]
    fn the_sany_summary_drops_what_only_makes_sense_for_the_tlc() {
        let text = render_summary(&sany_sample());
        assert!(text.starts_with("# Relatório do oráculo (SANY)"));
        assert!(text.contains("Specs executadas: 5 | não executadas: 0 | com stderr não vazio: 0"));
        assert!(text.contains("- sany-accepted: 3"));
        assert!(text.contains("- sany-semantic-error: 1"));
        assert!(text.contains("- sany-parse-error: 1"));
        for absent in ["ASB", ".cfg", "Pareamento", "Escopo do projeto"] {
            assert!(
                !text.contains(absent),
                "{absent} não se aplica ao SANY:\n{text}"
            );
        }
    }

    #[test]
    fn the_sany_tsv_marks_the_asb_column_as_not_applicable() {
        let tsv = render_tsv(&sany_sample());
        let first_row = tsv.lines().nth(1).expect("uma linha por spec");
        let cells: Vec<&str> = first_row.split('\t').collect();
        assert_eq!(cells[3], "sany-accepted");
        assert_eq!(cells[4], "n/a");
    }

    #[test]
    fn the_accepted_list_is_sorted_and_leaves_out_rejections_and_unstable_verdicts() {
        assert_eq!(render_accepted(&sany_sample()), "suite/A\nsuite/B\n");
    }
}
