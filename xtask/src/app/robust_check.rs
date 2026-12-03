//! Caso de uso da régua de robustez (card CD-TLARS-062): roda o jar pinado e o binário novo sobre
//! cada spec mutada, cada um no seu sandbox, e devolve a classe de cada caso. Com o jar vivo, a
//! comparação é o texto normalizado inteiro; com o jar falhando de forma estruturada, é a primeira
//! linha de erro/util. O pânico do port e a falha interna do jar são classes próprias.

use std::path::Path;

use crate::domain::cli_census::canonical_text;
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::{CommandRunner, Sandboxer};
use crate::domain::robust::{
    classify, concurrent_text, concurrent_verdict, first_diagnostic, jvm_failure, panic_of,
    Observation, RobustClass, RobustReport,
};
use crate::domain::run::RunStatus;
use crate::domain::spec_case::SpecCase;

/// O que o caso mede.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaseKind {
    /// Uma mutação determinística do `.tla` ou do `.cfg`.
    Mutation,
    /// A spec original com mais de um worker: veredito e totais, sem o banner.
    Concurrent { workers: u32 },
}

/// Um caso da régua: a spec (mutada ou não) e a identidade `id-da-spec#receita`.
#[derive(Debug, Clone)]
pub struct RobustCase {
    pub id: String,
    pub case: SpecCase,
    pub kind: CaseKind,
}

pub struct RobustChecker<'a> {
    pub sandboxer: &'a dyn Sandboxer,
    pub jar: &'a dyn CommandRunner,
    pub binary: &'a dyn CommandRunner,
}

impl RobustChecker<'_> {
    /// Mede cada caso e devolve a classe de todos, na ordem em que chegaram.
    pub fn check(
        &self,
        cases: &[RobustCase],
        progress: &mut dyn FnMut(&str),
    ) -> Result<(RobustReport, Vec<(String, RobustClass)>)> {
        let mut report = RobustReport {
            total: cases.len(),
            ..RobustReport::default()
        };
        let mut classes = Vec::with_capacity(cases.len());
        for case in cases {
            progress(&case.id);
            let (class, had_diagnostic) = match case.kind {
                CaseKind::Mutation => {
                    let jar = self.run_side(self.jar, &case.case, 1, 1, false)?;
                    let port = self.run_side(self.binary, &case.case, 2, 1, false)?;
                    let had = jar.diagnostic.is_some();
                    (classify(&jar, &port), had)
                }
                CaseKind::Concurrent { workers } => {
                    let first = self.run_side(self.jar, &case.case, 1, workers, true)?;
                    // A estabilidade é medida no próprio jar: a ordem dos estados pode variar com
                    // mais de um worker, e o que se compara é o veredito e os totais.
                    let again = self.run_side(self.jar, &case.case, 3, workers, true)?;
                    if first.status != again.status || first.text != again.text {
                        (
                            RobustClass::Unstable(format!(
                                "as duas execuções do jar com -workers {workers} deram veredito/totais diferentes"
                            )),
                            false,
                        )
                    } else {
                        let had = first.diagnostic.is_some();
                        let port = self.run_side(self.binary, &case.case, 2, workers, true)?;
                        (classify(&first, &port), had)
                    }
                }
            };
            self.record(&case.id, &class, had_diagnostic, &mut report);
            classes.push((case.id.clone(), class));
        }
        Ok((report, classes))
    }

    fn record(
        &self,
        id: &str,
        class: &RobustClass,
        had_diagnostic: bool,
        report: &mut RobustReport,
    ) {
        match class {
            RobustClass::Same => {
                report.same.push(id.to_string());
                if had_diagnostic {
                    report.same_error += 1;
                }
            }
            RobustClass::Differs(detail) => report.different.push((id.to_string(), detail.clone())),
            RobustClass::JarFailure(message) => {
                report.jar_failure.push((id.to_string(), message.clone()))
            }
            RobustClass::Unstable(reason) => report.unstable.push((id.to_string(), reason.clone())),
            RobustClass::Incomplete(detail) => {
                report.incomplete.push((id.to_string(), detail.clone()))
            }
            RobustClass::Timeout(detail) => report.timeout.push((id.to_string(), detail.clone())),
            RobustClass::Panic(message) => report.panic.push((id.to_string(), message.clone())),
        }
    }

    /// Uma via: sandbox próprio, a chamada determinística da régua, o texto canônico e as marcas.
    fn run_side(
        &self,
        runner: &dyn CommandRunner,
        case: &SpecCase,
        attempt: u32,
        workers: u32,
        reduced: bool,
    ) -> Result<Observation> {
        let sandbox = self.sandboxer.stage(case, attempt)?;
        let args = run_args(case, &sandbox.dir, &sandbox.metadir, workers)?;
        let raw = runner.run(&args, &sandbox.dir)?;
        let stdout = String::from_utf8_lossy(&raw.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&raw.stderr).into_owned();
        let canonical = text_of(
            &raw.status,
            &stdout,
            &stderr,
            &sandbox.dir,
            &sandbox.metadir,
        );
        let jar_failure = jvm_failure(&raw.status, &stdout, &stderr);
        let diagnostic = first_diagnostic(&canonical);
        // Numa busca que falha, os totais do jar são artefato de escalonamento (CD-TLARS-084):
        // só o veredito entra na comparação da família concorrente.
        let text = match (reduced, &diagnostic) {
            (false, _) => canonical,
            (true, Some(_)) => concurrent_verdict(&canonical),
            (true, None) => concurrent_text(&canonical),
        };
        let observation = Observation {
            status: raw.status,
            diagnostic,
            text,
            panic: panic_of(&stdout, &stderr),
            jar_failure,
        };
        // O metadir é rascunho dos dois programas: sem ele o disco enche num caso que ainda busca.
        let _ = std::fs::remove_dir_all(&sandbox.metadir);
        Ok(observation)
    }
}

/// O texto que a régua normaliza, com o metadir (próprio de cada sandbox) trocado por `<METADIR>`.
fn text_of(status: &RunStatus, stdout: &str, stderr: &str, dir: &Path, metadir: &Path) -> String {
    let mut text = canonical_text(status, stdout, stderr, &dir.display().to_string());
    let meta = metadir.display().to_string();
    if !meta.is_empty() {
        text = text.replace(&meta, "<METADIR>");
    }
    text
}

/// A chamada da régua: determinística e com o metadir fora da pasta da spec. O número de workers
/// é o do caso (1 nas mutações, o pedido na família concorrente).
pub fn run_args(case: &SpecCase, dir: &Path, metadir: &Path, workers: u32) -> Result<Vec<String>> {
    if case.cfg.is_empty() {
        return Err(XtaskError::Corpus(format!(
            "o caso {} não tem .cfg: a régua de robustez precisa do par spec e configuração",
            case.id
        )));
    }
    Ok(vec![
        "-workers".to_string(),
        workers.to_string(),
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

#[cfg(test)]
mod tests;
