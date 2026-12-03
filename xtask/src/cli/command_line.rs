//! Os comandos `cli-oracle` e `cli-usage-oracle`: a régua da linha de comando (card
//! CD-TLARS-007). O primeiro grava, de rodadas do `oracle-run` do TLC, o manifesto da saída
//! normalizada inteira, o censo e as decisões do ASB; o segundo roda no jar as linhas de comando
//! dirigidas de uma pasta de fixtures e grava o manifesto e o texto esperado de cada caso.

use std::fs;
use std::path::Path;
use std::time::Duration;

use super::options::{canonical, positive, usage, Options};
use crate::app::cli_oracle::{
    build_decisions, build_with_declarations, describe, describe_decisions,
};
use crate::app::cli_usage::{describe as describe_usage, parse_cases, run_cases};
use crate::app::jar::verify_pinned_jar;
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::ArtifactStore;
use crate::domain::spec_case::slug_of;
use crate::infra::fs_fixtures::FsFixtures;
use crate::infra::fs_store::FsStore;
use crate::infra::program_runner::ProgramRunner;
use crate::infra::sha256::{FsHasher, Sha256Text};

pub(super) const CLI_ORACLE_FLAGS: &[&str] = &[
    "run",
    "asb-run",
    "verdict-run",
    "out",
    "outputs",
    "exclusions",
    "verdict",
];
pub(super) const USAGE_ORACLE_FLAGS: &[&str] =
    &["jar", "java", "fixtures", "work", "out", "timeout-secs"];

const DEFAULT_OUT: &str = "golden";
const DEFAULT_FIXTURES: &str = "xtask/cli-fixtures";
const DEFAULT_WORK: &str = ".oracle-out/cli-usage";
const DEFAULT_TIMEOUT_SECS: u64 = 60;
const MANIFEST_FILE: &str = "cli-corpus.tsv";
const CENSUS_FILE: &str = "cli-census.tsv";
const DECISION_FILE: &str = "cli-decision.tsv";
const CASES_FILE: &str = "cases.tsv";
const USAGE_MANIFEST_FILE: &str = "usage-corpus.tsv";
const EXPECTED_DIR: &str = "expected";
const DEFAULT_EXCLUSIONS: &str = "golden/cli-excluded.tsv";
const DEFAULT_VERDICT: &str = "golden/cli-verdict.tsv";

pub(super) fn cli_oracle(options: &Options) -> Result<()> {
    let store = FsStore::new(options.required("run")?.into());
    let exclusions: std::collections::BTreeMap<String, String> =
        std::fs::read_to_string(options.path_or("exclusions", DEFAULT_EXCLUSIONS))
            .map(|text| crate::app::cli_check::parse_labels(&text))
            .unwrap_or_default();
    let verdict_only: std::collections::BTreeMap<String, String> =
        std::fs::read_to_string(options.path_or("verdict", DEFAULT_VERDICT))
            .map(|text| crate::app::cli_check::parse_labels(&text))
            .unwrap_or_default();
    let verdict_records = match options.get("verdict-run") {
        Some(run) => Some(FsStore::new(run.into()).load_all()?),
        None => None,
    };
    let report = build_with_declarations(
        &store.load_all()?,
        &Sha256Text,
        &exclusions,
        &verdict_only,
        verdict_records.as_deref(),
    )?;
    let out = options.path_or("out", DEFAULT_OUT);
    write(&out.join(MANIFEST_FILE), &report.manifest)?;
    write(&out.join(CENSUS_FILE), &report.census)?;
    if let Some(dir) = options.get("outputs") {
        for (id, text) in &report.outputs {
            write(&Path::new(dir).join(format!("{}.cli", slug_of(id))), text)?;
        }
    }
    println!("{}", describe(&report));
    println!(
        "gravados {MANIFEST_FILE} e {CENSUS_FILE} em {}",
        out.display()
    );
    if let Some(asb_run) = options.get("asb-run") {
        let asb = FsStore::new(asb_run.into());
        let decisions = build_decisions(&asb.load_all()?)?;
        write(&out.join(DECISION_FILE), &decisions.manifest)?;
        println!("{}", describe_decisions(&decisions));
        println!("gravado {DECISION_FILE} em {}", out.display());
    }
    Ok(())
}

pub(super) fn cli_usage_oracle(options: &Options) -> Result<()> {
    let jar = canonical(Path::new(options.required("jar")?))?;
    verify_pinned_jar(&FsHasher, &jar)?;
    let fixtures = canonical(&options.path_or("fixtures", DEFAULT_FIXTURES))?;
    let work = options.path_or("work", DEFAULT_WORK);
    if work.exists() {
        return Err(usage(format!(
            "a pasta de trabalho {} já existe; apague-a ou use outra em --work",
            work.display()
        )));
    }
    fs::create_dir_all(&work)
        .map_err(|e| XtaskError::io(format!("criando {}", work.display()), e))?;
    let work = canonical(&work)?;
    let timeout = Duration::from_secs(positive(
        "timeout-secs",
        options.number("timeout-secs")?,
        DEFAULT_TIMEOUT_SECS,
    )?);
    let runner = ProgramRunner::for_jar(options.get("java").unwrap_or("java"), &jar, timeout)?;
    let cases_path = fixtures.join(CASES_FILE);
    let cases = parse_cases(
        &fs::read_to_string(&cases_path)
            .map_err(|e| XtaskError::io(format!("lendo {}", cases_path.display()), e))?,
    )?;
    let report = run_cases(&cases, &fixtures, &work, &FsFixtures, &runner, &Sha256Text)?;
    let out = options.path_or("out", DEFAULT_FIXTURES);
    write(&out.join(USAGE_MANIFEST_FILE), &report.manifest)?;
    for (id, text) in &report.outputs {
        write(&out.join(EXPECTED_DIR).join(format!("{id}.txt")), text)?;
    }
    for (id, files) in &report.artifacts {
        for (name, bytes) in files {
            write_bytes(
                &out.join(crate::app::cli_usage::FILES_DIR)
                    .join(id)
                    .join(name),
                bytes,
            )?;
        }
    }
    println!("{}", describe_usage(&report));
    println!(
        "gravados {USAGE_MANIFEST_FILE} e {EXPECTED_DIR}/ em {}",
        out.display()
    );
    Ok(())
}

fn write(path: &Path, text: &str) -> Result<()> {
    write_bytes(path, text.as_bytes())
}

fn write_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| XtaskError::io(format!("criando {}", parent.display()), e))?;
    }
    fs::write(path, bytes).map_err(|e| XtaskError::io(format!("gravando {}", path.display()), e))
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;
    use crate::domain::ports::TextDigest;

    fn golden(name: &str) -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("golden")
            .join(name);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("lendo {}: {e}", path.display()))
    }

    /// As linhas de dados de um TSV (sem o cabeçalho), cada uma em colunas.
    fn rows(text: &str) -> Vec<Vec<String>> {
        text.lines()
            .skip(1)
            .map(|line| line.split('\t').map(str::to_string).collect())
            .collect()
    }

    fn ids(text: &str) -> BTreeSet<String> {
        rows(text).into_iter().map(|row| row[0].clone()).collect()
    }

    #[test]
    fn the_committed_census_and_decisions_cover_exactly_the_evaluation_corpus() {
        let corpus = ids(&golden("eval-corpus.tsv"));
        for file in [CENSUS_FILE, DECISION_FILE] {
            let text = golden(file);
            assert_eq!(ids(&text), corpus, "{file}");
            assert_eq!(rows(&text).len(), corpus.len(), "{file}: id repetido");
        }
    }

    #[test]
    fn the_committed_manifest_has_exactly_the_compared_pairs() {
        let census = golden(CENSUS_FILE);
        let classes: BTreeMap<String, (String, String)> = rows(&census)
            .into_iter()
            .map(|row| (row[0].clone(), (row[1].clone(), row[2].clone())))
            .collect();
        let compared: BTreeSet<String> = classes
            .iter()
            .filter(|(_, (class, _))| class == "compare" || class == "compare:verdict")
            .map(|(id, _)| id.clone())
            .collect();
        assert_eq!(ids(&golden(MANIFEST_FILE)), compared);
        for (id, (class, reason)) in &classes {
            let known =
                class == "compare" || class == "compare:verdict" || class.starts_with("excluded:");
            assert!(known, "{id}: classe desconhecida {class}");
            assert_eq!(
                reason.is_empty(),
                class == "compare",
                "{id}: só a classe compare dispensa o motivo"
            );
        }
    }

    #[test]
    fn the_committed_usage_manifest_matches_the_case_list_and_the_expected_texts() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("cli-fixtures");
        let read = |path: &Path| {
            fs::read_to_string(path).unwrap_or_else(|e| panic!("lendo {}: {e}", path.display()))
        };
        let cases = parse_cases(&read(&dir.join(CASES_FILE))).expect("lista de casos");
        let manifest = read(&dir.join(USAGE_MANIFEST_FILE));
        let listed: BTreeSet<String> = cases.iter().map(|c| c.id.clone()).collect();
        assert_eq!(
            ids(&manifest),
            listed,
            "o manifesto cobre exatamente os casos"
        );
        assert_eq!(rows(&manifest).len(), cases.len(), "id repetido");
        for row in rows(&manifest) {
            let text = read(&dir.join(EXPECTED_DIR).join(format!("{}.txt", row[0])));
            assert_eq!(
                text.lines().count().to_string(),
                row[1],
                "{}: linhas",
                row[0]
            );
            assert_eq!(
                Sha256Text.sha256_hex_of_text(&text),
                row[2],
                "{}: sha256",
                row[0]
            );
            assert!(
                text.lines()
                    .last()
                    .is_some_and(|l| l.starts_with("status ")),
                "{}: falta a linha de término",
                row[0]
            );
        }
    }

    #[test]
    fn the_committed_decisions_use_only_the_known_labels() {
        for row in rows(&golden(DECISION_FILE)) {
            let known = matches!(
                row[1].as_str(),
                "valid" | "invalid" | "excluded:timeout" | "excluded:unstable"
            );
            assert!(known, "{}: decisão desconhecida {}", row[0], row[1]);
        }
    }
}
