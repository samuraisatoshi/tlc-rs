//! Régua do segundo corpus (card CD-TLARS-050): roda o jar pinado e o binário novo sobre cada
//! spec com `.cfg` de `benchmark/tlaplus-examples`, cada um no seu sandbox, com a mesma chamada
//! determinística (`-workers 1 -fp 0 -seed 1 -config <cfg> -metadir <fora da spec>`), e compara a
//! saída normalizada inteira e o término.
//!
//! Quem decide se a spec entra na paridade é o jar: prazo estourado vira `timeout` e uma execução
//! que não chega à busca (TLAPS ausente, erro de parsing, erro de configuração) vira `incompleto`
//! com o motivo. Em nenhuma das duas o binário é executado, então elas nunca contam como iguais.

use std::path::Path;
use std::time::Duration;

use crate::app::cli_check::first_difference;
use crate::domain::cli_census::canonical_text;
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::{CommandRunner, Sandboxer};
use crate::domain::run::{RunStatus, Tool};
use crate::domain::spec_case::SpecCase;
use crate::domain::verdict::{classify_for, first_error_line, Verdict};

/// A classe de uma spec na régua. Toda spec recebe exatamente uma.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BenchClass {
    /// O jar executou a spec e as duas saídas normalizadas e os términos são iguais.
    Same,
    /// O jar executou a spec e a saída (ou o término) difere: a primeira linha diferente.
    Differs(String),
    /// O jar não chegou à busca: a spec fica fora da paridade, com o motivo.
    Incomplete(String),
    /// O jar passou do prazo: a spec fica fora da paridade, com o prazo.
    Timeout(String),
}

impl BenchClass {
    /// O rótulo gravado no piso (`golden/bench-baseline.tsv`).
    pub fn status(&self) -> &'static str {
        match self {
            BenchClass::Same => "same",
            BenchClass::Differs(_) => "difere",
            BenchClass::Incomplete(_) => "incompleto",
            BenchClass::Timeout(_) => "timeout",
        }
    }
}

/// O que a régua viu: o denominador é `total`, e cada spec cai em exatamente uma lista.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct BenchReport {
    pub total: usize,
    /// Ids com saída e término iguais.
    pub same: Vec<String>,
    /// Ids que diferem e a primeira linha diferente.
    pub different: Vec<(String, String)>,
    /// Ids que o jar não carregou e o motivo.
    pub incomplete: Vec<(String, String)>,
    /// Ids em que o jar passou do prazo e o prazo.
    pub timeout: Vec<(String, String)>,
    /// Ids cuja classe desta rodada depende do prazo: `timeout` do jar ou um `difere` em que o
    /// port estourou. O piso não os trata como regressão quando o prazo da rodada muda.
    pub deadline_dependent: Vec<String>,
}

impl BenchReport {
    /// Quantas specs o jar executou de fato: as que não são `timeout` nem `incompleto`.
    pub fn jar_ran(&self) -> usize {
        self.same.len() + self.different.len()
    }

    pub fn compared(&self) -> usize {
        self.same.len() + self.different.len()
    }

    /// O piso no formato `# timeout-secs <n>`, depois `id TAB status`, em ordem de id.
    pub fn baseline_text(&self, classes: &[(String, BenchClass)], deadline_secs: u64) -> String {
        let mut rows: Vec<(String, &'static str)> = classes
            .iter()
            .map(|(id, class)| (id.clone(), class.status()))
            .collect();
        rows.sort();
        let mut text = format!("# timeout-secs {deadline_secs}\nid\tstatus\n");
        for (id, status) in rows {
            text.push_str(&id);
            text.push('\t');
            text.push_str(status);
            text.push('\n');
        }
        text
    }
}

pub struct BenchChecker<'a> {
    pub sandboxer: &'a dyn Sandboxer,
    pub jar: &'a dyn CommandRunner,
    pub binary: &'a dyn CommandRunner,
    /// O prazo de cada execução; o mesmo para as duas vias.
    pub deadline: Duration,
}

impl BenchChecker<'_> {
    /// Mede cada caso e devolve a classe de todos, na ordem do corpus.
    pub fn check(
        &self,
        cases: &[SpecCase],
        progress: &mut dyn FnMut(&str),
    ) -> Result<(BenchReport, Vec<(String, BenchClass)>)> {
        let mut report = BenchReport {
            total: cases.len(),
            ..BenchReport::default()
        };
        let mut classes = Vec::with_capacity(cases.len());
        for case in cases {
            progress(&case.id);
            let jar = self.run_side(self.jar, case, 1)?;
            let mut deadline_dependent = matches!(jar.status, RunStatus::TimedOut);
            let class = match self.jar_outcome(&jar) {
                Some(class) => class,
                None => {
                    let binary = self.run_side(self.binary, case, 2)?;
                    deadline_dependent |= matches!(binary.status, RunStatus::TimedOut);
                    if jar.text == binary.text {
                        BenchClass::Same
                    } else {
                        BenchClass::Differs(first_difference(&jar.text, &binary.text))
                    }
                }
            };
            if deadline_dependent {
                report.deadline_dependent.push(case.id.clone());
            }
            match &class {
                BenchClass::Same => report.same.push(case.id.clone()),
                BenchClass::Differs(detail) => {
                    report.different.push((case.id.clone(), detail.clone()))
                }
                BenchClass::Incomplete(reason) => {
                    report.incomplete.push((case.id.clone(), reason.clone()))
                }
                BenchClass::Timeout(reason) => {
                    report.timeout.push((case.id.clone(), reason.clone()))
                }
            }
            classes.push((case.id.clone(), class));
        }
        Ok((report, classes))
    }

    /// Uma via: sandbox próprio, a chamada determinística da régua, o texto canônico e o bruto.
    fn run_side(&self, runner: &dyn CommandRunner, case: &SpecCase, attempt: u32) -> Result<Side> {
        let sandbox = self.sandboxer.stage(case, attempt)?;
        let args = run_args(case, &sandbox.dir, &sandbox.metadir)?;
        let raw = runner.run(&args, &sandbox.dir)?;
        let stdout = String::from_utf8_lossy(&raw.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&raw.stderr).into_owned();
        let text = text_of(
            &raw.status,
            &stdout,
            &stderr,
            &sandbox.dir,
            &sandbox.metadir,
        );
        // O metadir é rascunho do jar e do binário: sem ele o disco enche numa spec de milhões de
        // estados, e ele já não conta na comparação (vira <METADIR>).
        let _ = std::fs::remove_dir_all(&sandbox.metadir);
        Ok(Side {
            status: raw.status,
            text,
            stdout,
            stderr,
        })
    }

    /// `Some` quando o jar não executou a spec (fora da paridade); `None` quando executou.
    fn jar_outcome(&self, jar: &Side) -> Option<BenchClass> {
        match jar.status {
            RunStatus::TimedOut => Some(BenchClass::Timeout(format!(
                "o jar passou do prazo de {} s",
                self.deadline.as_secs()
            ))),
            RunStatus::Signaled => Some(BenchClass::Incomplete(
                "o jar foi morto por sinal antes de executar a spec".to_string(),
            )),
            RunStatus::Exited(_) => {
                let verdict = classify_for(Tool::Tlc, &jar.status, &jar.stdout);
                if executed(verdict) {
                    None
                } else {
                    let combined = format!("{}\n{}", jar.stdout, jar.stderr);
                    Some(BenchClass::Incomplete(format!(
                        "o jar não executou a spec: {} ({})",
                        incomplete_reason(&combined, verdict),
                        verdict.label()
                    )))
                }
            }
        }
    }
}

struct Side {
    status: RunStatus,
    text: String,
    stdout: String,
    stderr: String,
}

/// Códigos de saída e vereditos que provam que o jar executou a busca (a tabela do TLC em
/// `domain::verdict`). Sucesso, violação e falha de avaliação contam; erro de spec/config, espaço
/// de estados grande, erro de sistema e código fora da tabela não chegaram a medir a spec.
fn executed(verdict: Verdict) -> bool {
    matches!(
        verdict,
        Verdict::Success
            | Verdict::ViolationAssumption
            | Verdict::ViolationDeadlock
            | Verdict::ViolationSafety
            | Verdict::ViolationLiveness
            | Verdict::ViolationAssert
            | Verdict::FailureSpecEval
            | Verdict::FailureSafetyEval
            | Verdict::FailureLivenessEval
    )
}

/// A causa curta de uma execução que não chegou à busca.
fn incomplete_reason(output: &str, verdict: Verdict) -> String {
    if let Some(module) = missing_module(output) {
        return format!("falta o módulo {module}");
    }
    if let Some(line) = output
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("***Parse Error***"))
    {
        return line.to_string();
    }
    if output.contains("Fatal errors while parsing") {
        return "o parser do jar abortou (Fatal errors while parsing)".to_string();
    }
    if let Some(line) = first_error_line(output) {
        return line.to_string();
    }
    format!("o jar saiu sem chegar à busca ({})", verdict.label())
}

/// O módulo que o jar não achou, das duas marcas que ele imprime.
fn missing_module(output: &str) -> Option<String> {
    if let Some(rest) = output.split("Cannot find source file for module ").nth(1) {
        return Some(
            rest.split_whitespace()
                .next()
                .unwrap_or("desconhecido")
                .trim_end_matches('.')
                .to_string(),
        );
    }
    let rest = output.split("File does not exist: ").nth(1)?;
    let path = rest.split_whitespace().next()?;
    let name = path.rsplit('/').next().unwrap_or(path);
    Some(name.trim_end_matches(".tla").to_string())
}

/// O texto que a régua compara: a saída normalizada inteira e a linha de término. O metadir é
/// próprio de cada sandbox e vira `<METADIR>`; o diretório da spec já vira `<SPECDIR>` no
/// normalizador do card 001.
fn text_of(status: &RunStatus, stdout: &str, stderr: &str, dir: &Path, metadir: &Path) -> String {
    let mut text = canonical_text(status, stdout, stderr, &dir.display().to_string());
    let meta = metadir.display().to_string();
    if !meta.is_empty() {
        text = text.replace(&meta, "<METADIR>");
    }
    text
}

/// A chamada da régua: determinística, com o metadir fora da pasta da spec e com a checagem de
/// liveness final (a periódica depende do relógio; o `cli-check` já usa o mesmo pin desde o
/// CD-TLARS-052).
pub fn run_args(case: &SpecCase, dir: &Path, metadir: &Path) -> Result<Vec<String>> {
    if case.cfg.is_empty() {
        return Err(XtaskError::Corpus(format!(
            "o caso {} não tem .cfg: a régua do segundo corpus precisa do par spec e configuração",
            case.id
        )));
    }
    Ok(vec![
        "-workers".to_string(),
        "1".into(),
        "-fp".into(),
        "0".into(),
        "-seed".into(),
        "1".into(),
        "-lncheck".into(),
        "final".into(),
        "-metadir".into(),
        metadir.display().to_string(),
        "-config".into(),
        dir.join(&case.cfg).display().to_string(),
        case.tla.clone(),
    ])
}

/// O resumo para o terminal, com o denominador explícito.
pub fn describe(report: &BenchReport) -> String {
    let mut lines = vec![format!("Bench: {} specs com .cfg", report.total)];
    lines.push(format!(
        "  o jar executou de fato {} de {} ({} incompletas, {} timeout)",
        report.jar_ran(),
        report.total,
        report.incomplete.len(),
        report.timeout.len()
    ));
    lines.push(format!(
        "  comparados {} | iguais {} | diferentes {}",
        report.compared(),
        report.same.len(),
        report.different.len()
    ));
    if !report.incomplete.is_empty() {
        lines.push("  incompletas (fora da paridade, com motivo):".to_string());
        for (id, reason) in &report.incomplete {
            lines.push(format!("    ! {id}: {reason}"));
        }
    }
    if !report.timeout.is_empty() {
        lines.push("  timeout (fora da paridade):".to_string());
        for (id, reason) in &report.timeout {
            lines.push(format!("    ~ {id}: {reason}"));
        }
    }
    if !report.different.is_empty() {
        lines.push("  diferenças (primeira linha):".to_string());
        for (id, detail) in &report.different {
            lines.push(format!("    - {id}: {detail}"));
        }
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests;
