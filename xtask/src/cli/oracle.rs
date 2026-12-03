//! Os comandos `oracle-run` e `oracle-report`: rodar o jar pinado (TLC ou SANY) sobre o corpus e
//! relatar a rodada.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::options::{canonical, positive, usage, Options};
use super::{DEFAULT_CORPUS, DEFAULT_OUT};
use crate::app::build_report::ReportBuilder;
use crate::app::oracle_manifest::{from_records, render as render_manifest};
use crate::app::report_render::{render_accepted, render_summary, render_tsv};
use crate::app::run_oracle::{OracleRun, Progress, RunPlan, Summary};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::ArtifactStore;
use crate::domain::run::{RunSettings, Tool};
use crate::infra::disk::DfProbe;
use crate::infra::fs_corpus::FsCorpus;
use crate::infra::fs_sandbox::FsSandboxer;
use crate::infra::fs_store::FsStore;
use crate::infra::fs_text::FsText;
use crate::infra::process_runner::JavaRunner;
use crate::infra::sha256::{FsHasher, Sha256Text};

const DEFAULT_TIMEOUT_SECS: u64 = 30;
const DEFAULT_MIN_FREE_GIB: u64 = 8;
const GIB: u64 = 1024 * 1024 * 1024;

pub(super) const RUN_FLAGS: &[&str] = &[
    "tool",
    "jar",
    "corpus",
    "out",
    "run-id",
    "java",
    "timeout-secs",
    "workers",
    "fp",
    "seed",
    "lncheck",
    "call",
    "repeat",
    "filter",
    "limit",
    "min-free-gib",
];
/// Opções que só fazem sentido para o TLC; com `--tool sany` são recusadas.
const TLC_ONLY_FLAGS: &[&str] = &["workers", "fp", "seed", "lncheck", "call"];
/// Opções que a chamada exata do ASB não passa ao jar; com `--call asb` são recusadas.
const ORACLE_CALL_ONLY_FLAGS: &[&str] = &["workers", "fp", "seed", "lncheck"];
pub(super) const REPORT_FLAGS: &[&str] = &["run", "corpus", "out"];

pub(super) fn oracle_run(options: &Options) -> Result<()> {
    let tool = tool_of(options)?;
    let jar = canonical(Path::new(options.required("jar")?))?;
    let corpus_root = canonical(&options.path_or("corpus", DEFAULT_CORPUS))?;
    let run_id = match options.get("run-id") {
        Some(id) => id.to_string(),
        None => default_run_id()?,
    };
    let requested_root = options.path_or("out", DEFAULT_OUT).join(&run_id);
    if requested_root.exists() {
        return Err(usage(format!(
            "a rodada {} já existe; use outro --run-id",
            requested_root.display()
        )));
    }
    fs::create_dir_all(&requested_root)
        .map_err(|e| XtaskError::io(format!("criando {}", requested_root.display()), e))?;
    let run_root = canonical(&requested_root)?;

    let plan = RunPlan {
        corpus_root,
        settings: RunSettings {
            tool,
            jar,
            java: options.get("java").unwrap_or("java").to_string(),
            timeout: Duration::from_secs(positive(
                "timeout-secs",
                options.number("timeout-secs")?,
                DEFAULT_TIMEOUT_SECS,
            )?),
            workers: positive("workers", options.number("workers")?, 1)?,
            fp: options.number("fp")?.unwrap_or(0),
            seed: options.number("seed")?.unwrap_or(1),
            lncheck: options.get("lncheck").map(String::from),
            asb_call: asb_call_of(options)?,
        },
        repeat: positive("repeat", options.number("repeat")?, 1)?,
        min_free_bytes: options
            .number::<u64>("min-free-gib")?
            .unwrap_or(DEFAULT_MIN_FREE_GIB)
            .saturating_mul(GIB),
        disk_probe_path: run_root.clone(),
        filter: options.get("filter").map(String::from),
        limit: options.number("limit")?,
    };

    let (corpus, sandboxer, runner, store) = (
        FsCorpus,
        FsSandboxer::new(run_root.clone()),
        JavaRunner,
        FsStore::new(run_root),
    );
    let (hasher, disk) = (FsHasher, DfProbe);
    let oracle = OracleRun {
        corpus: &corpus,
        sandboxer: &sandboxer,
        runner: &runner,
        store: &store,
        hasher: &hasher,
        disk: &disk,
    };
    let summary = oracle.execute(&plan, &mut print_progress)?;
    let text = describe_run(&run_id, &plan, &summary);
    store.write_report("run-summary.txt", &text)?;
    println!("\n{text}");
    Ok(())
}

pub(super) fn oracle_report(options: &Options) -> Result<()> {
    let out_root = options.path_or("out", DEFAULT_OUT);
    let corpus_root = canonical(&options.path_or("corpus", DEFAULT_CORPUS))?;
    let run_root = match options.get("run") {
        Some(run) => PathBuf::from(run),
        None => latest_run(&out_root)?,
    };
    let store = FsStore::new(run_root);
    let report = ReportBuilder {
        store: &store,
        corpus: &FsCorpus,
        texts: &FsText,
    }
    .build(&corpus_root)?;
    store.write_report("manifest.tsv", &compact_manifest(&store)?)?;
    store.write_report("report.tsv", &render_tsv(&report))?;
    if report.tool == Tool::Sany {
        store.write_report("sany-accepted.txt", &render_accepted(&report))?;
    }
    let summary = render_summary(&report);
    store.write_report("report.txt", &summary)?;
    println!("{summary}");
    Ok(())
}

pub(super) fn compact_manifest(store: &FsStore) -> Result<String> {
    let records = store.load_all()?;
    Ok(render_manifest(&from_records(&records, &Sha256Text)?))
}

fn print_progress(event: Progress) {
    match event {
        Progress::JarVerified { sha256 } => println!("jar conferido: SHA-256 {sha256}"),
        Progress::Selected {
            selected,
            in_corpus,
            unpaired,
        } => {
            let note = if unpaired > 0 {
                format!(" ({unpaired} .cfg sem par .tla não entram)")
            } else {
                String::new()
            };
            println!("corpus: {selected} specs selecionadas de {in_corpus}{note}");
        }
        Progress::AttemptDone {
            index,
            total,
            id,
            attempt,
            status,
            elapsed_ms,
        } => {
            println!("[{index}/{total}] {id} tentativa {attempt}: {status} em {elapsed_ms} ms");
        }
    }
}

fn describe_run(run_id: &str, plan: &RunPlan, summary: &Summary) -> String {
    let settings = &plan.settings;
    let mut lines = vec![
        format!("Rodada: {run_id}"),
        format!("Ferramenta: {}", settings.tool.label()),
        format!("Corpus: {}", plan.corpus_root.display()),
        format!("Jar: {} (SHA-256 conferido)", settings.jar.display()),
        format!(
            "Prazo por execução: {}s | repetições: {}",
            settings.timeout.as_secs(),
            plan.repeat
        ),
    ];
    match settings.tool {
        Tool::Tlc => {
            if settings.asb_call {
                lines.push(
                    "TLC: chamada exata do ASB (só -config e a spec; fp e semente sorteados pelo jar)"
                        .to_string(),
                );
            } else {
                lines.push(format!(
                    "TLC: workers {} | fp {} | seed {} | lncheck {}",
                    settings.workers,
                    settings.fp,
                    settings.seed,
                    settings
                        .lncheck
                        .as_deref()
                        .unwrap_or("não passado (como no ASB)"),
                ));
            }
            lines.push(format!(
                "Specs selecionadas: {} | .cfg sem par .tla: {}",
                summary.selected, summary.unpaired
            ));
        }
        Tool::Sany => lines.push(format!("Specs selecionadas: {}", summary.selected)),
    }
    lines.push(format!(
        "Execuções: concluídas {} | estouraram o prazo {} | por sinal {}",
        summary.exited, summary.timed_out, summary.signaled
    ));
    lines.push(format!(
        "Specs com saída normalizada divergente entre repetições: {}",
        summary.nondeterministic.len()
    ));
    lines.extend(
        summary
            .nondeterministic
            .iter()
            .map(|id| format!("  - {id}")),
    );
    lines.join("\n")
}

/// `--tool` (padrão: tlc). As opções que só existem no TLC são recusadas com o SANY: ignorá-las
/// em silêncio faria a rodada parecer configurada de um jeito que ela não foi.
fn tool_of(options: &Options) -> Result<Tool> {
    let tool = match options.get("tool") {
        None => Tool::Tlc,
        Some(label) => Tool::parse(label)
            .ok_or_else(|| usage(format!("--tool desconhecida: {label} (use tlc ou sany)")))?,
    };
    if tool == Tool::Sany {
        if let Some(flag) = TLC_ONLY_FLAGS
            .iter()
            .find(|flag| options.get(flag).is_some())
        {
            return Err(usage(format!("--{flag} só vale para --tool tlc")));
        }
    }
    Ok(tool)
}

/// `--call` (padrão: oracle). Com `asb` o jar roda como o ASB o chama; as opções de determinismo
/// ficam recusadas em vez de ignoradas, pelo mesmo motivo do `--tool sany`.
fn asb_call_of(options: &Options) -> Result<bool> {
    match options.get("call") {
        None | Some("oracle") => Ok(false),
        Some("asb") => match ORACLE_CALL_ONLY_FLAGS
            .iter()
            .find(|flag| options.get(flag).is_some())
        {
            Some(flag) => Err(usage(format!(
                "--{flag} não vale com --call asb (o ASB não a passa ao jar)"
            ))),
            None => Ok(true),
        },
        Some(other) => Err(usage(format!(
            "--call desconhecida: {other} (use oracle ou asb)"
        ))),
    }
}

fn latest_run(out_root: &Path) -> Result<PathBuf> {
    let context = format!("listando {}", out_root.display());
    let mut runs = Vec::new();
    for entry in fs::read_dir(out_root).map_err(|e| XtaskError::io(context.clone(), e))? {
        let entry = entry.map_err(|e| XtaskError::io(context.clone(), e))?;
        if entry.file_name().to_string_lossy().starts_with("run-") && entry.path().is_dir() {
            runs.push(entry.path());
        }
    }
    runs.sort();
    runs.pop()
        .ok_or_else(|| usage(format!("nenhuma rodada run-* em {}", out_root.display())))
}

pub(super) fn default_run_id() -> Result<String> {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| usage("o relógio do sistema está antes de 1970"))?;
    Ok(format!("run-{}", elapsed.as_secs()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Options {
        Options::parse(args.iter().map(|a| a.to_string()), RUN_FLAGS).expect("parse")
    }

    #[test]
    fn each_command_only_accepts_its_own_options() {
        let rejected = Options::parse(["--jar", "a"].map(String::from).into_iter(), REPORT_FLAGS);
        assert!(rejected.is_err());
        assert!(Options::parse(["--run", "r"].map(String::from).into_iter(), REPORT_FLAGS).is_ok());
    }

    #[test]
    fn the_tool_defaults_to_tlc_and_only_accepts_the_known_ones() {
        assert_eq!(
            tool_of(&parse(&["--jar", "x.jar"])).expect("padrão"),
            Tool::Tlc
        );
        assert_eq!(
            tool_of(&parse(&["--tool", "sany"])).expect("sany"),
            Tool::Sany
        );
        let error = tool_of(&parse(&["--tool", "tlc2"])).expect_err("ferramenta desconhecida");
        assert_eq!(error.exit_code(), 2);
    }

    #[test]
    fn tlc_only_options_are_refused_with_sany_instead_of_being_ignored() {
        for flag in ["workers", "fp", "seed", "lncheck"] {
            let options = parse(&["--tool", "sany", &format!("--{flag}"), "1"]);
            let error = tool_of(&options).expect_err("opção só do TLC");
            assert!(error.to_string().contains(flag), "{error}");
        }
        let tlc = parse(&["--tool", "tlc", "--workers", "2"]);
        assert_eq!(tool_of(&tlc).expect("o TLC aceita"), Tool::Tlc);
        let call = parse(&["--tool", "sany", "--call", "asb"]);
        assert!(tool_of(&call).is_err(), "--call só vale para o TLC");
    }

    #[test]
    fn the_asb_call_refuses_the_determinism_options_instead_of_ignoring_them() {
        assert!(!asb_call_of(&parse(&[])).expect("padrão"));
        assert!(!asb_call_of(&parse(&["--call", "oracle", "--fp", "3"])).expect("oracle"));
        assert!(asb_call_of(&parse(&["--call", "asb"])).expect("asb"));
        for flag in ["workers", "fp", "seed", "lncheck"] {
            let options = parse(&["--call", "asb", &format!("--{flag}"), "1"]);
            let error = asb_call_of(&options).expect_err("opção que o ASB não passa");
            assert!(error.to_string().contains(flag), "{error}");
        }
        assert!(asb_call_of(&parse(&["--call", "outra"])).is_err());
    }
}
