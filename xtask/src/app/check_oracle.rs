//! Caso de uso do `check-oracle`: de uma rodada do `oracle-run` do TLC (duas execuções ou mais por
//! par), extrai o resumo canônico de cada par, classifica o par (compara, compara só o lado de
//! segurança ou fica fora, com o motivo) e monta o manifesto e o censo da régua da busca.

use std::collections::BTreeMap;

use crate::app::oracle_manifest::{row_for, row_line, HEADER};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::TextDigest;
use crate::domain::run::{RunRecord, Tool};
use crate::domain::search_census::{classify, Attempt};
use crate::domain::search_summary::summarize;
use crate::domain::verdict::has_periodic_liveness_check;

/// Cabeçalho do manifesto: o mesmo dos outros manifestos de execuções.
pub const MANIFEST_HEADER: &str = HEADER;
/// Cabeçalho do censo: uma linha por par, com a classe e o motivo.
pub const CENSUS_HEADER: &str = "id\tclass\treason";

#[derive(Debug)]
pub struct CheckOracleReport {
    /// Prefixo `id TAB lines TAB sha256`, mais veredito, saída e marca de liveness periódica.
    pub manifest: String,
    /// `id TAB class TAB reason` de todos os pares, em ordem de id.
    pub census: String,
    /// O resumo canônico da primeira execução de cada par, em ordem de id.
    pub summaries: Vec<(String, String)>,
    /// Quantos pares há em cada classe, pelo rótulo da classe.
    pub class_counts: BTreeMap<String, usize>,
}

pub fn build(records: &[RunRecord], digest: &dyn TextDigest) -> Result<CheckOracleReport> {
    if let Some(wrong) = records.iter().find(|r| r.tool != Tool::Tlc) {
        return Err(XtaskError::Usage(format!(
            "a rodada precisa ser do TLC, mas {} é do {}",
            wrong.id,
            wrong.tool.label()
        )));
    }
    let mut by_id: BTreeMap<&str, Vec<&RunRecord>> = BTreeMap::new();
    for record in records {
        by_id.entry(record.id.as_str()).or_default().push(record);
    }
    let mut report = CheckOracleReport {
        manifest: format!("{MANIFEST_HEADER}\n"),
        census: format!("{CENSUS_HEADER}\n"),
        summaries: Vec::new(),
        class_counts: BTreeMap::new(),
    };
    for (id, mut runs) in by_id {
        runs.sort_by_key(|r| r.attempt);
        let attempts: Vec<Attempt> = runs
            .iter()
            .map(|r| Attempt {
                status: r.status.clone(),
                summary: summarize(&r.status, &r.stdout, &r.sandbox_dir),
            })
            .collect();
        let class = classify(id, &attempts)?;
        let text = attempts[0].summary.render();
        report
            .census
            .push_str(&format!("{id}\t{}\t{}\n", class.label(), class.reason()));
        if class.is_compared() {
            let periodic = runs
                .iter()
                .any(|record| has_periodic_liveness_check(&record.stdout));
            let row = row_for(&text, runs[0], periodic, digest);
            report.manifest.push_str(&row_line(id, &row));
        }
        *report.class_counts.entry(class.label()).or_default() += 1;
        report.summaries.push((id.to_string(), text));
    }
    Ok(report)
}

/// Resumo em texto para o terminal: quantos pares em cada classe.
pub fn describe(report: &CheckOracleReport) -> String {
    let compared = report
        .class_counts
        .iter()
        .filter(|(label, _)| !label.starts_with("excluded:"))
        .map(|(_, n)| n)
        .sum::<usize>();
    let mut lines = vec![format!(
        "Pares: {} | comparados: {compared}",
        report.summaries.len()
    )];
    lines.extend(
        report
            .class_counts
            .iter()
            .map(|(label, n)| format!("  {label}: {n}")),
    );
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::run::RunStatus;
    use crate::domain::spec_case::Pairing;

    struct FakeDigest;

    impl TextDigest for FakeDigest {
        fn sha256_hex_of_text(&self, text: &str) -> String {
            format!("sha:{}", text.len())
        }
    }

    fn record(id: &str, attempt: u32, code: i32, stdout: &str) -> RunRecord {
        RunRecord {
            tool: Tool::Tlc,
            id: id.to_string(),
            dir: "/corpus".to_string(),
            tla: format!("{id}.tla"),
            cfg: format!("{id}.cfg"),
            pairing: Pairing::SameName,
            attempt,
            status: RunStatus::Exited(code),
            elapsed_ms: 1,
            sandbox_dir: "/work".to_string(),
            stdout: stdout.to_string(),
            stderr: String::new(),
        }
    }

    const OK: &str = "1 states generated, 1 distinct states found, 0 states left on queue.\n";
    const TEMPORAL: &str = "Error: Temporal properties were violated.\n\n1 states generated, 1 distinct states found, 0 states left on queue.\n";

    #[test]
    fn compared_pairs_enter_the_manifest_and_every_pair_enters_the_census() {
        let records = [
            record("A", 1, 0, OK),
            record("A", 2, 0, OK),
            record("B", 1, 13, TEMPORAL),
            record("B", 2, 13, TEMPORAL),
        ];
        let report = build(&records, &FakeDigest).expect("relatório");
        assert_eq!(
            report.manifest,
            "id\tlines\tsha256\tverdict\texit_code\tverdict_only\nA\t3\tsha:30\tsuccess\t0\t0\n",
            "só o par comparado entra no manifesto"
        );
        assert!(report.census.contains("A\tcompare\t\n"));
        assert!(report
            .census
            .contains("B\texcluded:liveness-violation\to veredito do jar"));
        assert_eq!(report.class_counts["compare"], 1);
        assert_eq!(report.summaries.len(), 2);
        assert!(describe(&report).contains("comparados: 1"));
    }

    #[test]
    fn a_round_of_another_tool_or_with_one_attempt_is_refused() {
        let mut sany = record("A", 1, 0, OK);
        sany.tool = Tool::Sany;
        assert!(build(&[sany], &FakeDigest).is_err());
        let error = build(&[record("A", 1, 0, OK)], &FakeDigest).expect_err("uma execução");
        assert!(error.to_string().contains("duas execuções"), "{error}");
    }
}
