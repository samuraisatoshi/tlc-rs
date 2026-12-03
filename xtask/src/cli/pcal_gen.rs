//! `pcal-gen`: a régua do módulo TLA+ que o `pcal.trans` escreve (cardtask CD-TLARS-010-T11).
//!
//! Com `--jar` regrava `golden/pcal-gen` (o módulo reescrito, a saída do `pcal.trans` e o motivo de
//! cada spec sem módulo); sem `--jar` compara o módulo do port com o golden, byte a byte.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::Duration;

use super::options::{canonical, positive, usage, Options};
use super::DEFAULT_CORPUS;
use crate::app::cli_check::parse_labels;
use crate::app::jar::verify_pinned_jar;
use crate::app::pcal_gen::{
    baseline_text, cause_of, first_difference, has_translation_block, oracle_text, parse_oracle,
    readme_text, regressions, summarize, wrote_module, Oracle, NO_ORACLE_MODULE, ORACLE_FILE,
    README_FILE, SAIDA_FILE, SAME,
};
use crate::app::pcal_oracle::{parse_manifest, Row};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::{CommandRunner, CorpusSource, FileHasher, Sandboxer};
use crate::domain::spec_case::{slug_of, SpecCase};
use crate::infra::fs_corpus::FsCorpus;
use crate::infra::fs_sandbox::FsSandboxer;
use crate::infra::program_runner::ProgramRunner;
use crate::infra::sha256::FsHasher;

pub(super) const PCAL_GEN_FLAGS: &[&str] = &[
    "corpus",
    "golden",
    "manifest",
    "jar",
    "java",
    "timeout-secs",
    "work",
    "baseline",
    "baseline-out",
];

const DEFAULT_GOLDEN: &str = "golden/pcal-gen";
const DEFAULT_MANIFEST: &str = "golden/pcal/pcal-manifest.tsv";
const DEFAULT_BASELINE: &str = "golden/pcal/gen-baseline.tsv";
const DEFAULT_WORK: &str = ".oracle-out/pcal-gen";
const DEFAULT_TIMEOUT_SECS: u64 = 120;

pub(super) fn pcal_gen(options: &Options) -> Result<()> {
    let corpus_root = canonical(&options.path_or("corpus", DEFAULT_CORPUS))?;
    let golden_root = options.path_or("golden", DEFAULT_GOLDEN);
    let manifest = parse_manifest(&read(&options.path_or("manifest", DEFAULT_MANIFEST))?)?;
    let (cases, missing) = cases_of(&manifest, &corpus_root)?;
    if let Some(jar) = options.get("jar") {
        if !missing.is_empty() {
            return Err(XtaskError::Corpus(format!(
                "o manifesto cita id sem spec no corpus: {}",
                missing.join(", ")
            )));
        }
        let jar = canonical(Path::new(jar))?;
        verify_pinned_jar(&FsHasher, &jar)?;
        write_golden(options, &jar, &golden_root, &cases)?;
    }
    compare(options, &golden_root, &cases, &missing, manifest.len())
}

/// Os casos na ordem do manifesto, mais os ids que o manifesto cita e o corpus não tem.
fn cases_of(
    manifest: &BTreeMap<String, Row>,
    corpus_root: &Path,
) -> Result<(Vec<SpecCase>, Vec<String>)> {
    let all = FsCorpus.discover_tla(corpus_root)?.cases;
    let by_id: BTreeMap<&str, &SpecCase> =
        all.iter().map(|case| (case.id.as_str(), case)).collect();
    let mut cases = Vec::new();
    let mut missing = Vec::new();
    for id in manifest.keys() {
        match by_id.get(id.as_str()) {
            Some(case) => cases.push((*case).clone()),
            None => missing.push(id.clone()),
        }
    }
    Ok((cases, missing))
}

/// Roda o jar em cada caso e grava o módulo reescrito, a saída e o `oraculo.txt`.
fn write_golden(
    options: &Options,
    jar: &Path,
    golden_root: &Path,
    cases: &[SpecCase],
) -> Result<()> {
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
    let runner = ProgramRunner::for_jar_main(
        options.get("java").unwrap_or("java"),
        jar,
        "pcal.trans",
        timeout,
    )?;
    let sandboxer = FsSandboxer::new(work);
    let mut with_module = 0;
    for (index, case) in cases.iter().enumerate() {
        let sandbox = sandboxer.stage(case, index as u32 + 1)?;
        let run = runner.run(&["-nocfg".to_string(), case.tla.clone()], &sandbox.dir)?;
        let output = run.stdout_text();
        let exit = run.status.exit_code().unwrap_or(-2);
        let rewritten = read(&sandbox.dir.join(&case.tla))?;
        let module = wrote_module(&output, &case.tla);
        if module && !has_translation_block(&rewritten) {
            return Err(XtaskError::Corpus(format!(
                "o jar escreveu {} mas o arquivo não tem o bloco de tradução",
                case.tla
            )));
        }
        let oracle = Oracle {
            exit,
            has_module: module,
            cause: if module {
                String::new()
            } else {
                cause_of(
                    &format!("{output}{}", String::from_utf8_lossy(&run.stderr)),
                    exit,
                )
            },
        };
        let dir = golden_root.join(slug_of(&case.id));
        write(&dir.join(SAIDA_FILE), &output)?;
        if module {
            write(&dir.join(&case.tla), &rewritten)?;
            with_module += 1;
        }
        write(&dir.join(ORACLE_FILE), &oracle_text(&oracle))?;
    }
    let sha256 = FsHasher.sha256_hex(jar)?;
    write(
        &golden_root.join(README_FILE),
        &readme_text(cases.len(), with_module, jar, &sha256),
    )?;
    println!(
        "Módulos gravados: {} specs ({with_module} com módulo, {} sem) em {}",
        cases.len(),
        cases.len() - with_module,
        golden_root.display()
    );
    Ok(())
}

/// O estado de cada spec: o módulo do port contra o do golden, e o piso.
fn compare(
    options: &Options,
    golden_root: &Path,
    cases: &[SpecCase],
    missing: &[String],
    total: usize,
) -> Result<()> {
    let mut status: BTreeMap<String, String> = BTreeMap::new();
    let mut differences: Vec<(String, String)> = Vec::new();
    let mut causes: Vec<String> = Vec::new();
    for id in missing {
        status.insert(id.clone(), "sem-arquivo".to_string());
    }
    for case in cases {
        let dir = golden_root.join(slug_of(&case.id));
        let oracle_path = dir.join(ORACLE_FILE);
        let oracle = parse_oracle(&read(&oracle_path)?).ok_or_else(|| {
            XtaskError::Corpus(format!("{} está incompleto", oracle_path.display()))
        })?;
        let expected_path = dir.join(&case.tla);
        if !oracle.has_module {
            if expected_path.exists() {
                return Err(XtaskError::Corpus(format!(
                    "{} existe mas o oráculo não escreveu módulo",
                    expected_path.display()
                )));
            }
            causes.push(format!("{}: {}", case.id, oracle.cause));
            status.insert(case.id.clone(), NO_ORACLE_MODULE.to_string());
            continue;
        }
        let expected = read(&expected_path)?;
        let text = read(&case.dir.join(&case.tla))?;
        let value = match tla_pcal::generate_module(&text) {
            Ok(actual) if actual == expected => SAME.to_string(),
            Ok(actual) => {
                differences.push((case.id.clone(), first_difference(&actual, &expected)));
                "difere".to_string()
            }
            Err(error) => format!("erro: {error}"),
        };
        status.insert(case.id.clone(), value);
    }
    let summary = report(&status, &causes, total);
    for (id, detail) in differences.iter().take(6) {
        println!("  {id}: {detail}");
    }
    gate(options, &status, summary.same)
}

/// A linha do número honesto, o motivo de cada spec fora do denominador e as classes.
fn report(
    status: &BTreeMap<String, String>,
    causes: &[String],
    total: usize,
) -> crate::app::pcal_gen::Summary {
    let summary = summarize(status, causes.len());
    println!(
        "PlusCal gen: {} de {} iguais ({total} specs, {} sem módulo do oráculo)",
        summary.same, summary.comparable, summary.oracle_skipped
    );
    if !causes.is_empty() {
        println!("  {NO_ORACLE_MODULE}: {}", causes.join("; "));
    }
    for (class, count) in &summary.classes {
        println!("  {count:3}  {class}");
    }
    summary
}

/// O piso: grava com `--baseline-out` e, sem ele, recusa regressão e queda abaixo do piso.
/// A existência de `difere` não muda o exit: quem manda é o piso, como em `pcal-port`.
fn gate(options: &Options, status: &BTreeMap<String, String>, same: usize) -> Result<()> {
    let baseline_path = options.path_or("baseline", DEFAULT_BASELINE);
    if let Some(out) = options.get("baseline-out") {
        write(Path::new(out), &baseline_text(status))?;
        println!("piso gravado em {out}");
        return Ok(());
    }
    let previous = parse_labels(&fs::read_to_string(&baseline_path).unwrap_or_default());
    let floor = previous.values().filter(|value| *value == SAME).count();
    let regressed = regressions(&previous, status);
    if !regressed.is_empty() {
        println!("Regressoes: {}", regressed.join(", "));
        return Err(XtaskError::Process(format!(
            "{} spec(s) que eram iguais deixaram de ser",
            regressed.len()
        )));
    }
    if same < floor {
        return Err(XtaskError::Process(format!(
            "{same} spec(s) iguais, abaixo do piso de {floor}"
        )));
    }
    Ok(())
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
