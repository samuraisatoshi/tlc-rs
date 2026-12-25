//! Caso de uso do `cli-check`: roda o binário `tlc-rs` como processo sobre os pares do corpus, do
//! jeito que o `oracle-run` roda o jar, e compara com a régua da linha de comando (card
//! CD-TLARS-007): a saída normalizada inteira e o término contra o manifesto do jar, a recusa dos
//! pares que pedem liveness, e a decisão do ASB na chamada exata dele.

use std::collections::BTreeMap;
use std::path::Path;

use crate::domain::cli_census::{canonical_text, verdict_text};
use crate::domain::cli_decision::{valid_in, SUCCESS_PHRASE};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::{CommandRunner, Sandboxer, TextDigest};
use crate::domain::run::{metadir_for_run, RawRun, RunStatus};
use crate::domain::spec_case::SpecCase;

/// O código de saída de uma recusa do binário (a tabela do TLC não o usa).
pub const REFUSED_EXIT: i32 = 2;

/// Uma linha do manifesto: as linhas e o SHA-256 do texto canônico do jar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestRow {
    pub lines: usize,
    pub sha256: String,
}

/// Lê um TSV de manifesto (`id TAB lines TAB sha256`).
pub fn parse_manifest(text: &str) -> Result<BTreeMap<String, ManifestRow>> {
    let mut rows = BTreeMap::new();
    for line in text.lines().skip(1).filter(|l| !l.is_empty()) {
        let columns: Vec<&str> = line.split('\t').collect();
        let [id, lines, sha256, ..] = columns[..] else {
            return Err(XtaskError::Corpus(format!(
                "linha de manifesto inválida: {line:?}"
            )));
        };
        let lines = lines
            .parse()
            .map_err(|_| XtaskError::Corpus(format!("número de linhas inválido em {line:?}")))?;
        rows.insert(
            id.to_string(),
            ManifestRow {
                lines,
                sha256: sha256.to_string(),
            },
        );
    }
    Ok(rows)
}

/// Lê um TSV de duas colunas úteis (`id TAB valor [TAB motivo]`), como o censo e as decisões.
pub fn parse_labels(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let mut columns = line.split('\t');
            Some((columns.next()?.to_string(), columns.next()?.to_string()))
        })
        .collect()
}

/// O que a régua sabe de cada par: o manifesto do jar, o censo e as decisões do ASB.
pub struct Ruler {
    pub manifest: BTreeMap<String, ManifestRow>,
    pub census: BTreeMap<String, String>,
    pub decisions: BTreeMap<String, String>,
}

/// O resultado da comparação por processo.
#[derive(Debug, Default)]
pub struct CheckReport {
    /// Pares da classe `compare` com a mesma saída normalizada e o mesmo término que o jar.
    pub equal: Vec<String>,
    /// Execuções interrompidas: id e fase/término; nunca contam como igualdade.
    pub incomplete: Vec<(String, String)>,
    /// Pares da classe `compare` com saída diferente: o id e a primeira linha diferente.
    pub different: Vec<(String, String)>,
    /// Decisões do ASB iguais às do jar e diferentes (a do binário e a do jar).
    pub decisions_equal: usize,
    pub decisions_different: Vec<(String, String, String)>,
    /// Decisões "inválido" que são recusas por liveness onde o jar aprovou: a diferença esperada.
    pub decisions_refused: Vec<String>,
    /// Pares em que o binário deixou arquivo ou pasta ao lado da spec.
    pub leftovers: Vec<(String, Vec<String>)>,
    /// O texto canônico do binário para cada par comparado, para mostrar diferenças.
    pub outputs: Vec<(String, String)>,
}

pub struct CliChecker<'a> {
    pub sandboxer: &'a dyn Sandboxer,
    pub runner: &'a dyn CommandRunner,
    pub digest: &'a dyn TextDigest,
    /// Os textos canônicos do jar, por id (opcional): só para mostrar a primeira diferença.
    pub expected_texts: &'a BTreeMap<String, String>,
}

impl CliChecker<'_> {
    /// Roda a chamada da régua em cada par que a régua conhece e confere o que o binário fez; o
    /// modo da checagem temporal (`final` ou o `default` do jar) sai da classe do par.
    pub fn check_corpus(
        &self,
        cases: &[SpecCase],
        ruler: &Ruler,
        progress: &mut dyn FnMut(&str),
    ) -> Result<CheckReport> {
        let mut report = CheckReport::default();
        for case in cases {
            let class = ruler.census.get(&case.id).map(String::as_str);
            if !matches!(class, Some("compare" | "compare:verdict")) {
                continue;
            }
            progress(&case.id);
            let sandbox = self.sandboxer.stage(case, 1)?;
            let cfg = case
                .cfg_name()
                .ok_or_else(|| XtaskError::Corpus(format!("o caso {} não tem .cfg", case.id)))?;
            let mut args = vec![
                "-workers".to_string(),
                "1".into(),
                "-fp".into(),
                "0".into(),
                "-seed".into(),
                "1".into(),
                "-noGenerateSpecTE".into(),
            ];
            // A classe manda no modo. `compare` compara a saída inteira e precisa de determinismo:
            // `-lncheck final` checa uma vez, no fim, sobre o grafo completo. `compare:verdict`
            // compara só veredito e término, então roda o `default` do jar — a periódica que o
            // usuário vê —, e a contagem de estados dela não entra na comparação.
            if class == Some("compare") {
                args.push("-lncheck".into());
                args.push("final".into());
            }
            args.push("-metadir".into());
            args.push(sandbox.metadir.display().to_string());
            args.push("-config".into());
            args.push(sandbox.dir.join(cfg).display().to_string());
            args.push(case.tla.clone());
            let raw = self.runner.run(&args, &sandbox.dir)?;
            let sandbox_dir = sandbox.dir.display().to_string();
            let stdout = String::from_utf8_lossy(&raw.stdout);
            let stderr = String::from_utf8_lossy(&raw.stderr);
            // A classe de veredito compara veredito e término: o traço de um contraexemplo achado
            // pela periódica muda com o instante em que ela dispara (o próprio jar muda sob carga).
            let text = if class == Some("compare:verdict") {
                verdict_text(&raw.status, &stdout)
            } else {
                canonical_text(&raw.status, &stdout, &stderr, &sandbox_dir)
            };
            self.classify_run(&case.id, &raw, &text, ruler, &mut report);
        }
        Ok(report)
    }

    fn classify_run(
        &self,
        id: &str,
        raw: &RawRun,
        text: &str,
        ruler: &Ruler,
        report: &mut CheckReport,
    ) {
        if !matches!(raw.status, RunStatus::Exited(_)) {
            report
                .incomplete
                .push((id.to_string(), format!("corpus: {}", raw.status.label())));
            report.outputs.push((id.to_string(), text.to_string()));
            return;
        }
        let Some(row) = ruler.manifest.get(id) else {
            report
                .different
                .push((id.to_string(), "o par não está no manifesto".into()));
            return;
        };
        if self.digest.sha256_hex_of_text(text) == row.sha256 && text.lines().count() == row.lines {
            report.equal.push(id.to_string());
        } else {
            let detail = match self.expected_texts.get(id) {
                Some(expected) => first_difference(expected, text),
                None => format!(
                    "sha256 diferente ({} linhas contra {})",
                    text.lines().count(),
                    row.lines
                ),
            };
            report.different.push((id.to_string(), detail));
            report.outputs.push((id.to_string(), text.to_string()));
        }
    }

    /// A chamada exata do ASB (só `-config` e a spec): a decisão pela frase de sucesso, comparada
    /// com a do jar, e a conferência de que nada foi deixado ao lado da spec.
    pub fn check_decisions(
        &self,
        cases: &[SpecCase],
        ruler: &Ruler,
        progress: &mut dyn FnMut(&str),
        report: &mut CheckReport,
    ) -> Result<()> {
        for case in cases {
            let Some(jar) = ruler.decisions.get(&case.id) else {
                continue;
            };
            if jar != "valid" && jar != "invalid" {
                continue;
            }
            // Fora da régua (a classe Java do usuário, o prazo): o binário não tem como decidir igual.
            let class = ruler.census.get(&case.id).map(String::as_str);
            if class.is_some_and(|class| class.starts_with("excluded:")) {
                continue;
            }
            progress(&case.id);
            let sandbox = self.sandboxer.stage(case, 2)?;
            let before = listing(&sandbox.dir)?;
            let cfg = case
                .cfg_name()
                .ok_or_else(|| XtaskError::Corpus(format!("o caso {} não tem .cfg", case.id)))?;
            // A régua dá um metadir por lado: sem ele, duas execuções no mesmo sandbox e no
            // mesmo segundo colidem no `states/<carimbo>` (o assert do `FileUtil.makeMetaDir`).
            let metadir = metadir_for_run(&sandbox.metadir, "port");
            let args = [
                "-metadir".to_string(),
                metadir.display().to_string(),
                "-config".to_string(),
                sandbox.dir.join(cfg).display().to_string(),
                case.tla.clone(),
            ];
            let raw = self.runner.run(&args, &sandbox.dir)?;
            if !matches!(raw.status, RunStatus::Exited(_)) {
                report.incomplete.push((
                    case.id.clone(),
                    format!("decisions: {}", raw.status.label()),
                ));
            } else {
                let ours = if valid_in(
                    &String::from_utf8_lossy(&raw.stdout),
                    &String::from_utf8_lossy(&raw.stderr),
                ) {
                    "valid"
                } else {
                    "invalid"
                };
                if ours == jar {
                    report.decisions_equal += 1;
                } else if ours == "invalid" && raw.status == RunStatus::Exited(REFUSED_EXIT) {
                    // Uma recusa (liveness ou PlusCal) onde o jar aprovou: a diferença esperada.
                    report.decisions_refused.push(case.id.clone());
                } else {
                    report.decisions_different.push((
                        case.id.clone(),
                        jar.clone(),
                        ours.to_string(),
                    ));
                }
            }
            let after = listing(&sandbox.dir)?;
            // `FileUtil.makeMetaDir`: o jar também cria a pasta `states` ao lado da spec (e a apaga
            // ou deixa, conforme o caso). O que a conferência procura é o arquivo que o jar não
            // deixa; o metadir é comportamento dos dois.
            let extra: Vec<String> = after
                .into_iter()
                .filter(|f| !before.contains(f) && f != "states")
                .collect();
            if !extra.is_empty() {
                report.leftovers.push((case.id.clone(), extra));
            }
        }
        Ok(())
    }
}

/// O que há de errado numa recusa: o código, a frase de sucesso, a mensagem no erro padrão.
pub fn refusal_problem(raw: &RawRun) -> Option<String> {
    let stdout = String::from_utf8_lossy(&raw.stdout);
    let stderr = String::from_utf8_lossy(&raw.stderr);
    if raw.status != RunStatus::Exited(REFUSED_EXIT) {
        return Some(format!(
            "esperava o código {REFUSED_EXIT}, veio {}",
            raw.status.label()
        ));
    }
    if stdout.contains(SUCCESS_PHRASE) || stderr.contains(SUCCESS_PHRASE) {
        return Some("escreveu a frase de sucesso".to_string());
    }
    if stderr.trim().is_empty() {
        return Some("a recusa não tem mensagem no erro padrão".to_string());
    }
    None
}

/// A primeira linha em que o texto do jar e o do binário diferem.
pub fn first_difference(expected: &str, actual: &str) -> String {
    let mut jar = expected.lines();
    let mut ours = actual.lines();
    let mut number = 0;
    loop {
        number += 1;
        match (jar.next(), ours.next()) {
            (None, None) => return "sem diferença de linhas (só o fim do texto)".to_string(),
            (a, b) if a == b => {}
            (a, b) => {
                return format!(
                    "linha {number}: jar {:?} contra binário {:?}",
                    a.unwrap_or("<fim>"),
                    b.unwrap_or("<fim>")
                )
            }
        }
    }
}

/// Os nomes dos arquivos e pastas de uma pasta, em ordem.
fn listing(dir: &Path) -> Result<Vec<String>> {
    let context = format!("listando {}", dir.display());
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| XtaskError::io(context.clone(), e))? {
        let entry = entry.map_err(|e| XtaskError::io(context.clone(), e))?;
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}

/// O resumo para o terminal.
pub fn describe(report: &CheckReport) -> String {
    let mut lines = vec![format!(
        "Pares comparados: {} | iguais: {} | diferentes: {}",
        report.equal.len() + report.different.len(),
        report.equal.len(),
        report.different.len()
    )];
    lines.push(format!(
        "Execuções incompletas: {}",
        report.incomplete.len()
    ));
    if report.decisions_equal + report.decisions_different.len() + report.decisions_refused.len()
        > 0
    {
        lines.push(format!(
            "Decisões do ASB: iguais {} | recusas onde o jar aprovou {} | diferentes {} | arquivos deixados ao lado da spec em {} pares",
            report.decisions_equal,
            report.decisions_refused.len(),
            report.decisions_different.len(),
            report.leftovers.len()
        ));
    }
    for (id, detail) in &report.different {
        lines.push(format!("- {id}: {detail}"));
    }
    for (id, detail) in &report.incomplete {
        lines.push(format!("! {id}: execução incompleta ({detail})"));
    }
    for (id, jar, ours) in &report.decisions_different {
        lines.push(format!("? {id}: jar {jar}, binário {ours}"));
    }
    for (id, files) in &report.leftovers {
        lines.push(format!("~ {id}: {}", files.join(", ")));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests;
