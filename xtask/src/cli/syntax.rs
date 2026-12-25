//! Os comandos da camada de sintaxe: `token-oracle`, `config-oracle` e `tree-oracle` (geram os
//! dumps do jar pinado) e `lexer-check`, `config-check` e `parser-check` (comparam a implementação
//! nova com eles).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::options::{canonical, positive, usage, Options};
use super::DEFAULT_CORPUS;
use crate::app::dump_check::{render, DumpCheck, DumpCheckPlan, Expected};
use crate::app::dump_oracle::{DumpOraclePlan, DumpOracleRun};
use crate::domain::dump::{DumpKind, EvalLimits};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::{DumpOracle, DumpProducer};
use crate::infra::fs_corpus::FsCorpus;
use crate::infra::fs_text::FsText;
use crate::infra::java_dump_oracle::JavaDumpOracle;
use crate::infra::java_spec_oracle::JavaSpecOracle;
use crate::infra::sha256::{FsHasher, Sha256Text};
use crate::infra::tla_check::TlaCheckSummary;
use crate::infra::tla_config_reader::TlaConfigReader;
use crate::infra::tla_eval::TlaEvalDumper;
use crate::infra::tla_parser::TlaSyntaxParser;
use crate::infra::tla_sema::{TlaInternProbe, TlaSemaAnalyzer};
use crate::infra::tla_tokenizer::TlaSyntaxTokenizer;
use crate::infra::value_script::TlaValueScript;

const DEFAULT_TIMEOUT_SECS: u64 = 300;
/// A pasta com os fontes Java das ferramentas de medição, ao lado deste crate (caminho absoluto
/// de compilação).
const TOOL_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/oracle-tools");

pub(super) const ORACLE_FLAGS: &[&str] = &[
    "jar",
    "corpus",
    "out",
    "java",
    "timeout-secs",
    "filter",
    "limit",
];
/// As opções do `eval-oracle` e do `intern-oracle`: as do oráculo comum mais os limites da régua
/// por especificação (`--max-states` só vale para a avaliação).
pub(super) const SPEC_ORACLE_FLAGS: &[&str] = &[
    "jar",
    "corpus",
    "out",
    "java",
    "filter",
    "limit",
    "max-states",
    "spec-timeout-secs",
    "jobs",
];
pub(super) const CHECK_FLAGS: &[&str] = &["corpus", "dumps", "manifest", "filter", "limit"];

/// Os casos da régua de avaliação que dependem do que não está implementado, com o motivo e o card.
const EVAL_EXCLUSIONS: &str = "golden/eval-excluded.tsv";

/// Onde cada tipo de dump fica por padrão: a pasta dos dumps do jar e o manifesto versionado.
fn defaults(kind: DumpKind) -> (&'static str, &'static str) {
    match kind {
        DumpKind::Tokens => (".oracle-out/tokens", "golden/lexer-corpus.tsv"),
        DumpKind::Config => (".oracle-out/configs", "golden/config-corpus.tsv"),
        DumpKind::Tree => (".oracle-out/trees", "golden/parser-corpus.tsv"),
        DumpKind::Semantic => (".oracle-out/sema", "golden/sema-corpus.tsv"),
        DumpKind::Eval => (".oracle-out/eval", "golden/eval-corpus.tsv"),
        DumpKind::Intern => (".oracle-out/intern", "golden/intern-corpus.tsv"),
        DumpKind::Value => (".oracle-out/value", "xtask/value-fixtures/manifest.tsv"),
        DumpKind::Search => (".oracle-out/check-summaries", "golden/check-corpus.tsv"),
    }
}

fn producer(kind: DumpKind) -> Result<&'static dyn DumpProducer> {
    match kind {
        DumpKind::Tokens => Ok(&TlaSyntaxTokenizer),
        DumpKind::Config => Ok(&TlaConfigReader),
        DumpKind::Tree => Ok(&TlaSyntaxParser),
        DumpKind::Semantic => Ok(&TlaSemaAnalyzer),
        DumpKind::Eval => Ok(&TlaEvalDumper),
        DumpKind::Intern => Ok(&TlaInternProbe),
        DumpKind::Value => Ok(&TlaValueScript),
        DumpKind::Search => Ok(&TlaCheckSummary),
    }
}

/// Os limites da régua da avaliação: número de estados, prazo por spec e JVMs em paralelo.
fn eval_limits(options: &Options) -> Result<EvalLimits> {
    let default = EvalLimits::default();
    Ok(EvalLimits {
        max_states: positive(
            "max-states",
            options.number("max-states")?,
            default.max_states,
        )?,
        spec_timeout: Duration::from_secs(positive(
            "spec-timeout-secs",
            options.number("spec-timeout-secs")?,
            default.spec_timeout.as_secs(),
        )?),
        jobs: positive("jobs", options.number("jobs")?, default.jobs)?,
    })
}

pub(super) fn dump_oracle(kind: DumpKind, options: &Options) -> Result<()> {
    let jar = canonical(Path::new(options.required("jar")?))?;
    let corpus_root = canonical(&options.path_or("corpus", DEFAULT_CORPUS))?;
    let requested = options.path_or("out", defaults(kind).0);
    fs::create_dir_all(&requested)
        .map_err(|e| XtaskError::io(format!("criando {}", requested.display()), e))?;
    let out_dir = canonical(&requested)?;
    let plan = DumpOraclePlan {
        kind,
        corpus_root,
        jar,
        java: options.get("java").unwrap_or("java").to_string(),
        tool_dir: PathBuf::from(TOOL_DIR),
        out_dir: out_dir.clone(),
        timeout: Duration::from_secs(positive(
            "timeout-secs",
            options.number("timeout-secs")?,
            DEFAULT_TIMEOUT_SECS,
        )?),
        filter: options.get("filter").map(String::from),
        limit: options.number("limit")?,
        eval: if kind.per_spec_jvm() {
            eval_limits(options)?
        } else {
            EvalLimits::default()
        },
    };
    let oracle: &dyn DumpOracle = if kind.per_spec_jvm() {
        &JavaSpecOracle
    } else {
        &JavaDumpOracle
    };
    let run = DumpOracleRun {
        corpus: &FsCorpus,
        oracle,
        hasher: &FsHasher,
    };
    let count = run.execute(&plan)?;
    println!(
        "dumps de {} gravados: {count} em {}",
        kind.label(),
        out_dir.display()
    );
    Ok(())
}

/// O gabarito do `*-check`: `--dumps` (os dumps do oráculo, com a primeira linha diferente),
/// `--manifest` (os hashes versionados) ou, sem nenhum dos dois, o manifesto do repositório.
fn expectation(kind: DumpKind, options: &Options) -> Result<(Expected, PathBuf)> {
    match (options.get("dumps"), options.get("manifest")) {
        (Some(_), Some(_)) => Err(usage("--dumps e --manifest são alternativas: passe só uma")),
        (Some(dumps), None) => {
            let dir = canonical(Path::new(dumps))?;
            Ok((Expected::Dumps(dir.clone()), dir))
        }
        (None, manifest) => {
            let file = canonical(Path::new(manifest.unwrap_or(defaults(kind).1)))?;
            Ok((Expected::Manifest(file.clone()), file))
        }
    }
}

pub(super) fn dump_check(kind: DumpKind, options: &Options) -> Result<()> {
    let corpus_root = canonical(&options.path_or("corpus", DEFAULT_CORPUS))?;
    let (expected, source) = expectation(kind, options)?;
    // A régua da busca só compara os pares que o manifesto lista; os outros estão no censo.
    let restrict_to = match kind {
        DumpKind::Search => Some(canonical(Path::new(
            options.get("manifest").unwrap_or(defaults(kind).1),
        ))?),
        _ => None,
    };
    // O que depende de algo que a implementação nova não faz não é comparado: o motivo sai no
    // relatório, para um vermelho não ser lido como divergência do avaliador.
    let excluded = match kind {
        DumpKind::Eval => Some(canonical(Path::new(EVAL_EXCLUSIONS))?),
        _ => None,
    };
    let plan = DumpCheckPlan {
        kind,
        corpus_root,
        expected,
        filter: options.get("filter").map(String::from),
        limit: options.number("limit")?,
        restrict_to,
        excluded,
    };
    let report = DumpCheck {
        corpus: &FsCorpus,
        texts: &FsText,
        producer: producer(kind)?,
        digest: &Sha256Text,
    }
    .execute(&plan)?;
    println!("{}", render(&report, &source));
    if report.all_equal() {
        return Ok(());
    }
    Err(XtaskError::Process(format!(
        "a implementação nova diverge do oráculo em {} (ou não há nada a comparar): veja o relatório acima",
        kind.label()
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::dump_check::DumpReport;

    fn parse(args: &[&str]) -> Options {
        Options::parse(args.iter().map(|a| a.to_string()), CHECK_FLAGS).expect("parse")
    }

    /// Compara as fixtures de borda versionadas com os dumps que o jar pinado produziu para elas:
    /// a implementação nova tem de reproduzi-los, sem Java e sem o corpus do TLA+ Tools.
    fn check_fixtures(kind: DumpKind) -> DumpReport {
        let folder = if kind == DumpKind::Tree {
            "parser-fixtures"
        } else {
            "oracle-fixtures"
        };
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(folder);
        let plan = DumpCheckPlan {
            kind,
            corpus_root: root.clone(),
            expected: Expected::Dumps(root.join("expected")),
            filter: None,
            limit: None,
            restrict_to: None,
            excluded: None,
        };
        let report = DumpCheck {
            corpus: &FsCorpus,
            texts: &FsText,
            producer: producer(kind).expect("produtor"),
            digest: &Sha256Text,
        }
        .execute(&plan)
        .expect("comparar as fixtures");
        assert!(report.all_equal(), "{}", render(&report, &root));
        report
    }

    #[test]
    fn the_committed_lexer_fixtures_match_the_jar_dumps() {
        assert!(check_fixtures(DumpKind::Tokens).rows.len() >= 80);
    }

    #[test]
    fn the_committed_config_fixtures_match_the_jar_dumps() {
        assert!(check_fixtures(DumpKind::Config).rows.len() >= 40);
    }

    #[test]
    fn the_committed_parser_fixtures_match_the_jar_dumps() {
        assert!(check_fixtures(DumpKind::Tree).rows.len() >= 100);
    }

    #[test]
    fn the_embedded_standard_modules_match_the_golden_manifest() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let plan = DumpCheckPlan {
            kind: DumpKind::Tree,
            corpus_root: repo.join("tla-syntax/src/standard_modules"),
            expected: Expected::Manifest(repo.join("golden/standard-modules.tsv")),
            filter: None,
            limit: None,
            restrict_to: None,
            excluded: None,
        };
        let report = DumpCheck {
            corpus: &FsCorpus,
            texts: &FsText,
            producer: producer(DumpKind::Tree).expect("produtor"),
            digest: &Sha256Text,
        }
        .execute(&plan)
        .expect("comparar os módulos padrão");
        assert!(report.all_equal(), "{}", render(&report, &repo));
        assert_eq!(report.rows.len(), 10);
    }

    /// Compara a análise semântica nova com os manifestos (número de linhas e SHA-256 do dump que o
    /// jar pinado produziu) de uma pasta de especificações, sem Java.
    fn check_semantic(corpus_root: PathBuf, manifest: PathBuf) -> DumpReport {
        let plan = DumpCheckPlan {
            kind: DumpKind::Semantic,
            corpus_root: corpus_root.clone(),
            expected: Expected::Manifest(manifest),
            filter: None,
            limit: None,
            restrict_to: None,
            excluded: None,
        };
        let report = DumpCheck {
            corpus: &FsCorpus,
            texts: &FsText,
            producer: producer(DumpKind::Semantic).expect("produtor"),
            digest: &Sha256Text,
        }
        .execute(&plan)
        .expect("comparar a análise semântica");
        assert!(report.all_equal(), "{}", render(&report, &corpus_root));
        report
    }

    #[test]
    fn the_committed_semantic_fixtures_match_the_jar_manifest() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sema-fixtures");
        let report = check_semantic(root.clone(), root.join("manifest.tsv"));
        assert!(report.rows.len() >= 500);
    }

    #[test]
    fn the_embedded_standard_modules_analyze_like_the_jar() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let report = check_semantic(
            repo.join("tla-syntax/src/standard_modules"),
            repo.join("golden/standard-modules-sema.tsv"),
        );
        assert_eq!(report.rows.len(), 10);
    }

    /// Compara a tabela de nomes internados que o front-end novo deixa com a do jar (o dump de
    /// internação), por manifesto, sem Java.
    fn check_intern(corpus_root: PathBuf, manifest: PathBuf) -> DumpReport {
        let plan = DumpCheckPlan {
            kind: DumpKind::Intern,
            corpus_root: corpus_root.clone(),
            expected: Expected::Manifest(manifest),
            filter: None,
            limit: None,
            restrict_to: None,
            excluded: None,
        };
        let report = DumpCheck {
            corpus: &FsCorpus,
            texts: &FsText,
            producer: producer(DumpKind::Intern).expect("produtor"),
            digest: &Sha256Text,
        }
        .execute(&plan)
        .expect("comparar a tabela de nomes");
        assert!(report.all_equal(), "{}", render(&report, &corpus_root));
        report
    }

    /// Compara o verificador novo com o manifesto do resumo da busca (término, contagens,
    /// profundidade, mensagem e traço que o jar pinado deu) de uma pasta de pares, sem Java.
    fn assert_manifest_with_known(report: &DumpReport, known_path: &Path, corpus_root: &Path) {
        let content = std::fs::read_to_string(known_path).expect("read known-tlc18.tsv");
        let mut known = std::collections::BTreeMap::new();
        for line in content.lines().skip(1) {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let mut cols = trimmed.splitn(3, '\t');
            let id = cols.next().expect("id");
            let sha = cols.next().expect("sha256");
            known.insert(id.to_string(), sha.to_string());
        }
        let mut problems = Vec::new();
        for row in &report.rows {
            match &row.outcome {
                crate::app::dump_check::Outcome::Equal => {
                    if known.contains_key(&row.id) {
                        problems.push(format!("stale known entry: {}", row.id));
                    }
                }
                crate::app::dump_check::Outcome::HashDiffers { actual, .. } => {
                    match known.get(&row.id) {
                        Some(expected) if expected == actual => {}
                        Some(expected) => problems.push(format!(
                            "changed known entry {}: expected {} got {}",
                            row.id, expected, actual
                        )),
                        None => problems.push(format!("new diff {}: {}", row.id, actual)),
                    }
                }
                crate::app::dump_check::Outcome::Excluded(_) => {}
                other => problems.push(format!("unexpected outcome {}: {:?}", row.id, other)),
            }
        }
        assert!(
            problems.is_empty(),
            "{}\n{}",
            problems.join("\n"),
            render(report, corpus_root)
        );
    }

    fn check_search(corpus_root: PathBuf, manifest: PathBuf) -> DumpReport {
        let plan = DumpCheckPlan {
            kind: DumpKind::Search,
            corpus_root: corpus_root.clone(),
            expected: Expected::Manifest(manifest.clone()),
            filter: None,
            limit: None,
            restrict_to: Some(manifest),
            excluded: None,
        };
        let report = DumpCheck {
            corpus: &FsCorpus,
            texts: &FsText,
            producer: producer(DumpKind::Search).expect("produtor"),
            digest: &Sha256Text,
        }
        .execute(&plan)
        .expect("comparar a busca");
        assert_manifest_with_known(&report, &corpus_root.join("known-tlc18.tsv"), &corpus_root);
        report
    }

    #[test]
    fn the_committed_search_fixtures_match_the_jar_manifest() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("check-fixtures");
        let report = check_search(root.clone(), root.join("check-corpus.tsv"));
        assert!(report.rows.len() >= 40);
    }

    /// Compara o avaliador novo com o manifesto (linhas e SHA-256 do dump que o jar pinado produziu)
    /// de uma pasta de pares spec e `.cfg`, sem Java.
    fn check_eval(corpus_root: PathBuf, manifest: PathBuf) -> DumpReport {
        let plan = DumpCheckPlan {
            kind: DumpKind::Eval,
            corpus_root: corpus_root.clone(),
            expected: Expected::Manifest(manifest),
            filter: None,
            limit: None,
            restrict_to: None,
            excluded: None,
        };
        let report = DumpCheck {
            corpus: &FsCorpus,
            texts: &FsText,
            producer: producer(DumpKind::Eval).expect("produtor"),
            digest: &Sha256Text,
        }
        .execute(&plan)
        .expect("comparar o avaliador");
        assert_manifest_with_known(&report, &corpus_root.join("known-tlc18.tsv"), &corpus_root);
        report
    }

    #[test]
    fn the_committed_evaluator_fixtures_match_the_jar_manifest() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("eval-fixtures");
        let report = check_eval(root.clone(), root.join("manifest.tsv"));
        assert!(report.rows.len() >= 60);
    }

    #[test]
    fn the_committed_semantic_fixtures_leave_the_same_name_table_as_the_jar() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sema-fixtures");
        let report = check_intern(root.clone(), root.join("intern-manifest.tsv"));
        assert!(report.rows.len() >= 500);
    }

    #[test]
    fn the_embedded_standard_modules_leave_the_same_name_table_as_the_jar() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let report = check_intern(
            repo.join("tla-syntax/src/standard_modules"),
            repo.join("golden/standard-modules-intern.tsv"),
        );
        assert_eq!(report.rows.len(), 10);
    }

    #[test]
    fn the_committed_value_fixtures_match_the_jar_manifest() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("value-fixtures");
        let plan = DumpCheckPlan {
            kind: DumpKind::Value,
            corpus_root: root.clone(),
            expected: Expected::Manifest(root.join("manifest.tsv")),
            filter: None,
            limit: None,
            restrict_to: None,
            excluded: None,
        };
        let report = DumpCheck {
            corpus: &FsCorpus,
            texts: &FsText,
            producer: producer(DumpKind::Value).expect("produtor"),
            digest: &Sha256Text,
        }
        .execute(&plan)
        .expect("comparar os valores");
        assert_manifest_with_known(&report, &root.join("known-tlc18.tsv"), &root);
        assert!(report.rows.len() >= 960);
    }

    #[test]
    fn dumps_and_manifest_are_alternatives() {
        let both = parse(&["--dumps", "a", "--manifest", "b"]);
        assert!(expectation(DumpKind::Tokens, &both).is_err());
    }

    #[test]
    fn each_kind_has_its_own_defaults() {
        assert_ne!(defaults(DumpKind::Tokens), defaults(DumpKind::Config));
        assert_ne!(defaults(DumpKind::Tree), defaults(DumpKind::Config));
        assert_ne!(defaults(DumpKind::Tree), defaults(DumpKind::Tokens));
    }
}
