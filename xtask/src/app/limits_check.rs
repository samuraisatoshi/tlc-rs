//! Caso de uso da régua dos limites (card CD-TLARS-073): roda o jar pinado e o binário novo sobre
//! cada cenário de limite do ambiente, cada um no seu sandbox, e classifica. O pânico do port é
//! classe própria e nunca conta como paridade; a extensão `--tlcrs-*` é julgada pela promessa
//! dela (parar limpo, com a mensagem do limite), não pela paridade com o jar.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::domain::cli_census::canonical_text;
use crate::domain::errors::{Result, XtaskError};
use crate::domain::limits::{
    classify, Call, LimitsReport, Outcome, Scenario, SideOutcome, SUCCESS,
};
use crate::domain::ports::CalledRunner;
use crate::domain::robust::{first_diagnostic, panic_of};

pub struct LimitsChecker<'a> {
    /// A pasta com as specs e os `.cfg` dos cenários.
    pub fixtures: PathBuf,
    /// A pasta de trabalho: cada via ganha uma subpasta nova aqui.
    pub work: PathBuf,
    /// O prazo padrão de cada via; o cenário pode pedir um mais curto.
    pub deadline: Duration,
    pub jar: &'a dyn CalledRunner,
    pub port: &'a dyn CalledRunner,
}

impl LimitsChecker<'_> {
    /// Mede cada cenário e devolve o resultado na ordem em que chegaram.
    pub fn check(
        &self,
        scenarios: &[Scenario],
        progress: &mut dyn FnMut(&str),
    ) -> Result<LimitsReport> {
        let mut report = LimitsReport::default();
        for scenario in scenarios {
            progress(&scenario.id);
            let jar = self.run_side(self.jar, scenario, "jar")?;
            let port = self.run_side(self.port, scenario, "port")?;
            report.outcomes.push(Outcome {
                scenario: scenario.clone(),
                class: classify(scenario, &jar, &port),
                jar,
                port,
            });
        }
        Ok(report)
    }

    /// Uma via: sandbox próprio com as fixtures, a chamada do cenário e o que ela deixou.
    fn run_side(
        &self,
        runner: &dyn CalledRunner,
        scenario: &Scenario,
        side: &str,
    ) -> Result<SideOutcome> {
        let call = if side == "jar" {
            &scenario.jar
        } else {
            &scenario.port
        };
        let dir = self.stage(&scenario.id, side)?;
        let deadline = call.deadline.unwrap_or(self.deadline);
        let raw = runner.call(call, &dir, deadline)?;
        let observation = observe(scenario, call, side, &raw, &dir);
        // O metadir é rascunho da execução: sem apagá-lo, um lote de cenários enche o disco.
        let _ = fs::remove_dir_all(dir.join("states"));
        Ok(observation)
    }

    /// A pasta nova da via, com os arquivos planos das fixtures.
    fn stage(&self, id: &str, side: &str) -> Result<PathBuf> {
        let dir = self.work.join(format!("{id}-{side}"));
        if dir.exists() {
            fs::remove_dir_all(&dir)
                .map_err(|e| XtaskError::io(format!("limpando {}", dir.display()), e))?;
        }
        fs::create_dir_all(&dir)
            .map_err(|e| XtaskError::io(format!("criando {}", dir.display()), e))?;
        let entries = fs::read_dir(&self.fixtures)
            .map_err(|e| XtaskError::io(format!("lendo {}", self.fixtures.display()), e))?;
        for entry in entries {
            let path = entry
                .map_err(|e| XtaskError::io(format!("lendo {}", self.fixtures.display()), e))?
                .path();
            if !path.is_file() {
                continue;
            }
            let name = path.file_name().ok_or_else(|| {
                XtaskError::Corpus(format!("{} não tem nome de arquivo", path.display()))
            })?;
            fs::copy(&path, dir.join(name))
                .map_err(|e| XtaskError::io(format!("copiando {}", path.display()), e))?;
        }
        Ok(dir)
    }
}

/// O que a via deixou: o código, a primeira linha, a marca de sucesso, o pânico e as contagens.
fn observe(
    scenario: &Scenario,
    call: &Call,
    side: &str,
    raw: &crate::domain::run::RawRun,
    dir: &Path,
) -> SideOutcome {
    let stdout = String::from_utf8_lossy(&raw.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&raw.stderr).into_owned();
    let mut text = canonical_text(&raw.status, &stdout, &stderr, &dir.display().to_string());
    let sandbox = dir.display().to_string();
    text = text.replace(&sandbox, "<DIR>");
    let counted = match (scenario.marker, scenario.count_file) {
        (Some(_), Some(file)) => fs::read_to_string(dir.join(file)).unwrap_or_default(),
        _ => stdout.clone(),
    };
    let lines = match scenario.marker {
        Some(marker) => counted.lines().filter(|line| line.contains(marker)).count(),
        None => 0,
    };
    // O código que o shell reporta: o do `exit` ou 128 mais o sinal que o cenário mandou.
    let code = match &raw.status {
        crate::domain::run::RunStatus::Exited(code) => Some(*code),
        crate::domain::run::RunStatus::Signaled => call.signal.map(|(s, _)| 128 + s.number()),
        crate::domain::run::RunStatus::TimedOut => None,
    };
    // A via morta pelo sinal não escreve mensagem: `first` fica vazio nas duas, e `message()` da
    // `SideOutcome` mostra o código de saída para a tabela ter o número que o cartão pede.
    let first = first_diagnostic(&text);
    SideOutcome {
        status: raw.status.clone(),
        first,
        success: text.contains(SUCCESS),
        panic: panic_for(side, &stdout, &stderr),
        lines,
        bytes: raw.stdout.len() as u64,
        enospc: text.contains("No space left on device"),
        code,
        metadir_files: count_files(&dir.join("states")),
    }
}

/// Quantos arquivos o metadir da via deixou.
fn count_files(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut files = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files += count_files(&path);
        } else {
            files += 1;
        }
    }
    files
}

/// A prova de pânico do port. O jar não é medido por essa marca: quando ele cai, a primeira linha
/// é a exceção da JVM e a classificação já mostra isso.
fn panic_for(side: &str, stdout: &str, stderr: &str) -> Option<String> {
    if side != "port" {
        return None;
    }
    panic_of(stdout, stderr)
}

#[cfg(test)]
mod tests;
