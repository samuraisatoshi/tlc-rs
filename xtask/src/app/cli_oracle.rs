//! Caso de uso do `cli-oracle`: de uma rodada do `oracle-run` do TLC (duas execuções ou mais por
//! par), monta a régua da linha de comando (card CD-TLARS-007): o manifesto da saída normalizada
//! inteira mais o código de saída, o censo com a classe de cada par e, de uma segunda rodada com
//! a chamada exata do ASB, a decisão de "válido" de cada par.

use std::collections::BTreeMap;

use crate::app::oracle_manifest::{row_for, row_line, HEADER};
use crate::domain::cli_census::{classify, verdict_text, CliAttempt, CliClass};
use crate::domain::cli_decision::{decide, Observed};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::TextDigest;
use crate::domain::run::{RunRecord, Tool};
use crate::domain::verdict::has_periodic_liveness_check;

/// Cabeçalho do manifesto: o mesmo dos outros manifestos de execuções.
pub const MANIFEST_HEADER: &str = HEADER;
/// Cabeçalho do censo: uma linha por par, com a classe e o motivo.
pub const CENSUS_HEADER: &str = "id\tclass\treason";
/// Cabeçalho do manifesto de decisões: uma linha por par.
pub const DECISION_HEADER: &str = "id\tdecision";

#[derive(Debug)]
pub struct CliOracleReport {
    /// Prefixo `id TAB lines TAB sha256`, mais veredito, saída e marca de liveness periódica.
    pub manifest: String,
    /// `id TAB class TAB reason` de todos os pares, em ordem de id.
    pub census: String,
    /// O texto canônico da primeira execução de cada par, em ordem de id.
    pub outputs: Vec<(String, String)>,
    /// Quantos pares há em cada classe, pelo rótulo da classe.
    pub class_counts: BTreeMap<String, usize>,
}

#[derive(Debug)]
pub struct DecisionReport {
    /// `id TAB decision` de todos os pares, em ordem de id.
    pub manifest: String,
    pub counts: BTreeMap<String, usize>,
}

/// Agrupa as execuções por par, em ordem de tentativa, e recusa a rodada de outra ferramenta.
fn group(records: &[RunRecord]) -> Result<BTreeMap<&str, Vec<&RunRecord>>> {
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
    for runs in by_id.values_mut() {
        runs.sort_by_key(|r| r.attempt);
    }
    Ok(by_id)
}

/// Como `build`, com as exclusões e os pares comparados por veredito que a rodada do jar não
/// classifica sozinha: o porquê fica escrito no censo, com o card que o remove. Os pares de
/// veredito rodam no `default` do jar, então o texto deles sai de `verdict_run` quando dado.
pub fn build_with_declarations(
    records: &[RunRecord],
    digest: &dyn TextDigest,
    excluded: &BTreeMap<String, String>,
    verdict_only: &BTreeMap<String, String>,
    verdict_run: Option<&[RunRecord]>,
) -> Result<CliOracleReport> {
    let mut report = CliOracleReport {
        manifest: format!("{MANIFEST_HEADER}\n"),
        census: format!("{CENSUS_HEADER}\n"),
        outputs: Vec::new(),
        class_counts: BTreeMap::new(),
    };
    let verdict_groups = match verdict_run {
        Some(records) => Some(group(records)?),
        None => None,
    };
    for (id, runs) in group(records)? {
        let declared_verdict = verdict_only.get(id);
        // A rodada de veredito é a que rodou o `default` do jar; ela manda no texto e na marca de
        // periódica, e o par tem de existir nela — cair na rodada do `final` seria comparar outro
        // cenário. Sem `--verdict-run` o par declarado usa a própria rodada (comportamento antigo).
        let runs: &[&RunRecord] = match (declared_verdict, &verdict_groups) {
            (Some(_), Some(groups)) => groups.get(id).map(Vec::as_slice).ok_or_else(|| {
                XtaskError::Corpus(format!(
                    "{id}: a rodada de veredito não tem execuções deste par"
                ))
            })?,
            _ => &runs,
        };
        let attempts: Vec<CliAttempt> = runs
            .iter()
            .map(|r| CliAttempt::of(r.status.clone(), &r.stdout, &r.stderr, &r.sandbox_dir))
            .collect();
        let class = classify(id, &attempts)?;
        let verdict = class == CliClass::CompareVerdict || declared_verdict.is_some();
        // A classe de veredito compara veredito e término: o texto do contraexemplo da periódica
        // depende do instante em que ela dispara, então não entra no manifesto (CD-TLARS-052).
        let text = if verdict {
            verdict_text(&runs[0].status, &runs[0].stdout)
        } else {
            attempts[0].text.clone()
        };
        let (label, reason, compared) = match excluded.get(id) {
            Some(reason) => ("excluded:declared".to_string(), reason.clone(), false),
            None => match declared_verdict {
                Some(reason) => ("compare:verdict".to_string(), reason.clone(), true),
                None => (
                    class.label(),
                    class.reason().to_string(),
                    class.is_compared(),
                ),
            },
        };
        report
            .census
            .push_str(&format!("{id}\t{label}\t{reason}\n"));
        if compared {
            let periodic = runs
                .iter()
                .any(|record| has_periodic_liveness_check(&record.stdout));
            let row = row_for(&text, runs[0], periodic, digest);
            report.manifest.push_str(&row_line(id, &row));
        }
        *report.class_counts.entry(label).or_default() += 1;
        report.outputs.push((id.to_string(), text));
    }
    Ok(report)
}

/// As decisões do ASB, de uma rodada que chamou o jar como o ASB chama (só `-config` e a spec).
pub fn build_decisions(records: &[RunRecord]) -> Result<DecisionReport> {
    let mut report = DecisionReport {
        manifest: format!("{DECISION_HEADER}\n"),
        counts: BTreeMap::new(),
    };
    for (id, runs) in group(records)? {
        let observed: Vec<Observed<'_>> = runs
            .iter()
            .map(|r| Observed {
                status: &r.status,
                stdout: &r.stdout,
                stderr: &r.stderr,
            })
            .collect();
        let decision = decide(id, &observed)?;
        report
            .manifest
            .push_str(&format!("{id}\t{}\n", decision.label()));
        *report
            .counts
            .entry(decision.label().to_string())
            .or_default() += 1;
    }
    Ok(report)
}

/// Resumo em texto para o terminal: quantos pares em cada classe.
pub fn describe(report: &CliOracleReport) -> String {
    let compared = report.class_counts.get("compare").copied().unwrap_or(0);
    let mut lines = vec![format!(
        "Pares: {} | comparados: {compared}",
        report.outputs.len()
    )];
    lines.extend(
        report
            .class_counts
            .iter()
            .map(|(label, n)| format!("  {label}: {n}")),
    );
    lines.join("\n")
}

pub fn describe_decisions(report: &DecisionReport) -> String {
    let total: usize = report.counts.values().sum();
    let mut lines = vec![format!("Decisões do ASB: {total} pares")];
    lines.extend(
        report
            .counts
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

    const OK: &str = "Model checking completed. No error has been found.\n";
    const TEMPORAL: &str = "Error: Temporal properties were violated.\n\n";

    #[test]
    fn compared_pairs_enter_the_manifest_and_every_pair_enters_the_census() {
        let records = [
            record("A", 1, 0, OK),
            record("A", 2, 0, OK),
            record("B", 1, 13, TEMPORAL),
            record("B", 2, 13, TEMPORAL),
        ];
        let report = build_with_declarations(
            &records,
            &FakeDigest,
            &BTreeMap::new(),
            &BTreeMap::new(),
            None,
        )
        .expect("relatório");
        assert_eq!(
            report.manifest,
            format!(
                "id\tlines\tsha256\tverdict\texit_code\tverdict_only\nA\t2\tsha:{}\tsuccess\t0\t0\nB\t3\tsha:{}\tviolation-liveness\t13\t0\n",
                OK.len() + "status exit:0\n".len(),
                TEMPORAL.len() + "status exit:13\n".len()
            ),
            "todo par estável entra no manifesto, inclusive o de liveness"
        );
        assert!(report.census.contains("A\tcompare\t\n"));
        assert!(report.census.contains("B\tcompare\t\n"));
        assert_eq!(report.class_counts["compare"], 2);
        assert_eq!(report.outputs.len(), 2);
        assert!(report.outputs[0].1.ends_with("status exit:0\n"));
        assert!(describe(&report).contains("comparados: 2"));
    }

    #[test]
    fn decisions_come_from_the_phrase_and_ignore_the_exit_code() {
        let records = [
            record("A", 1, 0, OK),
            record("A", 2, 0, OK),
            record("B", 1, 12, "Error: Invariant Inv is violated.\n"),
            record("B", 2, 12, "Error: Invariant Inv is violated.\n"),
            record("C", 1, 0, OK),
            record("C", 2, 12, "Error\n"),
        ];
        let report = build_decisions(&records).expect("decisões");
        assert_eq!(
            report.manifest,
            "id\tdecision\nA\tvalid\nB\tinvalid\nC\texcluded:unstable\n"
        );
        assert!(describe_decisions(&report).contains("3 pares"));
    }

    #[test]
    fn a_round_of_another_tool_or_with_one_attempt_is_refused() {
        let mut sany = record("A", 1, 0, OK);
        sany.tool = Tool::Sany;
        assert!(build_with_declarations(
            &[sany],
            &FakeDigest,
            &BTreeMap::new(),
            &BTreeMap::new(),
            None
        )
        .is_err());
        let error = build_with_declarations(
            &[record("A", 1, 0, OK)],
            &FakeDigest,
            &BTreeMap::new(),
            &BTreeMap::new(),
            None,
        )
        .expect_err("uma execução");
        assert!(error.to_string().contains("duas execuções"), "{error}");
        assert!(build_decisions(&[record("A", 1, 0, OK)]).is_err());
    }

    const PERIODIC: &str = "Checking temporal properties for the current state space with 2135 \
        total distinct states at (2026-11-25 13:47:26)\nError: Temporal properties were violated.\n\n";

    /// O par declarado como veredito roda no `default` do jar: o texto comparado é o da rodada
    /// default (sem as linhas da periódica), não o da rodada `final`.
    #[test]
    fn a_declared_verdict_pair_takes_its_text_from_the_default_mode_run() {
        let records = [
            record("A", 1, 0, OK),
            record("A", 2, 0, OK),
            record("V", 1, 11, "Error: Deadlock reached.\n"),
            record("V", 2, 11, "Error: Deadlock reached.\n"),
        ];
        let default = [record("V", 1, 13, PERIODIC), record("V", 2, 13, PERIODIC)];
        let verdict: BTreeMap<String, String> =
            [("V".to_string(), "roda no default".to_string())].into();
        let report = build_with_declarations(
            &records,
            &FakeDigest,
            &BTreeMap::new(),
            &verdict,
            Some(&default),
        )
        .expect("relatório");
        assert!(
            report
                .census
                .contains("V\tcompare:verdict\troda no default\n"),
            "{}",
            report.census
        );
        let text = &report
            .outputs
            .iter()
            .find(|(id, _)| id == "V")
            .expect("texto")
            .1;
        assert_eq!(text, "verdict violation-liveness\nstatus exit:13\n");
        let row = report
            .manifest
            .lines()
            .find(|line| line.starts_with("V\t"))
            .expect("linha");
        assert!(
            row.contains("\t2\t"),
            "só veredito e término no texto: {row}"
        );
        assert!(row.contains("violation-liveness"), "{row}");
        assert!(row.ends_with("\t13\t1"), "{row}");
    }

    /// Um par declarado que não existe na rodada de veredito é recusado: cair na rodada do
    /// `final` compararia outro cenário sem avisar.
    #[test]
    fn a_declared_verdict_pair_missing_from_the_default_run_is_refused() {
        let records = [record("V", 1, 13, TEMPORAL), record("V", 2, 13, TEMPORAL)];
        let verdict: BTreeMap<String, String> =
            [("V".to_string(), "roda no default".to_string())].into();
        let error = build_with_declarations(
            &records,
            &FakeDigest,
            &BTreeMap::new(),
            &verdict,
            Some(&[][..]),
        )
        .expect_err("sem execuções");
        assert!(error.to_string().contains("rodada de veredito"), "{error}");
    }
}
