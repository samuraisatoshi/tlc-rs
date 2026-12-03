//! Caso de uso: montar o relatório a partir de uma rodada gravada. Antes de agregar, regrava
//! o `normalized.txt` de cada execução a partir da saída bruta com as regras atuais do
//! normalizador, para que ajustar uma regra não exija reexecutar o jar.

use std::collections::BTreeMap;
use std::path::Path;

use crate::domain::errors::{Result, XtaskError};
use crate::domain::features::{detect, scope_of};
use crate::domain::normalizer::normalize_run;
use crate::domain::ports::{ArtifactStore, CorpusSource, TextReader};
use crate::domain::run::{RunRecord, RunStatus, Tool};
use crate::domain::spec_case::Pairing;
use crate::domain::verdict::{
    asb_considers_valid, classify_for, first_error_line, has_periodic_liveness_check, Verdict,
};

pub struct ReportBuilder<'a> {
    pub store: &'a dyn ArtifactStore,
    pub corpus: &'a dyn CorpusSource,
    pub texts: &'a dyn TextReader,
}

#[derive(Debug)]
pub struct SpecReport {
    pub id: String,
    pub pairing: Pairing,
    pub verdict: Verdict,
    /// O ASB também chamaria esta execução de válida? (frase de sucesso na saída)
    pub asb_valid: bool,
    pub status: RunStatus,
    pub elapsed_ms: u128,
    /// `None` quando não há duas execuções concluídas para comparar.
    pub deterministic: Option<bool>,
    pub scope: &'static str,
    pub features: Vec<String>,
    /// Primeira linha `Error:` quando o código de saída ficou fora da tabela oficial.
    pub first_error: Option<String>,
    pub stderr_bytes: usize,
    /// A saída de alguma execução tem a checagem de liveness periódica do TLC, que depende do
    /// tempo; explica uma divergência de determinismo.
    pub periodic_liveness: bool,
    /// O veredito é o mesmo em todas as execuções. `None` com uma execução só.
    pub verdict_stable: Option<bool>,
}

#[derive(Debug)]
pub struct Report {
    /// A ferramenta do oráculo que produziu a rodada; uma rodada nunca mistura ferramentas.
    pub tool: Tool,
    pub specs: Vec<SpecReport>,
    /// `.cfg` sem `.tla` pareado: nunca executados, e por isso listados.
    pub unpaired: Vec<String>,
    /// Casos do corpus que não aparecem na rodada.
    pub not_run: Vec<String>,
}

impl ReportBuilder<'_> {
    pub fn build(&self, corpus_root: &Path) -> Result<Report> {
        let records = self.store.load_all()?;
        for record in &records {
            self.store.rewrite_normalized(
                record,
                &normalize_run(&record.stdout, &record.stderr, &record.sandbox_dir),
            )?;
        }
        let tool = single_tool(&records)?;
        let corpus = match tool {
            Tool::Tlc => self.corpus.discover(corpus_root)?,
            Tool::Sany => self.corpus.discover_tla(corpus_root)?,
        };

        let mut by_id: BTreeMap<&str, Vec<&RunRecord>> = BTreeMap::new();
        for record in &records {
            by_id.entry(record.id.as_str()).or_default().push(record);
        }
        let mut specs = Vec::with_capacity(by_id.len());
        for (id, attempts) in &by_id {
            specs.push(self.spec_report(id, attempts)?);
        }
        let not_run = corpus
            .cases
            .iter()
            .filter(|case| !by_id.contains_key(case.id.as_str()))
            .map(|case| case.id.clone())
            .collect();
        let unpaired = corpus.unpaired.iter().map(|cfg| cfg.id.clone()).collect();
        Ok(Report {
            tool,
            specs,
            unpaired,
            not_run,
        })
    }

    /// `attempts` nunca é vazio: vem de um grupo formado a partir de ao menos um registro.
    fn spec_report(&self, id: &str, attempts: &[&RunRecord]) -> Result<SpecReport> {
        let first = attempts[0];
        let verdict = classify_for(first.tool, &first.status, &first.stdout);
        let rel_dir = id.rsplit_once('/').map_or("", |(dir, _)| dir);
        let dir = Path::new(&first.dir);
        let tla = self.texts.read_text(&dir.join(&first.tla))?;
        let cfg = match first.cfg.as_str() {
            "" => String::new(),
            name => self.texts.read_text(&dir.join(name))?,
        };
        let features = detect(rel_dir, &tla, &cfg);
        let first_error = if verdict == Verdict::OtherExit {
            first_error_line(&first.stdout).map(String::from)
        } else {
            None
        };
        Ok(SpecReport {
            id: id.to_string(),
            pairing: first.pairing,
            verdict,
            asb_valid: first.tool == Tool::Tlc && asb_considers_valid(&first.stdout),
            status: first.status.clone(),
            elapsed_ms: first.elapsed_ms,
            deterministic: deterministic(attempts),
            verdict_stable: verdict_stable(attempts),
            scope: scope_of(&features),
            features,
            first_error,
            stderr_bytes: first.stderr.len(),
            periodic_liveness: attempts
                .iter()
                .any(|a| has_periodic_liveness_check(&a.stdout)),
        })
    }
}

/// Compara a saída normalizada de todas as execuções concluídas. Timeout e sinal não entram:
/// a saída parcial de um processo morto não diz nada sobre determinismo.
fn deterministic(attempts: &[&RunRecord]) -> Option<bool> {
    if attempts.len() < 2 || attempts.iter().any(|a| a.status.exit_code().is_none()) {
        return None;
    }
    let normalized: Vec<String> = attempts
        .iter()
        .map(|a| normalize_run(&a.stdout, &a.stderr, &a.sandbox_dir))
        .collect();
    Some(normalized.windows(2).all(|pair| pair[0] == pair[1]))
}

/// O veredito (a classificação pelo código de saída) é o mesmo em todas as execuções?
/// `None` com uma execução só. Timeout e sinal contam como vereditos próprios.
fn verdict_stable(attempts: &[&RunRecord]) -> Option<bool> {
    if attempts.len() < 2 {
        return None;
    }
    let first = classify_for(attempts[0].tool, &attempts[0].status, &attempts[0].stdout);
    Some(
        attempts
            .iter()
            .all(|a| classify_for(a.tool, &a.status, &a.stdout) == first),
    )
}

/// Uma rodada tem uma ferramenta só: misturar `tlc` e `sany` na mesma pasta tornaria o corpus
/// esperado, as colunas e os vereditos do relatório ambíguos.
fn single_tool(records: &[RunRecord]) -> Result<Tool> {
    let first = records
        .first()
        .ok_or_else(|| XtaskError::Corpus("a rodada não tem nenhuma execução gravada".to_string()))?
        .tool;
    match records.iter().find(|record| record.tool != first) {
        Some(other) => Err(XtaskError::Corpus(format!(
            "a rodada mistura ferramentas: `{}` e `{}` (execução {} tentativa {})",
            first.label(),
            other.tool.label(),
            other.id,
            other.attempt
        ))),
        None => Ok(first),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::test_support::{FakeCorpus, FixedText, MemoryStore};

    const OK: &str = "Model checking completed. No error has been found.\n";

    fn rec(id: &str, attempt: u32, status: RunStatus, stdout: &str) -> RunRecord {
        RunRecord {
            tool: Tool::Tlc,
            id: id.to_string(),
            dir: "/corpus/suite".to_string(),
            tla: "X.tla".to_string(),
            cfg: "X.cfg".to_string(),
            pairing: Pairing::SameName,
            attempt,
            status,
            elapsed_ms: 10,
            sandbox_dir: format!("/sb/{id}/attempt-{attempt}"),
            stdout: stdout.to_string(),
            stderr: "aviso da JVM".to_string(),
        }
    }

    fn build(records: Vec<RunRecord>) -> (Report, MemoryStore) {
        let store = MemoryStore::default();
        *store.saved.borrow_mut() = records;
        let corpus = FakeCorpus {
            ids: vec!["A", "B", "C"],
            unpaired: vec!["orphan"],
        };
        let texts = FixedText("SPECIFICATION Spec\nINVARIANT Inv");
        let report = ReportBuilder {
            store: &store,
            corpus: &corpus,
            texts: &texts,
        }
        .build(Path::new("/corpus"))
        .expect("montar o relatório");
        (report, store)
    }

    #[test]
    fn groups_attempts_flags_divergence_and_lists_gaps() {
        let (report, _) = build(vec![
            rec("A", 1, RunStatus::Exited(0), "1 states generated\n"),
            rec("A", 2, RunStatus::Exited(0), "2 states generated\n"),
            rec("B", 1, RunStatus::Exited(1), "Error: boom\nmore\n"),
        ]);
        assert_eq!(report.specs.len(), 2);
        assert_eq!(report.specs[0].deterministic, Some(false));
        assert_eq!(report.specs[1].deterministic, None);
        assert_eq!(report.specs[1].verdict, Verdict::OtherExit);
        assert_eq!(report.specs[1].first_error.as_deref(), Some("Error: boom"));
        assert_eq!(report.not_run, ["C"]);
        assert_eq!(report.unpaired, ["orphan"]);
    }

    #[test]
    fn the_exit_code_decides_the_verdict_and_the_asb_phrase_is_reported_apart() {
        let (report, _) = build(vec![
            rec("A", 1, RunStatus::Exited(0), "sem a frase de sucesso\n"),
            rec("B", 1, RunStatus::Exited(12), OK),
        ]);
        assert_eq!(report.specs[0].verdict, Verdict::Success);
        assert!(
            !report.specs[0].asb_valid,
            "saída 0 sem a frase: o ASB não a chamaria de válida"
        );
        assert_eq!(report.specs[1].verdict, Verdict::ViolationSafety);
        assert!(report.specs[1].asb_valid);
    }

    #[test]
    fn identical_normalized_attempts_are_deterministic() {
        let ok = format!("{OK}Finished in 01s at (2026-10-17 18:18:00)\n");
        let later = format!("{OK}Finished in 02s at (2026-10-17 18:19:09)\n");
        let (report, _) = build(vec![
            rec("A", 1, RunStatus::Exited(0), &ok),
            rec("A", 2, RunStatus::Exited(0), &later),
        ]);
        assert_eq!(report.specs[0].deterministic, Some(true));
        assert_eq!(report.specs[0].verdict, Verdict::Success);
        assert_eq!(report.specs[0].first_error, None);
    }

    #[test]
    fn timeouts_are_not_compared_for_determinism() {
        let (report, _) = build(vec![
            rec("A", 1, RunStatus::TimedOut, "partial 1\n"),
            rec("A", 2, RunStatus::TimedOut, "partial 2\n"),
        ]);
        assert_eq!(report.specs[0].deterministic, None);
        assert_eq!(report.specs[0].verdict, Verdict::TimedOut);
    }

    #[test]
    fn normalized_files_are_regenerated_from_the_raw_output() {
        let (_, store) = build(vec![rec(
            "A",
            1,
            RunStatus::Exited(0),
            "Starting... (2026-10-17 18:18:00)\n",
        )]);
        let rewritten = store.rewritten.borrow();
        assert_eq!(rewritten.len(), 1);
        assert_eq!(
            rewritten[0],
            (
                "A".to_string(),
                1,
                "Starting... (<DATETIME>)\n--- stderr ---\naviso da JVM\n".to_string()
            )
        );
    }

    #[test]
    fn the_verdict_is_stable_only_when_every_attempt_has_the_same_one() {
        let (report, _) = build(vec![
            rec("A", 1, RunStatus::Exited(13), "x\n"),
            rec("A", 2, RunStatus::Exited(13), "y\n"),
            rec("B", 1, RunStatus::Exited(13), "x\n"),
            rec("B", 2, RunStatus::Exited(11), "x\n"),
            rec("C", 1, RunStatus::Exited(0), "x\n"),
        ]);
        assert_eq!(report.specs[0].verdict_stable, Some(true));
        assert_eq!(report.specs[1].verdict_stable, Some(false));
        assert_eq!(
            report.specs[2].verdict_stable, None,
            "uma execução só não compara nada"
        );
    }

    #[test]
    fn the_periodic_liveness_marker_is_collected_from_any_attempt() {
        let periodic = "Checking temporal properties for the current state space with 10 total distinct states at (x)\n";
        let (report, _) = build(vec![
            rec("A", 1, RunStatus::Exited(0), "sem marca\n"),
            rec("A", 2, RunStatus::Exited(0), periodic),
            rec("B", 1, RunStatus::Exited(0), "sem marca\n"),
        ]);
        assert!(
            report.specs[0].periodic_liveness,
            "basta uma execução ter a marca"
        );
        assert!(!report.specs[1].periodic_liveness);
    }

    #[test]
    fn features_scope_and_stderr_come_from_the_records() {
        let (report, _) = build(vec![rec("A", 1, RunStatus::Exited(0), "x\n")]);
        assert!(report.specs[0]
            .features
            .iter()
            .any(|t| t == "cfg:INVARIANT"));
        assert_eq!(report.specs[0].scope, "L1+L2");
        assert_eq!(report.specs[0].stderr_bytes, "aviso da JVM".len());
    }

    fn rec_sany(id: &str, status: RunStatus, stdout: &str) -> RunRecord {
        RunRecord {
            tool: Tool::Sany,
            cfg: String::new(),
            ..rec(id, 1, status, stdout)
        }
    }

    #[test]
    fn a_sany_round_reads_no_cfg_and_judges_the_verdict_by_the_text() {
        let (report, _) = build(vec![
            rec_sany(
                "A",
                RunStatus::Exited(0),
                "Semantic processing of module A\n",
            ),
            rec_sany(
                "B",
                RunStatus::Exited(0),
                "Semantic errors:\n\n*** Errors: 1\n",
            ),
            rec_sany("C", RunStatus::Exited(255), "***Parse Error***\n"),
        ]);
        assert_eq!(report.tool, Tool::Sany);
        assert_eq!(report.specs[0].verdict, Verdict::SanyAccepted);
        assert_eq!(report.specs[1].verdict, Verdict::SanySemanticError);
        assert_eq!(report.specs[2].verdict, Verdict::SanyParseError);
        assert!(
            report.specs.iter().all(|spec| !spec.asb_valid),
            "a frase de sucesso do ASB é do TLC, não do SANY"
        );
        assert!(
            report.unpaired.is_empty(),
            "o SANY não tem `.cfg` para ficar sem par"
        );
        assert!(report.not_run.is_empty());
    }

    #[test]
    fn a_round_never_mixes_tools() {
        let store = MemoryStore::default();
        *store.saved.borrow_mut() = vec![
            rec("A", 1, RunStatus::Exited(0), OK),
            rec_sany("B", RunStatus::Exited(0), "x\n"),
        ];
        let corpus = FakeCorpus {
            ids: vec!["A", "B"],
            unpaired: Vec::new(),
        };
        let texts = FixedText("");
        let error = ReportBuilder {
            store: &store,
            corpus: &corpus,
            texts: &texts,
        }
        .build(Path::new("/corpus"))
        .expect_err("rodada com duas ferramentas");
        let message = error.to_string();
        assert!(message.contains("mistura ferramentas"), "{message}");
        assert!(
            message.contains("tlc") && message.contains("sany"),
            "{message}"
        );
    }

    #[test]
    fn an_empty_round_is_an_error_and_not_an_empty_report() {
        let store = MemoryStore::default();
        let corpus = FakeCorpus {
            ids: vec!["A"],
            unpaired: Vec::new(),
        };
        let texts = FixedText("");
        let error = ReportBuilder {
            store: &store,
            corpus: &corpus,
            texts: &texts,
        }
        .build(Path::new("/corpus"))
        .expect_err("rodada vazia");
        assert!(error.to_string().contains("nenhuma execução"));
    }
}
