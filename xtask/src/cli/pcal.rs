//! Os comandos `pcal-oracle` e `pcal-check`: a régua do front-end PlusCal (card CD-TLARS-010).
//! O primeiro roda o `pcal.trans` do jar pinado sobre cada spec com algoritmo e grava, por spec,
//! o AST (`-writeAST`) e a saída de rótulos (`-reportLabels`). O segundo compara uma implementação
//! com esse golden.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::Duration;

use super::options::{canonical, positive, usage, Options};
use super::{DEFAULT_CORPUS, DEFAULT_OUT};
use crate::app::cli_check::parse_labels;
use crate::app::jar::verify_pinned_jar;
use crate::app::pcal_oracle::{compare, describe, manifest, normalize_ast, parse_manifest, Row};
use crate::app::selection::select;
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::{CommandRunner, CorpusSource, Sandboxer, TextDigest};
use crate::domain::run::RunStatus;
use crate::domain::spec_case::{slug_of, SpecCase};
use crate::infra::fs_corpus::FsCorpus;
use crate::infra::fs_sandbox::FsSandboxer;
use crate::infra::program_runner::ProgramRunner;
use crate::infra::sha256::{FsHasher, Sha256Text};

pub(super) const PCAL_ORACLE_FLAGS: &[&str] = &[
    "jar",
    "java",
    "corpus",
    "out",
    "timeout-secs",
    "filter",
    "limit",
    "repeat",
];
pub(super) const PCAL_CHECK_FLAGS: &[&str] = &["golden", "actual"];

const MANIFEST_FILE: &str = "pcal-manifest.tsv";
const DEFAULT_TIMEOUT_SECS: u64 = 120;
const AST_FILE: &str = "AST.tla";

pub(super) fn pcal_oracle(options: &Options) -> Result<()> {
    let jar = canonical(Path::new(options.required("jar")?))?;
    verify_pinned_jar(&FsHasher, &jar)?;
    let java = options.get("java").unwrap_or("java");
    let timeout = Duration::from_secs(positive(
        "timeout-secs",
        options.number("timeout-secs")?,
        DEFAULT_TIMEOUT_SECS,
    )?);
    let repeat: u32 = positive("repeat", options.number("repeat")?, 1)?;
    let runner = ProgramRunner::for_jar_main(java, &jar, "pcal.trans", timeout)?;
    let corpus_root = canonical(&options.path_or("corpus", DEFAULT_CORPUS))?;
    let out = options.path_or("out", &format!("{DEFAULT_OUT}/pcal"));
    if out.exists() {
        return Err(usage(format!(
            "a pasta de trabalho {} já existe; apague-a ou use outra em --out",
            out.display()
        )));
    }
    fs::create_dir_all(&out)
        .map_err(|e| XtaskError::io(format!("criando {}", out.display()), e))?;
    let out = canonical(&out)?;
    let with_algorithm: Vec<SpecCase> = FsCorpus
        .discover_tla(&corpus_root)?
        .cases
        .into_iter()
        .filter(has_algorithm)
        .collect();
    let cases = select(
        with_algorithm,
        options.get("filter"),
        options.number("limit")?,
    );
    let sandboxer = FsSandboxer::new(out.clone());
    let mut first: BTreeMap<String, Row> = BTreeMap::new();
    let mut changed: Vec<String> = Vec::new();
    for case in &cases {
        let mut expected: Option<Row> = None;
        for attempt in 1..=repeat {
            let row = measure(&runner, &sandboxer, case, attempt, &out)?;
            match &expected {
                None => {
                    first.insert(case.id.clone(), row.clone());
                    expected = Some(row);
                }
                Some(before) if *before != row => changed.push(case.id.clone()),
                Some(_) => {}
            }
        }
    }
    let text = manifest(&first);
    let path = out.join(MANIFEST_FILE);
    fs::write(&path, &text)
        .map_err(|e| XtaskError::io(format!("gravando {}", path.display()), e))?;
    println!(
        "PlusCal: {} specs com algoritmo | {} rodada(s) | manifesto em {}",
        first.len(),
        repeat,
        path.display()
    );
    if !changed.is_empty() {
        println!("Instáveis entre rodadas: {}", changed.join(", "));
        return Err(XtaskError::Process(format!(
            "{} spec(s) mudaram entre rodadas: o golden não é determinístico",
            changed.len()
        )));
    }
    Ok(())
}

/// Uma medição: `-writeAST` num sandbox e `-reportLabels` em outro (o segundo reescreve o .tla).
fn measure(
    runner: &ProgramRunner,
    sandboxer: &FsSandboxer,
    case: &SpecCase,
    attempt: u32,
    out: &Path,
) -> Result<Row> {
    let ast_sandbox = sandboxer.stage(case, attempt * 2 - 1)?;
    runner.run(
        &["-writeAST".to_string(), case.tla.clone()],
        &ast_sandbox.dir,
    )?;
    let ast = fs::read_to_string(ast_sandbox.dir.join(AST_FILE)).unwrap_or_default();
    let labels_sandbox = sandboxer.stage(case, attempt * 2)?;
    let labels = runner.run(
        &[
            "-reportLabels".to_string(),
            "-nocfg".to_string(),
            case.tla.clone(),
        ],
        &labels_sandbox.dir,
    )?;
    let dump = out
        .join("dumps")
        .join(slug_of(&case.id))
        .join(format!("attempt-{attempt}"));
    let labels_text = String::from_utf8_lossy(&labels.stdout).into_owned();
    write(&dump.join(AST_FILE), &ast)?;
    write(&dump.join("labels.txt"), &labels_text)?;
    write(
        &dump.join("stderr.txt"),
        &String::from_utf8_lossy(&labels.stderr),
    )?;
    let exit = exit_of(&labels.status);
    write(&dump.join("exit.txt"), &format!("{exit}\n"))?;
    Ok(Row {
        ast_sha256: Sha256Text.sha256_hex_of_text(&normalize_ast(&ast)),
        labels_sha256: Sha256Text.sha256_hex_of_text(&labels_text),
        exit,
    })
}

fn exit_of(status: &RunStatus) -> i32 {
    match status {
        RunStatus::Exited(code) => *code,
        RunStatus::TimedOut => -1,
        RunStatus::Signaled => -2,
    }
}

fn has_algorithm(case: &SpecCase) -> bool {
    fs::read_to_string(case.dir.join(&case.tla))
        .map(|text| tla_sema::spec::has_pluscal_algorithm(&text))
        .unwrap_or(false)
}

pub(super) fn pcal_check(options: &Options) -> Result<()> {
    let golden = parse_manifest(&read(Path::new(options.required("golden")?))?)?;
    let actual = parse_manifest(&read(Path::new(options.required("actual")?))?)?;
    let report = compare(&golden, &actual);
    println!("{}", describe(&report));
    if !report.different.is_empty() || !report.missing.is_empty() || !report.extra.is_empty() {
        return Err(XtaskError::Process(format!(
            "a implementação difere do golden em {} spec(s)",
            report.different.len() + report.missing.len() + report.extra.len()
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

pub(super) const PCAL_PORT_FLAGS: &[&str] = &["corpus", "golden", "baseline", "baseline-out"];

pub(super) const PCAL_LABELS_FLAGS: &[&str] = &["corpus", "golden", "baseline", "baseline-out"];

pub(super) const PCAL_AST_RAW_FLAGS: &[&str] = &["corpus", "golden", "baseline", "baseline-out"];

/// O estado do port contra o golden, por spec: `same`, `difere`, `sem-arquivo` ou `erro: <classe>`.
fn port_status(text: &str, golden: &Row) -> String {
    match tla_pcal::parse::parse_algorithm(text) {
        Err(error) => format!("erro: {}", failure_class(&error)),
        Ok((ast, fair)) => {
            let fairness = if fair { "wf" } else { "" };
            let module = format!(
                "------ MODULE AST -------\nEXTENDS TLC\nfairness == \"{fairness}\"\n \nast == \n{}\n==========================\n",
                ast.dump()
            );
            let hash = Sha256Text.sha256_hex_of_text(&tla_pcal::normalize_ast(&module));
            if hash == golden.ast_sha256 {
                "same".to_string()
            } else {
                "difere".to_string()
            }
        }
    }
}

/// A classe de uma falha: a mensagem com o token esperado, sem o valor que muda de spec para spec.
fn failure_class(error: &str) -> String {
    let parts: Vec<&str> = error.split('`').collect();
    let class = match parts.as_slice() {
        [head, expected, ..] => format!("{}`{expected}`", head.trim()),
        _ => error.trim().to_string(),
    };
    if class.chars().count() > 70 {
        class.chars().take(70).collect()
    } else {
        class
    }
}

/// `pcal-port`: mede o port contra o golden de 93 ASTs e guarda o piso (`--write-baseline`).
pub(super) fn pcal_port(options: &Options) -> Result<()> {
    let corpus_root = canonical(&options.path_or("corpus", DEFAULT_CORPUS))?;
    let golden = parse_manifest(&read(
        &options.path_or("golden", "golden/pcal/pcal-manifest.tsv"),
    )?)?;
    let cases = FsCorpus.discover_tla(&corpus_root)?.cases;
    let by_id: BTreeMap<&str, &SpecCase> =
        cases.iter().map(|case| (case.id.as_str(), case)).collect();
    let mut status: BTreeMap<String, String> = BTreeMap::new();
    for id in golden.keys() {
        let Some(case) = by_id.get(id.as_str()) else {
            status.insert(id.clone(), "sem-arquivo".to_string());
            continue;
        };
        let text = fs::read_to_string(case.dir.join(&case.tla))
            .map_err(|e| XtaskError::io(format!("lendo {}", case.tla), e))?;
        let golden_row = &golden[id];
        if golden_row.ast_sha256 == Sha256Text.sha256_hex_of_text("") {
            status.insert(id.clone(), "oraculo-vazio".to_string());
            continue;
        }
        status.insert(id.clone(), port_status(&text, golden_row));
    }
    let same = status.values().filter(|value| *value == "same").count();
    let total = status.len();
    let oracle_skip = status
        .values()
        .filter(|value| value.starts_with("oraculo-"))
        .count();
    let comparable = total.saturating_sub(oracle_skip);
    let mut classes: BTreeMap<String, usize> = BTreeMap::new();
    for value in status
        .values()
        .filter(|value| *value != "same" && !value.starts_with("oraculo-"))
    {
        *classes.entry(value.clone()).or_default() += 1;
    }
    println!(
        "PlusCal port: {same} de {comparable} comparáveis ({oracle_skip} sem AST do oráculo de {total})"
    );
    let mut ordered: Vec<(&String, &usize)> = classes.iter().collect();
    ordered.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (class, count) in ordered.iter().take(8) {
        println!("  {count:3}  {class}");
    }
    let baseline_path = options.path_or("baseline", "golden/pcal/port-baseline.tsv");
    if let Some(out) = options.get("baseline-out") {
        let text: String = std::iter::once("id\tstatus\n".to_string())
            .chain(status.iter().map(|(id, value)| format!("{id}\t{value}\n")))
            .collect();
        write(Path::new(out), &text)?;
        println!("piso gravado em {out}");
        return Ok(());
    }
    let baseline_text = fs::read_to_string(&baseline_path).unwrap_or_default();
    let previous = parse_labels(&baseline_text);
    let mut regressions: Vec<String> = Vec::new();
    for (id, value) in &previous {
        if value == "same" && status.get(id).map(String::as_str) != Some("same") {
            regressions.push(id.clone());
        }
    }
    if !regressions.is_empty() {
        println!("Regressoes: {}", regressions.join(", "));
        return Err(XtaskError::Process(format!(
            "{} spec(s) que eram iguais deixaram de ser",
            regressions.len()
        )));
    }
    Ok(())
}

/// `pcal-labels`: o estado do relatório de rótulos contra o `labels_sha256` do manifesto.
fn labels_status(text: &str, case: &SpecCase, golden: &Row) -> String {
    match tla_pcal::report::report_labels(text, &case.tla) {
        Err(error) => format!("erro: {}", failure_class(&error)),
        Ok(report) => {
            let hash = Sha256Text.sha256_hex_of_text(&report);
            if hash == golden.labels_sha256 {
                "same".to_string()
            } else {
                "difere".to_string()
            }
        }
    }
}

/// `pcal-labels`: mede o relatório do port contra o golden e guarda o piso (`--baseline-out`).
pub(super) fn pcal_labels(options: &Options) -> Result<()> {
    let corpus_root = canonical(&options.path_or("corpus", DEFAULT_CORPUS))?;
    let golden = parse_manifest(&read(
        &options.path_or("golden", "golden/pcal/pcal-manifest.tsv"),
    )?)?;
    let cases = FsCorpus.discover_tla(&corpus_root)?.cases;
    let by_id: BTreeMap<&str, &SpecCase> =
        cases.iter().map(|case| (case.id.as_str(), case)).collect();
    let empty = Sha256Text.sha256_hex_of_text("");
    let mut status: BTreeMap<String, String> = BTreeMap::new();
    for (id, golden_row) in &golden {
        let Some(case) = by_id.get(id.as_str()) else {
            status.insert(id.clone(), "sem-arquivo".to_string());
            continue;
        };
        if golden_row.labels_sha256 == empty {
            status.insert(id.clone(), "oraculo-vazio".to_string());
            continue;
        }
        let text = fs::read_to_string(case.dir.join(&case.tla))
            .map_err(|e| XtaskError::io(format!("lendo {}", case.tla), e))?;
        status.insert(id.clone(), labels_status(&text, case, golden_row));
    }
    let same = status.values().filter(|value| *value == "same").count();
    let total = status.len();
    let oracle_skip = status
        .values()
        .filter(|value| value.starts_with("oraculo-"))
        .count();
    let comparable = total.saturating_sub(oracle_skip);
    println!("PlusCal labels: {same} de {comparable} iguais ({oracle_skip} sem saída do oráculo de {total})");
    let mut classes: BTreeMap<String, usize> = BTreeMap::new();
    for value in status
        .values()
        .filter(|value| *value != "same" && !value.starts_with("oraculo-"))
    {
        *classes.entry(value.clone()).or_default() += 1;
    }
    let mut ordered: Vec<(&String, &usize)> = classes.iter().collect();
    ordered.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (class, count) in ordered.iter().take(8) {
        println!("  {count:3}  {class}");
    }
    let baseline_path = options.path_or("baseline", "golden/pcal/labels-baseline.tsv");
    if let Some(out) = options.get("baseline-out") {
        let text: String = std::iter::once("id\tstatus\n".to_string())
            .chain(status.iter().map(|(id, value)| format!("{id}\t{value}\n")))
            .collect();
        write(Path::new(out), &text)?;
        println!("piso gravado em {out}");
        return Ok(());
    }
    let previous = parse_labels(&fs::read_to_string(&baseline_path).unwrap_or_default());
    let regressions: Vec<String> = previous
        .iter()
        .filter(|(id, value)| {
            value.as_str() == "same" && status.get(*id).map(String::as_str) != Some("same")
        })
        .map(|(id, _)| id.clone())
        .collect();
    if !regressions.is_empty() {
        println!("Regressoes: {}", regressions.join(", "));
        return Err(XtaskError::Process(format!(
            "{} spec(s) que eram iguais deixaram de ser",
            regressions.len()
        )));
    }
    Ok(())
}

/// A primeira linha em que o port e o golden divergem, para não mascarar a diferença.
fn first_difference(actual: &str, expected: &str) -> String {
    let ours: Vec<&str> = actual.split('\n').collect();
    let theirs: Vec<&str> = expected.split('\n').collect();
    for index in 0..ours.len().max(theirs.len()) {
        let left = ours.get(index).copied().unwrap_or("<fim>");
        let right = theirs.get(index).copied().unwrap_or("<fim>");
        if left != right {
            return format!("linha {}: port {:?} / golden {:?}", index + 1, left, right);
        }
    }
    "sem diferença de linha (só o tamanho)".to_string()
}

fn raw_status(text: &str, expected: &str) -> (String, Option<String>) {
    match tla_pcal::parse::parse_algorithm(text) {
        Err(error) => (format!("erro: {}", failure_class(&error)), None),
        Ok((ast, fair)) => {
            let fairness = if fair { "wf" } else { "" };
            let module = format!(
                "------ MODULE AST -------\nEXTENDS TLC\nfairness == \"{fairness}\"\n \nast == \n{}\n==========================\n",
                ast.dump()
            );
            if module == expected {
                ("same".to_string(), None)
            } else {
                (
                    "difere".to_string(),
                    Some(first_difference(&module, expected)),
                )
            }
        }
    }
}

/// pcal-ast-raw: compara o AST.tla do port com o do jar byte a byte, sem normalização.
pub(super) fn pcal_ast_raw(options: &Options) -> Result<()> {
    let corpus_root = canonical(&options.path_or("corpus", DEFAULT_CORPUS))?;
    let golden = parse_manifest(&read(
        &options.path_or("golden", "golden/pcal/pcal-manifest.tsv"),
    )?)?;
    let cases = FsCorpus.discover_tla(&corpus_root)?.cases;
    let by_id: BTreeMap<&str, &SpecCase> =
        cases.iter().map(|case| (case.id.as_str(), case)).collect();
    let empty = Sha256Text.sha256_hex_of_text("");
    let mut status: BTreeMap<String, String> = BTreeMap::new();
    let mut differences: Vec<(String, String)> = Vec::new();
    for (id, golden_row) in &golden {
        let Some(case) = by_id.get(id.as_str()) else {
            status.insert(id.clone(), "sem-arquivo".to_string());
            continue;
        };
        if golden_row.ast_sha256 == empty {
            status.insert(id.clone(), "oraculo-vazio".to_string());
            continue;
        }
        let expected_path = Path::new("golden/pcal")
            .join(slug_of(id))
            .join("attempt-1")
            .join(AST_FILE);
        let expected = fs::read_to_string(&expected_path)
            .map_err(|e| XtaskError::io(format!("lendo {}", expected_path.display()), e))?;
        let text = fs::read_to_string(case.dir.join(&case.tla))
            .map_err(|e| XtaskError::io(format!("lendo {}", case.tla), e))?;
        let (value, detail) = raw_status(&text, &expected);
        if let Some(detail) = detail {
            differences.push((id.clone(), detail));
        }
        status.insert(id.clone(), value);
    }
    let same = status.values().filter(|value| *value == "same").count();
    let total = status.len();
    let oracle_skip = status
        .values()
        .filter(|value| value.starts_with("oraculo-"))
        .count();
    let comparable = total.saturating_sub(oracle_skip);
    println!("PlusCal AST cru: {same} de {comparable} comparáveis ({oracle_skip} sem AST do oráculo de {total})");
    let mut classes: BTreeMap<String, usize> = BTreeMap::new();
    for value in status
        .values()
        .filter(|value| *value != "same" && !value.starts_with("oraculo-"))
    {
        *classes.entry(value.clone()).or_default() += 1;
    }
    let mut ordered: Vec<(&String, &usize)> = classes.iter().collect();
    ordered.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (class, count) in ordered.iter().take(8) {
        println!("  {count:3}  {class}");
    }
    for (id, detail) in differences.iter().take(6) {
        println!("  {id}: {detail}");
    }
    let baseline_path = options.path_or("baseline", "golden/pcal/ast-raw-baseline.tsv");
    if let Some(out) = options.get("baseline-out") {
        let text: String = std::iter::once("id\tstatus\n".to_string())
            .chain(status.iter().map(|(id, value)| format!("{id}\t{value}\n")))
            .collect();
        write(Path::new(out), &text)?;
        println!("piso gravado em {out}");
        return Ok(());
    }
    let previous = parse_labels(&fs::read_to_string(&baseline_path).unwrap_or_default());
    let regressions: Vec<String> = previous
        .iter()
        .filter(|(id, value)| {
            value.as_str() == "same" && status.get(*id).map(String::as_str) != Some("same")
        })
        .map(|(id, _)| id.clone())
        .collect();
    if !regressions.is_empty() {
        println!("Regressoes: {}", regressions.join(", "));
        return Err(XtaskError::Process(format!(
            "{} spec(s) que eram iguais deixaram de ser",
            regressions.len()
        )));
    }
    Ok(())
}
