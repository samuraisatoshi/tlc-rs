//! O comando `cli-check`: roda o binário `tlc-rs` como processo (a chamada da régua e a do ASB
//! sobre o corpus, e as linhas de comando dirigidas) e o compara com o que o jar deu (card
//! CD-TLARS-007).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::Duration;

use super::options::{canonical, positive, usage, Options};
use crate::app::cli_check::{
    describe, parse_labels, parse_manifest, CheckReport, CliChecker, ManifestRow, Ruler,
};
use crate::app::cli_usage::{check_cases, describe_check, parse_cases, UsageGround};
use crate::app::help_seal::HelpGround;
use crate::app::selection::select;
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::{CorpusSource, TextDigest};
use crate::domain::spec_case::slug_of;
use crate::infra::fs_corpus::FsCorpus;
use crate::infra::fs_fixtures::FsFixtures;
use crate::infra::fs_sandbox::FsSandboxer;
use crate::infra::program_runner::ProgramRunner;
use crate::infra::sha256::Sha256Text;

use super::{DEFAULT_CORPUS, DEFAULT_OUT};

pub(super) const CLI_CHECK_FLAGS: &[&str] = &[
    "binary",
    "corpus",
    "manifest",
    "census",
    "decisions",
    "fixtures",
    "work",
    "timeout-secs",
    "filter",
    "limit",
    "expected",
    "outputs",
    "only",
    "texts",
    "seals",
];

const DEFAULT_TIMEOUT_SECS: u64 = 300;
const DEFAULT_MANIFEST: &str = "golden/cli-corpus.tsv";
const DEFAULT_CENSUS: &str = "golden/cli-census.tsv";
const DEFAULT_DECISIONS: &str = "golden/cli-decision.tsv";
const DEFAULT_CORPUS_KNOWN: &str = "golden/cli-known-tlc18.tsv";
const DEFAULT_DECISION_KNOWN: &str = "golden/cli-decision-known-tlc18.tsv";
const DEFAULT_FIXTURES: &str = "xtask/cli-fixtures";

/// Qual parte conferir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Corpus,
    Decisions,
    Usage,
}

pub(super) fn cli_check(options: &Options) -> Result<()> {
    let parts = parts_of(options)?;
    let binary = canonical(Path::new(options.required("binary")?))?;
    let timeout = Duration::from_secs(positive(
        "timeout-secs",
        options.number("timeout-secs")?,
        DEFAULT_TIMEOUT_SECS,
    )?);
    let runner = ProgramRunner::for_classic_binary(&binary, timeout)?;
    let work = options.path_or("work", &format!("{DEFAULT_OUT}/cli-check"));
    if work.exists() {
        return Err(usage(format!(
            "a pasta de trabalho {} já existe; apague-a ou use outra em --work",
            work.display()
        )));
    }
    fs::create_dir_all(&work)
        .map_err(|e| XtaskError::io(format!("criando {}", work.display()), e))?;
    let work = canonical(&work)?;
    let mut problems = 0;

    if parts
        .iter()
        .any(|p| matches!(p, Part::Corpus | Part::Decisions))
    {
        let report = check_corpus(options, &parts, &runner, &work)?;
        println!("{}", describe(&report));
        let default_slice = options.get("filter").is_none() && options.get("limit").is_none();
        let corpus_unexplained = if parts.contains(&Part::Corpus) {
            verify_corpus_diffs(options, &report, default_slice)?
        } else {
            0
        };
        let decision_unexplained = if parts.contains(&Part::Decisions) {
            verify_decision_diffs(options, &report, default_slice)?
        } else {
            0
        };
        problems += corpus_unexplained
            + report.incomplete.len()
            + decision_unexplained
            + report.leftovers.len();
        if let Some(dir) = options.get("outputs") {
            for (id, text) in &report.outputs {
                write(&Path::new(dir).join(format!("{}.cli", slug_of(id))), text)?;
            }
        }
    }
    if parts.contains(&Part::Usage) {
        let check = check_usage(options, &runner, &work)?;
        println!("{}", describe_check(&check));
        problems += check.different.len()
            + check.refusal_violations.len()
            + check.agent_help_problems.len();
    }
    if problems > 0 {
        return Err(XtaskError::Process(format!(
            "o binário difere do jar, recusa mal ou não termina em {problems} caso(s); veja acima"
        )));
    }
    Ok(())
}

fn verify_corpus_diffs(
    options: &Options,
    report: &CheckReport,
    default_slice: bool,
) -> Result<usize> {
    let ledger = Path::new(DEFAULT_CORPUS_KNOWN);
    if !default_slice || options.get("manifest").is_some() || !ledger.exists() {
        return Ok(report.different.len());
    }
    let output_map: BTreeMap<&str, &str> = report
        .outputs
        .iter()
        .map(|(id, text)| (id.as_str(), text.as_str()))
        .collect();
    let diffs: Vec<(String, String)> = report
        .different
        .iter()
        .map(|(id, _)| {
            let sha = output_map
                .get(id.as_str())
                .map(|text| Sha256Text.sha256_hex_of_text(text))
                .unwrap_or_default();
            (id.clone(), sha)
        })
        .collect();
    let (matched, problems) = super::known_ledger::verify_pairs(&report.equal, &diffs, ledger)?;
    if problems.is_empty() {
        println!("known-tlc18 cli-corpus verified: {matched} matched, 0 changed, 0 new, 0 stale");
        return Ok(0);
    }
    eprintln!("{}", problems.join("\n"));
    Ok(problems.len())
}

fn verify_decision_diffs(
    options: &Options,
    report: &CheckReport,
    default_slice: bool,
) -> Result<usize> {
    let ledger = Path::new(DEFAULT_DECISION_KNOWN);
    if !default_slice || options.get("decisions").is_some() || !ledger.exists() {
        return Ok(report.decisions_different.len());
    }
    let known = super::known_ledger::load(ledger)?;
    let mut problems = Vec::new();
    let mut matched = 0usize;
    for (id, bin_dec, jar_dec) in &report.decisions_different {
        let key = format!("{bin_dec}->{jar_dec}");
        match known.get(id) {
            Some(expected) if expected == &key || expected == "nondeterministic" => matched += 1,
            Some(expected) => problems.push(format!(
                "changed known decision {id}: expected {expected} got {key}"
            )),
            None => problems.push(format!("new decision diff {id}: {key}")),
        }
    }
    let required = known
        .values()
        .filter(|v| v.as_str() != "nondeterministic")
        .count();
    if matched < required && report.decisions_different.len() <= matched {
        problems.push(format!(
            "stale known decision entries: matched {matched} of {required}"
        ));
    }
    if problems.is_empty() {
        println!("known-tlc18 cli-decision verified: {matched} matched, 0 changed, 0 new, 0 stale");
        return Ok(0);
    }
    eprintln!("{}", problems.join("\n"));
    Ok(problems.len())
}

fn parts_of(options: &Options) -> Result<Vec<Part>> {
    match options.get("only") {
        None | Some("all") => Ok(vec![Part::Corpus, Part::Decisions, Part::Usage]),
        Some("corpus") => Ok(vec![Part::Corpus]),
        Some("decisions") => Ok(vec![Part::Decisions]),
        Some("usage") => Ok(vec![Part::Usage]),
        Some(other) => Err(usage(format!(
            "--only desconhecida: {other} (use corpus, decisions, usage ou all)"
        ))),
    }
}

fn check_corpus(
    options: &Options,
    parts: &[Part],
    runner: &ProgramRunner,
    work: &Path,
) -> Result<CheckReport> {
    let corpus_root = canonical(&options.path_or("corpus", DEFAULT_CORPUS))?;
    let ruler = Ruler {
        manifest: parse_manifest(&read(&options.path_or("manifest", DEFAULT_MANIFEST))?)?,
        census: parse_labels(&read(&options.path_or("census", DEFAULT_CENSUS))?),
        decisions: parse_labels(&read(&options.path_or("decisions", DEFAULT_DECISIONS))?),
    };
    let corpus = FsCorpus.discover(&corpus_root)?;
    let cases = select(
        corpus.cases,
        options.get("filter"),
        options.number("limit")?,
    );
    let expected_texts =
        load_expected(options.get("expected"), cases.iter().map(|c| c.id.as_str()));
    let sandboxer = FsSandboxer::new(work.to_path_buf());
    let checker = CliChecker {
        sandboxer: &sandboxer,
        runner,
        digest: &Sha256Text,
        expected_texts: &expected_texts,
    };
    let verbose = std::env::var_os("TLARS_PROGRESS").is_some();
    let mut progress = |id: &str| {
        if verbose {
            eprintln!("{id}");
        }
    };
    let mut report = CheckReport::default();
    if parts.contains(&Part::Corpus) {
        report = checker.check_corpus(&cases, &ruler, &mut progress)?;
    }
    if parts.contains(&Part::Decisions) {
        checker.check_decisions(&cases, &ruler, &mut progress, &mut report)?;
    }
    Ok(report)
}

fn check_usage(
    options: &Options,
    runner: &ProgramRunner,
    work: &Path,
) -> Result<crate::app::cli_usage::UsageCheck> {
    let fixtures = canonical(&options.path_or("fixtures", DEFAULT_FIXTURES))?;
    let cases = parse_cases(&read(&fixtures.join("cases.tsv"))?)?;
    let manifest: BTreeMap<String, ManifestRow> =
        parse_manifest(&read(&fixtures.join("usage-corpus.tsv"))?)?;
    let expected: BTreeMap<String, String> = cases
        .iter()
        .filter_map(|case| {
            let text =
                fs::read_to_string(fixtures.join("expected").join(format!("{}.txt", case.id)))
                    .ok()?;
            Some((case.id.clone(), text))
        })
        .collect();
    let help = HelpGround {
        source: read(&options.path_or("texts", super::help_check::DEFAULT_TEXTS))?,
        manifest: read(&options.path_or("seals", super::help_check::DEFAULT_MANIFEST))?,
    };
    check_cases(
        &cases,
        &fixtures,
        &work.join("usage"),
        &FsFixtures,
        runner,
        &Sha256Text,
        &UsageGround {
            manifest: &manifest,
            expected_texts: &expected,
            help: Some(&help),
        },
    )
}

/// Os textos canônicos do jar que `cli-oracle --outputs` gravou, se a pasta existe.
fn load_expected<'a>(
    dir: Option<&str>,
    ids: impl Iterator<Item = &'a str>,
) -> BTreeMap<String, String> {
    let Some(dir) = dir else {
        return BTreeMap::new();
    };
    ids.filter_map(|id| {
        let text = fs::read_to_string(Path::new(dir).join(format!("{}.cli", slug_of(id)))).ok()?;
        Some((id.to_string(), text))
    })
    .collect()
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|e| XtaskError::io(format!("lendo {}", path.display()), e))
}

fn write(path: &Path, text: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| XtaskError::io(format!("criando {}", parent.display()), e))?;
    }
    fs::write(path, text).map_err(|e| XtaskError::io(format!("gravando {}", path.display()), e))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Options {
        Options::parse(args.iter().map(|a| a.to_string()), CLI_CHECK_FLAGS).expect("parse")
    }

    #[test]
    fn the_part_to_check_defaults_to_all_and_refuses_unknown_names() {
        assert_eq!(parts_of(&parse(&[])).expect("padrão").len(), 3);
        assert_eq!(
            parts_of(&parse(&["--only", "usage"])).expect("usage"),
            [Part::Usage]
        );
        assert!(parts_of(&parse(&["--only", "outra"])).is_err());
    }

    #[test]
    fn a_missing_binary_option_is_a_usage_error() {
        let error = cli_check(&parse(&[])).expect_err("falta --binary");
        assert_eq!(error.exit_code(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn an_actual_decision_timeout_fails_the_cli_check() {
        use std::os::unix::fs::PermissionsExt;

        let root = crate::infra::scratch_dir("cli-check-timeout");
        let corpus = root.join("corpus");
        fs::create_dir(&corpus).expect("corpus");
        fs::write(corpus.join("A.tla"), "---- MODULE A ----\n====\n").expect("spec");
        fs::write(corpus.join("A.cfg"), "").expect("config");
        let binary = root.join("slow");
        fs::write(&binary, "#!/bin/sh\nexec sleep 30\n").expect("programa");
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).expect("permissão");
        let manifest = root.join("manifest.tsv");
        let census = root.join("census.tsv");
        let decisions = root.join("decisions.tsv");
        fs::write(&manifest, "id\tlines\tsha256\n").expect("manifesto");
        fs::write(&census, "id\tclass\nA\tcompare\n").expect("censo");
        fs::write(&decisions, "id\tdecision\nA\tinvalid\n").expect("decisões");
        let work = root.join("work");
        let options = parse(&[
            "--binary",
            binary.to_str().unwrap(),
            "--corpus",
            corpus.to_str().unwrap(),
            "--manifest",
            manifest.to_str().unwrap(),
            "--census",
            census.to_str().unwrap(),
            "--decisions",
            decisions.to_str().unwrap(),
            "--work",
            work.to_str().unwrap(),
            "--only",
            "decisions",
            "--timeout-secs",
            "1",
        ]);
        let error = cli_check(&options).expect_err("timeout não pode deixar a régua verde");
        assert!(
            error.to_string().contains("não termina em 1 caso(s)"),
            "{error}"
        );
    }
}
