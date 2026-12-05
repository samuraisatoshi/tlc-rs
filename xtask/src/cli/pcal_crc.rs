//! `pcal-crc`: as janelas do validador PlusCal contra as do jar pinado (card CD-TLARS-047).
//!
//! A janela é o que o `pcal.Validator` escreve na saída do SANY logo depois de
//! `Parsing file .../<spec>.tla`: `Labels added.`, `Warning: symbols were renamed.` e os avisos
//! `!! WARNING:` de divergência. A comparação é byte a byte, sem normalizar espaço.

use std::fs;
use std::path::Path;
use std::time::Duration;

use super::options::{canonical, positive, usage, Options};
use crate::app::jar::verify_pinned_jar;
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::{CommandRunner, CorpusSource, FileHasher, Sandboxer};
use crate::domain::spec_case::SpecCase;
use crate::infra::fs_corpus::FsCorpus;
use crate::infra::fs_sandbox::FsSandboxer;
use crate::infra::program_runner::ProgramRunner;
use crate::infra::sha256::FsHasher;

pub(super) const PCAL_CRC_FLAGS: &[&str] =
    &["corpus", "golden", "jar", "java", "timeout-secs", "work"];

const DEFAULT_CORPUS: &str = "benchmark/tlaplus-examples";
const DEFAULT_GOLDEN: &str = "golden/pcal-crc";
const DEFAULT_WORK: &str = ".oracle-out/pcal-crc";
const DEFAULT_TIMEOUT_SECS: u64 = 300;
const WINDOW_FILE: &str = "janela.txt";
const ORACLE_FILE: &str = "oraculo.txt";
const README_FILE: &str = "README.md";

/// As linhas que o validador pode escrever; a janela acaba na primeira que não for uma delas.
const VALIDATOR_PREFIXES: &[&str] = &[
    "Labels added.",
    "Warning: symbols were renamed.",
    "!! WARNING: ",
];

pub(super) fn pcal_crc(options: &Options) -> Result<()> {
    let corpus_root = canonical(&options.path_or("corpus", DEFAULT_CORPUS))?;
    let golden_root = options.path_or("golden", DEFAULT_GOLDEN);
    let cases = checksum_cases(&corpus_root)?;
    if let Some(jar) = options.get("jar") {
        let jar = canonical(Path::new(jar))?;
        verify_pinned_jar(&FsHasher, &jar)?;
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
            &jar,
            "tla2sany.SANY",
            timeout,
        )?;
        write_golden(&runner, &work, &golden_root, &cases, &jar)?;
    }
    compare(&golden_root, &cases)
}

/// Os casos com `chksum` na linha do bloco de tradução: o mesmo critério do validador.
fn checksum_cases(corpus_root: &Path) -> Result<Vec<SpecCase>> {
    let mut cases = Vec::new();
    for case in FsCorpus.discover_tla(corpus_root)?.cases {
        let text = fs::read_to_string(case.dir.join(&case.tla))
            .map_err(|e| XtaskError::io(format!("lendo {}", case.tla), e))?;
        if tla_pcal::validator::has_checksum(&text) {
            cases.push(case);
        }
    }
    Ok(cases)
}

/// O nome do módulo, que é também o nome da pasta do golden e o `%s` do aviso.
fn module_name(case: &SpecCase) -> String {
    case.tla.trim_end_matches(".tla").to_string()
}

/// Roda o jar em cada caso e grava a janela, o exit do jar e o README.md.
fn write_golden(
    runner: &ProgramRunner,
    work: &Path,
    golden_root: &Path,
    cases: &[SpecCase],
    jar: &Path,
) -> Result<()> {
    let sandboxer = FsSandboxer::new(work.to_path_buf());
    let mut with_warning = 0;
    let mut incomplete = 0;
    for (index, case) in cases.iter().enumerate() {
        let name = module_name(case);
        let sandbox = sandboxer.stage(case, index as u32 + 1)?;
        let run = runner.run(std::slice::from_ref(&case.tla), &sandbox.dir)?;
        let text = run.stdout_text();
        let window = window_of(&text, &name);
        let exit = run.status.exit_code();
        if exit != Some(0) && window.is_empty() {
            incomplete += 1;
        }
        if window.contains("!! WARNING: ") {
            with_warning += 1;
        }
        let dir = golden_root.join(&name);
        fs::create_dir_all(&dir)
            .map_err(|e| XtaskError::io(format!("criando {}", dir.display()), e))?;
        let path = dir.join(WINDOW_FILE);
        fs::write(&path, &window)
            .map_err(|e| XtaskError::io(format!("gravando {}", path.display()), e))?;
        let oracle = format!(
            "exit={}\ncause={}\n",
            exit.map(|code| code.to_string())
                .unwrap_or_else(|| "sinal".to_string()),
            if exit == Some(0) {
                String::new()
            } else {
                fatal_cause(&format!("{text}{}", String::from_utf8_lossy(&run.stderr)))
            }
        );
        let oracle_path = dir.join(ORACLE_FILE);
        fs::write(&oracle_path, oracle)
            .map_err(|e| XtaskError::io(format!("gravando {}", oracle_path.display()), e))?;
    }
    let sha256 = FsHasher.sha256_hex(jar)?;
    let readme = readme_text(cases.len(), with_warning, incomplete, jar, &sha256);
    fs::create_dir_all(golden_root)
        .map_err(|e| XtaskError::io(format!("criando {}", golden_root.display()), e))?;
    let path = golden_root.join(README_FILE);
    fs::write(&path, readme)
        .map_err(|e| XtaskError::io(format!("gravando {}", path.display()), e))?;
    println!(
        "janelas gravadas: {} specs ({with_warning} com aviso, {} sem aviso, {incomplete} sem janela do jar) em {}",
        cases.len(),
        cases.len() - with_warning - incomplete,
        golden_root.display()
    );
    Ok(())
}

/// A causa curta de uma execucao do jar que nao chegou ao validador.
fn fatal_cause(output: &str) -> String {
    if let Some(rest) = output.split("File does not exist: ").nth(1) {
        let path = rest.split_whitespace().next().unwrap_or("modulo");
        let module = path.rsplit('/').next().unwrap_or(path);
        format!("falta o modulo {module}")
    } else if output.contains("Fatal errors while parsing") {
        "o SANY nao parseou a spec (erro fatal)".to_string()
    } else if output.contains("AbortException") {
        "o SANY abortou antes do validador".to_string()
    } else {
        String::new()
    }
}

/// Builds `README.md` with the measured command, jar SHA-256, and spec breakdown.
fn readme_text(
    total: usize,
    with_warning: usize,
    incomplete: usize,
    jar: &Path,
    sha256: &str,
) -> String {
    format!(
        "# golden/pcal-crc\n\n\
         `pcal.Validator` writes these warning windows on the pinned jar.\n\n\
         Run `1` spec per temporary directory containing sibling `.tla` modules:\n\n\
         ```sh\n\
         java -cp <jar> tla2sany.SANY <spec>.tla\n\
         ```\n\n\
         Each window captures contiguous validator lines after `Parsing file .../<spec>.tla` \
         (`Labels added.`, `Warning: symbols were renamed.`, and `!! WARNING:`).\n\
         `cargo xtask pcal-crc` compares each window byte-for-byte without whitespace normalization.\n\n\
         Each spec folder stores `janela.txt` (validator window) and `oraculo.txt` (jar exit status and failure cause).\n\
         When the jar fails with an empty `janela.txt`, `pcal-crc` classifies the run as incomplete rather than parity.\n\n\
         jar: {}\n\nsha256: {sha256}\n\n\
         specs: {total} ({with_warning} with warning, {} without warning, {incomplete} without jar window)\n",
        jar.display(),
        total - with_warning - incomplete
    )
}

/// A janela do validador na saída do SANY (do jar ou do port).
fn window_of(output: &str, stem: &str) -> String {
    let lines: Vec<&str> = output.lines().collect();
    let marker = format!("/{stem}.tla");
    let Some(start) = lines
        .iter()
        .position(|line| line.starts_with("Parsing file ") && line.ends_with(&marker))
    else {
        return String::new();
    };
    let mut window = String::new();
    for line in lines.iter().skip(start + 1) {
        if VALIDATOR_PREFIXES
            .iter()
            .any(|prefix| line.starts_with(prefix))
        {
            window.push_str(line);
            window.push('\n');
        } else {
            break;
        }
    }
    window
}

/// Compara a janela do port com a do golden, byte a byte, e mostra a primeira linha diferente.
fn compare(golden_root: &Path, cases: &[SpecCase]) -> Result<()> {
    let mut same = 0;
    let mut with_warning = 0;
    let mut differences: Vec<(String, String)> = Vec::new();
    let mut skipped: Vec<(String, String)> = Vec::new();
    for case in cases {
        let name = module_name(case);
        let dir = golden_root.join(&name);
        let path = dir.join(WINDOW_FILE);
        let expected = fs::read_to_string(&path)
            .map_err(|e| XtaskError::io(format!("lendo {}", path.display()), e))?;
        if oracle_failed(&dir) && expected.is_empty() {
            skipped.push((name, oracle_cause(&dir)));
            continue;
        }
        let report =
            tla_sema::analysis::analyze_for_oracle_checking_pluscal(&case.dir.join(&case.tla));
        let actual = window_of(&report.stdout, &name);
        if expected.contains("!! WARNING: ") {
            with_warning += 1;
        }
        if actual == expected {
            same += 1;
        } else {
            differences.push((name, first_difference(&actual, &expected)));
        }
    }
    let comparable = cases.len() - skipped.len();
    println!(
        "PlusCal CRC: {same} de {comparable} janelas iguais ({with_warning} com aviso, {} sem)",
        comparable - with_warning
    );
    if !skipped.is_empty() {
        println!(
            "  {} sem janela do jar (execucao incompleta, nao conta como paridade):",
            skipped.len()
        );
        for (name, cause) in &skipped {
            println!("    {name}: {cause}");
        }
    }
    for (name, detail) in differences.iter().take(8) {
        println!("  {name}: {detail}");
    }
    if !differences.is_empty() {
        return Err(XtaskError::Process(format!(
            "{} janela(s) diferem do jar",
            differences.len()
        )));
    }
    Ok(())
}

/// O exit gravado na pasta do golden; None quando o jar foi morto por sinal.
fn oracle_exit(dir: &Path) -> Option<i32> {
    let text = fs::read_to_string(dir.join(ORACLE_FILE)).ok()?;
    let value = text.lines().find_map(|line| line.strip_prefix("exit="))?;
    value.trim().parse().ok()
}

/// O jar nao chegou ao validador: a execucao falhou e nao ha janela.
fn oracle_failed(dir: &Path) -> bool {
    oracle_exit(dir).map(|code| code != 0).unwrap_or(false)
}

/// A causa gravada quando o jar nao chega ao validador.
fn oracle_cause(dir: &Path) -> String {
    let text = fs::read_to_string(dir.join(ORACLE_FILE)).unwrap_or_default();
    text.lines()
        .find_map(|line| line.strip_prefix("cause="))
        .filter(|cause| !cause.is_empty())
        .unwrap_or("execucao incompleta do jar")
        .to_string()
}

/// A primeira linha em que as duas janelas divergem.
fn first_difference(actual: &str, expected: &str) -> String {
    let ours: Vec<&str> = actual.lines().collect();
    let theirs: Vec<&str> = expected.lines().collect();
    for index in 0..ours.len().max(theirs.len()) {
        let left = ours.get(index).copied().unwrap_or("<fim>");
        let right = theirs.get(index).copied().unwrap_or("<fim>");
        if left != right {
            return format!("linha {}: port {:?} / jar {:?}", index + 1, left, right);
        }
    }
    "sem diferença de linha (só o tamanho)".to_string()
}
