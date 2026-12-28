//! O comando `robust-check`: muta as specs do corpus de forma determinística, roda o jar pinado e
//! o binário novo sobre cada mutação, cada um no seu sandbox, e compara o código de saída e a
//! primeira linha de erro/util (card CD-TLARS-062). O pânico do port é classe própria e falha a
//! régua sempre; o piso é `golden/robust-baseline.tsv` e recusa regressão dos casos `same`.

use std::fs;
use std::path::Path;
use std::time::Duration;

use super::options::{canonical, positive, usage, Options};
use super::{DEFAULT_CORPUS, DEFAULT_OUT};
use crate::app::jar::verify_pinned_jar;
use crate::app::robust_check::{CaseKind, RobustCase, RobustChecker};
use crate::app::selection::select;
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::{CorpusSource, FileHasher};
use crate::domain::robust::{
    baseline_hashes, describe, mutations_selected, parse_baseline, regressions, RobustClass,
    RobustReport, SEED,
};
use crate::infra::fs_corpus::FsCorpus;
use crate::infra::fs_mutants::materialize;
use crate::infra::fs_sandbox::FsSandboxer;
use crate::infra::program_runner::ProgramRunner;
use crate::infra::sha256::FsHasher;

pub(super) const ROBUST_CHECK_FLAGS: &[&str] = &[
    "jar",
    "java",
    "binary",
    "corpus",
    "baseline",
    "baseline-out",
    "work",
    "timeout-secs",
    "specs",
    "concurrent-specs",
    "mutations",
    "filter",
];

const DEFAULT_BASELINE: &str = "golden/robust-baseline.tsv";
/// Prazo curto: a mutação que quebra o parsing morre em segundos, e a que sobrevive precisa caber
/// na rodada inteira.
const DEFAULT_TIMEOUT_SECS: u64 = 20;
/// Specs de origem por rodada: com as 25 receitas, 12 specs dão os 300 casos do primeiro lote
/// (~2 min nesta máquina).
const DEFAULT_SPECS: usize = 12;
/// Specs do corpus que também rodam com `-workers 4`, comparando veredito e totais.
const DEFAULT_CONCURRENT_SPECS: usize = 3;
/// Os workers da família concorrente.
const CONCURRENT_WORKERS: u32 = 4;

pub(super) fn robust_check(options: &Options) -> Result<()> {
    let jar = canonical(Path::new(options.required("jar")?))?;
    let jar_sha256 = verify_pinned_jar(&FsHasher, &jar)?;
    let binary = canonical(Path::new(options.required("binary")?))?;
    let binary_sha256 = FsHasher.sha256_hex(&binary)?;
    let java = options.get("java").unwrap_or("java");
    let deadline = Duration::from_secs(positive(
        "timeout-secs",
        options.number("timeout-secs")?,
        DEFAULT_TIMEOUT_SECS,
    )?);
    let specs = positive("specs", options.number::<usize>("specs")?, DEFAULT_SPECS)?;
    let concurrent = options
        .number::<usize>("concurrent-specs")?
        .unwrap_or(DEFAULT_CONCURRENT_SPECS);
    if options.get("baseline-out").is_some() && options.get("filter").is_some() {
        return Err(usage(
            "--filter recorta a rodada; o piso gravado com --baseline-out é o corpus escolhido inteiro",
        ));
    }
    let work = options.path_or("work", &format!("{DEFAULT_OUT}/robust-check"));
    if work.exists() {
        return Err(usage(format!(
            "a pasta de trabalho {} já existe; apague-a ou use outra em --work",
            work.display()
        )));
    }
    fs::create_dir_all(&work)
        .map_err(|e| XtaskError::io(format!("criando {}", work.display()), e))?;
    let work = canonical(&work)?;
    let corpus_root = canonical(&options.path_or("corpus", DEFAULT_CORPUS))?;
    // `--mutations pcal-` roda só a família do bloco `--algorithm`; sem a opção, todas.
    let only: Option<Vec<String>> = options.get("mutations").map(|text| {
        text.split(',')
            .filter(|part| !part.is_empty())
            .map(str::to_string)
            .collect()
    });
    let corpus = FsCorpus.discover(&corpus_root)?;
    let selected = select(corpus.cases, options.get("filter"), None);
    let mut cases = Vec::new();
    // As receitas que produziram alguma mutação: as de PlusCal não valem num módulo sem algoritmo.
    let mut used = std::collections::BTreeSet::new();
    for case in selected.iter().take(specs) {
        let tla = read(&case.dir.join(&case.tla))?;
        let cfg = read(&case.dir.join(&case.cfg))?;
        for mutant in mutations_selected(case, &tla, &cfg, only.as_deref()) {
            let dir = materialize(&work.join("mutants"), &mutant)?;
            used.insert(mutant.kind);
            cases.push(RobustCase {
                id: mutant.id.clone(),
                case: mutant.spec_case(dir, case.pairing),
                kind: CaseKind::Mutation,
            });
        }
    }
    // A família concorrente roda a spec original (sem mutação) com mais de um worker: o que se
    // compara é o veredito e os totais, nunca o banner nem o traço.
    for case in selected.iter().take(concurrent.min(specs)) {
        cases.push(RobustCase {
            id: format!("{}#workers-{CONCURRENT_WORKERS}", case.id),
            case: case.clone(),
            kind: CaseKind::Concurrent {
                workers: CONCURRENT_WORKERS,
            },
        });
    }
    if cases.is_empty() {
        return Err(XtaskError::Corpus(format!(
            "nenhum caso: --filter não achou spec com .cfg em {}",
            corpus_root.display()
        )));
    }
    println!(
        "Robustez: {} specs de origem em {}; {} mutações ({} receitas, semente {SEED}) + {} casos com -workers {CONCURRENT_WORKERS}",
        selected.len().min(specs),
        corpus_root.display(),
        cases.len() - concurrent.min(specs).min(selected.len()),
        used.len(),
        concurrent.min(specs).min(selected.len())
    );
    let sandboxer = FsSandboxer::new(work);
    let jar_runner = ProgramRunner::for_jar(java, &jar, deadline)?;
    let binary_runner = ProgramRunner::for_classic_binary(&binary, deadline)?;
    let checker = RobustChecker {
        sandboxer: &sandboxer,
        jar: &jar_runner,
        binary: &binary_runner,
    };
    let verbose = std::env::var_os("TLARS_PROGRESS").is_some();
    let mut progress = |id: &str| {
        if verbose {
            eprintln!("{id}");
        }
    };
    let (report, classes) = checker.check(&cases, &mut progress)?;
    println!("{}", describe(&report));
    // O critério duro: um pânico do port nunca é aceito, nem é gravado no piso. Cada um vira card.
    if !report.panic.is_empty() {
        return Err(XtaskError::Process(format!(
            "o port entrou em pânico em {} caso(s); cada um vira card (veja as linhas P acima)",
            report.panic.len()
        )));
    }
    write_or_compare_baseline(
        options,
        &report,
        &classes,
        deadline.as_secs(),
        &binary_sha256,
        &jar_sha256,
    )
}

/// Grava o piso com `--baseline-out`; sem ele, confere o piso e recusa regressão dos casos `same`.
fn write_or_compare_baseline(
    options: &Options,
    report: &RobustReport,
    classes: &[(String, RobustClass)],
    deadline_secs: u64,
    binary_sha256: &str,
    jar_sha256: &str,
) -> Result<()> {
    if let Some(out) = options.get("baseline-out") {
        write(
            Path::new(out),
            &report.baseline_text(classes, deadline_secs, binary_sha256, jar_sha256),
        )?;
        println!(
            "piso gravado em {out} ({} mutações, prazo {deadline_secs} s, semente {SEED}, binário {binary_sha256})",
            classes.len()
        );
        return Ok(());
    }
    let path = options.path_or("baseline", DEFAULT_BASELINE);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            println!(
                "sem piso em {}: grave um com --baseline-out (nenhuma regressão conferida)",
                path.display()
            );
            return Ok(());
        }
        Err(error) => {
            return Err(XtaskError::io(format!("lendo {}", path.display()), error));
        }
    };
    if text.is_empty() {
        println!(
            "sem piso em {}: grave um com --baseline-out (nenhuma regressão conferida)",
            path.display()
        );
        return Ok(());
    }
    let (previous_deadline, floor) = parse_baseline(&text);
    let (floor_binary, floor_jar) = baseline_hashes(&text);
    // O piso de outro binário não serve de régua: as linhas podem ter mudado por código, não por
    // defeito. Avisa e não trata como regressão (CD-TLARS-072).
    let other_binary = floor_binary
        .as_deref()
        .is_some_and(|hash| hash != binary_sha256);
    if other_binary {
        println!(
            "Aviso: o piso foi medido com outro binário ({} contra {binary_sha256}); \
             esta rodada não confere regressão",
            floor_binary.as_deref().unwrap_or("?")
        );
        if floor_jar.as_deref() != Some(jar_sha256) {
            println!(
                "Aviso: o piso foi medido com outro jar ({} contra {jar_sha256})",
                floor_jar.as_deref().unwrap_or("?")
            );
        }
        return Ok(());
    }
    if previous_deadline != Some(deadline_secs) {
        println!(
            "Aviso: o piso foi medido com outro prazo ({previous_deadline:?} contra {deadline_secs} s);\
             um timeout desta rodada pode não ser regressão."
        );
    }
    let regressed = regressions(classes, &floor);
    if !regressed.is_empty() {
        for line in &regressed {
            println!("Regressao: {line}");
        }
        return Err(XtaskError::Process(format!(
            "{} mutação(ões) que eram iguais deixaram de ser",
            regressed.len()
        )));
    }
    println!(
        "piso {} conferido: {} mutações medidas, nenhuma regressão (diferenças {} fora do piso)",
        path.display(),
        classes.len(),
        report.different.len()
    );
    Ok(())
}

fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| XtaskError::io(format!("lendo {}", path.display()), e))
}

fn write(path: &Path, text: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| XtaskError::io(format!("criando {}", parent.display()), e))?;
    }
    fs::write(path, text).map_err(|e| XtaskError::io(format!("gravando {}", path.display()), e))
}

#[cfg(test)]
mod tests;
