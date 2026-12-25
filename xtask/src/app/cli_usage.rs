//! Caso de uso das linhas de comando dirigidas (card CD-TLARS-007): para cada caso de uma lista
//! versionada (`cases.tsv`), roda o programa medido (o jar ou o binário novo) numa pasta nova com
//! as fixtures e guarda o texto canônico da execução: a saída normalizada e o término. O jar dá o
//! gabarito; o binário novo é comparado com ele caso a caso.

use std::path::Path;

use std::collections::BTreeMap;

use crate::app::cli_check::{first_difference, refusal_problem, ManifestRow};
use crate::app::help_seal::{self, HelpGround};
use crate::domain::cli_census::canonical_text_masked;
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::{CommandRunner, FixtureStager, TextDigest};
use crate::domain::run::RunStatus;

/// Cabeçalho da lista de casos (a última coluna, os arquivos gerados, pode ser vazia).
pub const CASES_HEADER: &str = "id\texpect\targs\tfiles";
/// Onde ficam os arquivos gerados pelo jar, por caso, para comparar byte a byte.
pub const FILES_DIR: &str = "expected-files";
/// Cabeçalho do manifesto: o mesmo dos outros manifestos.
pub const MANIFEST_HEADER: &str = "id\tlines\tsha256";
/// O lugar, nos argumentos, da pasta de trabalho do caso.
const DIR_PLACEHOLDER: &str = "{dir}";

/// O que se espera do binário novo num caso (o jar dá sempre o gabarito).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expect {
    /// Mesma saída normalizada e mesmo término que o jar.
    Same,
    /// O jar aceita ou faz algo que o binário não porta: o binário recusa por escrito, com
    /// código de saída próprio, e nunca escreve a frase de sucesso.
    Refuse,
    /// A ajuda para agents do binário novo (card 022), que de propósito não é a do jar: o jar
    /// roda o caso só para guardar a saída dele como evidência, e o binário é conferido contra o
    /// texto selado (hash, código 0, erro padrão vazio, só ASCII).
    AgentHelp,
    /// Um pedido `--help-llm` com uma palavra que não cabe (card 027): o jar recusa a opção, e o
    /// binário tem de sair com código 1, nada no padrão e um erro limpo no erro padrão.
    HelpRefused,
    Verdict,
}

impl Expect {
    pub fn parse(label: &str) -> Option<Expect> {
        match label {
            "same" => Some(Expect::Same),
            "refuse" => Some(Expect::Refuse),
            "agent-help" => Some(Expect::AgentHelp),
            "help-refused" => Some(Expect::HelpRefused),
            "verdict" => Some(Expect::Verdict),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageCase {
    pub id: String,
    pub expect: Expect,
    /// Os argumentos, separados por espaço no arquivo; `{dir}` vira a pasta de trabalho.
    pub args: Vec<String>,
    /// Os arquivos que o caso gera (só o nome, na pasta do caso), comparados byte a byte.
    pub files: Vec<String>,
}

impl UsageCase {
    pub fn expanded_args(&self, dir: &Path) -> Vec<String> {
        let dir = dir.display().to_string();
        self.args
            .iter()
            .map(|arg| arg.replace(DIR_PLACEHOLDER, &dir))
            .collect()
    }
}

/// Lê a lista de casos: um por linha, `id TAB expect TAB argumentos TAB arquivos` (os
/// argumentos e os arquivos podem ser vazios; os arquivos vão separados por vírgula).
pub fn parse_cases(text: &str) -> Result<Vec<UsageCase>> {
    let mut lines = text.lines();
    if lines.next() != Some(CASES_HEADER) {
        return Err(XtaskError::Corpus(format!(
            "a lista de casos precisa começar com o cabeçalho {CASES_HEADER:?}"
        )));
    }
    let mut cases: Vec<UsageCase> = Vec::new();
    for line in lines.filter(|l| !l.trim().is_empty()) {
        let mut columns = line.splitn(4, '\t');
        let id = columns.next().unwrap_or("").trim();
        let label = columns.next().unwrap_or("").trim();
        let args = columns.next().unwrap_or("");
        let files = columns.next().unwrap_or("");
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(XtaskError::Corpus(format!(
                "id de caso inválido (só letras, dígitos e hífen): {id:?}"
            )));
        }
        if cases.iter().any(|c| c.id == id) {
            return Err(XtaskError::Corpus(format!("caso repetido: {id}")));
        }
        let expect = Expect::parse(label).ok_or_else(|| {
            XtaskError::Corpus(format!(
                "caso {id}: a expectativa precisa ser same, refuse, agent-help, help-refused ou verdict, e veio {label:?}"
            ))
        })?;
        let files: Vec<String> = files
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(String::from)
            .collect();
        for name in &files {
            if name.contains('/') || name.contains('\\') || name == "." || name == ".." {
                return Err(XtaskError::Corpus(format!(
                    "caso {id}: o arquivo {name:?} precisa ser um nome simples"
                )));
            }
        }
        cases.push(UsageCase {
            id: id.to_string(),
            expect,
            args: args.split_whitespace().map(String::from).collect(),
            files,
        });
    }
    Ok(cases)
}

/// Os arquivos de um caso, por nome, byte a byte.
pub type CaseArtifacts = Vec<(String, Vec<u8>)>;

/// O resultado de rodar um caso: o texto canônico e os arquivos declarados, byte a byte.
#[derive(Debug, PartialEq, Eq)]
pub struct Attempt {
    pub text: String,
    pub files: CaseArtifacts,
}

#[derive(Debug)]
pub struct UsageReport {
    /// `id TAB lines TAB sha256` de todos os casos, em ordem de id.
    pub manifest: String,
    /// O texto canônico de cada caso, em ordem de id.
    pub outputs: Vec<(String, String)>,
    /// Os arquivos gerados por cada caso, em ordem de id (o gabarito de `-dump`).
    pub artifacts: Vec<(String, CaseArtifacts)>,
}

/// Roda cada caso duas vezes, cada uma numa pasta nova, e recusa o caso cuja saída varia: um caso
/// dirigido que não se repete não serve de gabarito.
pub fn run_cases(
    cases: &[UsageCase],
    fixtures: &Path,
    work: &Path,
    stager: &dyn FixtureStager,
    runner: &dyn CommandRunner,
    digest: &dyn TextDigest,
) -> Result<UsageReport> {
    let mut sorted: Vec<&UsageCase> = cases.iter().collect();
    sorted.sort_by(|a, b| a.id.cmp(&b.id));
    let mut report = UsageReport {
        manifest: format!("{MANIFEST_HEADER}\n"),
        outputs: Vec::new(),
        artifacts: Vec::new(),
    };
    let mut unstable: Vec<String> = Vec::new();
    for case in sorted {
        let first = run_once(case, fixtures, work, 1, stager, runner)?;
        let second = run_once(case, fixtures, work, 2, stager, runner)?;
        if first != second {
            unstable.push(case.id.clone());
            continue;
        }
        report.manifest.push_str(&format!(
            "{}\t{}\t{}\n",
            case.id,
            first.text.lines().count(),
            digest.sha256_hex_of_text(&first.text)
        ));
        report.artifacts.push((case.id.clone(), first.files));
        report.outputs.push((case.id.clone(), first.text));
    }
    if !unstable.is_empty() {
        return Err(XtaskError::Corpus(format!(
            "não se repetem (as duas execuções deram saídas diferentes): {}",
            unstable.join(", ")
        )));
    }
    Ok(report)
}

fn run_once(
    case: &UsageCase,
    fixtures: &Path,
    work: &Path,
    attempt: u32,
    stager: &dyn FixtureStager,
    runner: &dyn CommandRunner,
) -> Result<Attempt> {
    let dir = stager.stage(fixtures, work, &case.id, attempt)?;
    let raw = runner.run(&case.expanded_args(&dir), &dir)?;
    if matches!(raw.status, RunStatus::TimedOut | RunStatus::Signaled) {
        return Err(XtaskError::Process(format!(
            "o caso {} terminou com {}: um caso dirigido tem de terminar",
            case.id,
            raw.status.label()
        )));
    }
    let text = canonical_text_masked(
        &raw.status,
        &String::from_utf8_lossy(&raw.stdout),
        &String::from_utf8_lossy(&raw.stderr),
        &dir.display().to_string(),
    );
    let files = case
        .files
        .iter()
        .map(|name| {
            let path = dir.join(name);
            let bytes = std::fs::read(&path)
                .map_err(|e| XtaskError::io(format!("lendo {}", path.display()), e))?;
            Ok((name.clone(), bytes))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Attempt { text, files })
}

/// O resultado de conferir o binário novo contra os casos dirigidos.
#[derive(Debug, Default)]
pub struct UsageCheck {
    /// Casos `same` com a mesma saída normalizada e o mesmo término que o jar.
    pub equal: Vec<String>,
    /// Casos `same` diferentes do jar: o id e a primeira linha diferente.
    pub different: Vec<(String, String)>,
    /// Casos `refuse` recusados como devem.
    pub refused: Vec<String>,
    /// Casos `refuse` em que a recusa não vale.
    pub refusal_violations: Vec<(String, String)>,
    /// Casos `agent-help` com a ajuda selada certa.
    pub agent_help: Vec<String>,
    /// Casos `agent-help` com algo errado: o id e o problema.
    pub agent_help_problems: Vec<(String, String)>,
}

/// O gabarito do jar para os casos dirigidos: o manifesto e, se estiverem à mão, os textos.
pub struct UsageGround<'a> {
    pub manifest: &'a BTreeMap<String, ManifestRow>,
    pub expected_texts: &'a BTreeMap<String, String>,
    /// Os textos selados da ajuda e o manifesto, para os casos `agent-help`.
    pub help: Option<&'a HelpGround>,
}

/// Roda cada caso no programa medido (o binário novo) e compara com o jar: os casos `same` pela
/// saída canônica inteira, os `refuse` pela recusa (código, ausência da frase de sucesso e uma
/// mensagem no erro padrão).
pub fn check_cases(
    cases: &[UsageCase],
    fixtures: &Path,
    work: &Path,
    stager: &dyn FixtureStager,
    runner: &dyn CommandRunner,
    digest: &dyn TextDigest,
    ground: &UsageGround<'_>,
) -> Result<UsageCheck> {
    let mut check = UsageCheck::default();
    let verified = ground
        .help
        .map(help_seal::verified)
        .transpose()
        .map_err(|e| {
            XtaskError::Corpus(format!(
                "os textos da ajuda não conferem com o manifesto: {e}"
            ))
        })?;
    for case in cases {
        let dir = stager.stage(fixtures, work, &case.id, 1)?;
        let raw = runner.run(&case.expanded_args(&dir), &dir)?;
        match case.expect {
            Expect::AgentHelp => {
                let verified = verified.as_ref().ok_or_else(|| {
                    XtaskError::Corpus(format!(
                        "o caso {} espera a ajuda para agents e faltam os textos selados",
                        case.id
                    ))
                })?;
                let topic = help_seal::topic_of_args(verified, &case.args);
                match help_seal::help_problem(verified, &topic, &raw) {
                    None => check.agent_help.push(case.id.clone()),
                    Some(problem) => check.agent_help_problems.push((case.id.clone(), problem)),
                }
            }
            Expect::HelpRefused => match help_seal::help_refusal_problem(&raw) {
                None => check.agent_help.push(case.id.clone()),
                Some(problem) => check.agent_help_problems.push((case.id.clone(), problem)),
            },
            Expect::Refuse => match refusal_problem(&raw) {
                None => check.refused.push(case.id.clone()),
                Some(problem) => check.refusal_violations.push((case.id.clone(), problem)),
            },
            Expect::Verdict => {
                let text = canonical_text_masked(
                    &raw.status,
                    &String::from_utf8_lossy(&raw.stdout),
                    &String::from_utf8_lossy(&raw.stderr),
                    &dir.display().to_string(),
                );
                let expected = ground.expected_texts.get(&case.id).ok_or_else(|| {
                    XtaskError::Corpus(format!("o caso {} não tem gabarito em expected/", case.id))
                })?;
                match verdict_problem(expected, &text) {
                    None => check.equal.push(case.id.clone()),
                    Some(problem) => check.different.push((case.id.clone(), problem)),
                }
            }
            Expect::Same => {
                let text = canonical_text_masked(
                    &raw.status,
                    &String::from_utf8_lossy(&raw.stdout),
                    &String::from_utf8_lossy(&raw.stderr),
                    &dir.display().to_string(),
                );
                let row = ground.manifest.get(&case.id).ok_or_else(|| {
                    XtaskError::Corpus(format!("o caso {} não está no manifesto", case.id))
                })?;
                if digest.sha256_hex_of_text(&text) == row.sha256
                    && text.lines().count() == row.lines
                {
                    match files_problem(case, fixtures, &dir)? {
                        None => check.equal.push(case.id.clone()),
                        Some(problem) => check.different.push((case.id.clone(), problem)),
                    }
                } else {
                    let detail = match ground.expected_texts.get(&case.id) {
                        Some(expected) => first_difference(expected, &text),
                        None => "sha256 diferente".to_string(),
                    };
                    check.different.push((case.id.clone(), detail));
                }
            }
        }
    }
    Ok(check)
}

fn verdict_problem(expected: &str, actual: &str) -> Option<String> {
    fn exit_of(text: &str) -> &str {
        text.lines()
            .rev()
            .find(|line| line.starts_with("status exit:"))
            .unwrap_or("")
    }
    fn line_ending_with<'a>(text: &'a str, needle: &str) -> Option<&'a str> {
        text.lines().rev().find(|line| line.contains(needle))
    }
    let verdict_of = |text: &str| {
        if text.contains("Model checking completed. No error has been found.") {
            "success"
        } else if text.contains("Error: Parsing or semantic analysis failed.") {
            "parse-failed"
        } else if text.contains("Error: Invariant ") && text.contains(" is violated") {
            "invariant"
        } else if text.contains("Error: Deadlock reached.") {
            "deadlock"
        } else if text.contains("Error: Temporal propert") {
            "liveness"
        } else if text.contains("Error: ") {
            "eval-error"
        } else {
            "other"
        }
    };
    let exp_exit = exit_of(expected);
    let act_exit = exit_of(actual);
    if exp_exit != act_exit {
        return Some(format!("status esperado {exp_exit:?}, obtido {act_exit:?}"));
    }
    let exp_verdict = verdict_of(expected);
    let act_verdict = verdict_of(actual);
    if exp_verdict != act_verdict {
        return Some(format!(
            "veredito esperado {exp_verdict:?}, obtido {act_verdict:?}"
        ));
    }
    for marker in [
        " states left on queue.",
        "The depth of the complete state graph search is ",
    ] {
        if let Some(exp_line) = line_ending_with(expected, marker) {
            let act_line = line_ending_with(actual, marker).unwrap_or("");
            if exp_line != act_line {
                return Some(format!("resumo esperado {exp_line:?}, obtido {act_line:?}"));
            }
        }
    }
    None
}

/// O que há de errado nos arquivos gerados do caso: a primeira linha que difere do gabarito.
fn files_problem(case: &UsageCase, fixtures: &Path, dir: &Path) -> Result<Option<String>> {
    for name in &case.files {
        let actual_path = dir.join(name);
        let expected_path = fixtures.join(FILES_DIR).join(&case.id).join(name);
        let actual = std::fs::read(&actual_path)
            .map_err(|e| XtaskError::io(format!("lendo {}", actual_path.display()), e))?;
        let expected = std::fs::read(&expected_path).map_err(|e| {
            XtaskError::Corpus(format!(
                "o gabarito de {name} do caso {} não existe ({}): {e}",
                case.id,
                expected_path.display()
            ))
        })?;
        if actual != expected {
            return Ok(Some(format!(
                "arquivo {name}: {}",
                first_difference(
                    &String::from_utf8_lossy(&expected),
                    &String::from_utf8_lossy(&actual)
                )
            )));
        }
    }
    Ok(None)
}

pub fn describe_check(check: &UsageCheck) -> String {
    let mut lines = vec![format!(
        "Casos dirigidos: iguais {} | diferentes {} | recusados {} | recusas com problema {} | ajuda para agents {} | ajuda com problema {}",
        check.equal.len(),
        check.different.len(),
        check.refused.len(),
        check.refusal_violations.len(),
        check.agent_help.len(),
        check.agent_help_problems.len()
    )];
    for (id, detail) in &check.different {
        lines.push(format!("- {id}: {detail}"));
    }
    for (id, detail) in &check.refusal_violations {
        lines.push(format!("! {id}: {detail}"));
    }
    for (id, detail) in &check.agent_help_problems {
        lines.push(format!("! {id}: {detail}"));
    }
    lines.join("\n")
}

pub fn describe(report: &UsageReport) -> String {
    let mut lines = vec![format!("Casos: {}", report.outputs.len())];
    for (id, text) in &report.outputs {
        let status = text
            .lines()
            .last()
            .and_then(|l| l.strip_prefix("status "))
            .unwrap_or("?");
        lines.push(format!("  {id}: {status}"));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests;
