//! O comando `oracle-verify`: compara os resumos compactos sem abrir as saídas completas.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::options::{canonical, positive, usage, Options};
use super::oracle::{compact_manifest, default_run_id};
use super::{DEFAULT_CORPUS, DEFAULT_OUT};
use crate::app::oracle_manifest::{first_divergence, parse_manifest};
use crate::app::run_oracle::{OracleRun, RunPlan};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::ArtifactStore;
use crate::domain::run::{RunSettings, Tool};
use crate::infra::disk::DfProbe;
use crate::infra::fs_corpus::FsCorpus;
use crate::infra::fs_sandbox::FsSandboxer;
use crate::infra::fs_store::FsStore;
use crate::infra::process_runner::JavaRunner;
use crate::infra::sha256::FsHasher;

pub(super) const VERIFY_FLAGS: &[&str] = &[
    "manifest",
    "run",
    "jar",
    "corpus",
    "java",
    "timeout-secs",
    "filter",
    "limit",
    "min-free-gib",
];

const DEFAULT_TIMEOUT_SECS: u64 = 30;
const DEFAULT_MIN_FREE_GIB: u64 = 8;
const GIB: u64 = 1024 * 1024 * 1024;

pub(super) fn oracle_verify(options: &Options) -> Result<()> {
    let manifest = PathBuf::from(options.required("manifest")?);
    let actual = match (options.get("run"), options.get("jar")) {
        (Some(_), Some(_)) => {
            return Err(usage("use só uma das opções --run ou --jar"));
        }
        (Some(run), None) => read_run(Path::new(run))?,
        (None, Some(_)) => {
            let path = run_jar(options)?;
            read(&path)?
        }
        (None, None) => {
            return Err(usage(
                "oracle-verify precisa de --run <pasta> ou --jar <jar>",
            ));
        }
    };
    let expected = parse_manifest(&read(&manifest)?)?;
    let actual_rows = parse_manifest(&actual)?;
    if let Some(error) = first_divergence(&expected, &actual_rows) {
        return Err(XtaskError::Process(format!(
            "primeira divergência em {}: {}: esperado {}, obtido {}",
            error.id, error.field, error.expected, error.actual
        )));
    }
    println!(
        "oracle-verify: {} ids iguais em {}",
        expected.len(),
        manifest.display()
    );
    Ok(())
}

fn read_run(run: &Path) -> Result<String> {
    let manifest = run.join("manifest.tsv");
    if manifest.is_file() {
        read(&manifest)
    } else {
        compact_manifest(&FsStore::new(run.to_path_buf()))
    }
}

fn run_jar(options: &Options) -> Result<PathBuf> {
    let jar = canonical(Path::new(options.required("jar")?))?;
    let corpus_root = canonical(&options.path_or("corpus", DEFAULT_CORPUS))?;
    let run_root = PathBuf::from(DEFAULT_OUT).join(format!(
        "verify-{}-{}",
        default_run_id()?,
        std::process::id()
    ));
    if run_root.exists() {
        return Err(usage(format!(
            "a rodada {} já existe; tente novamente",
            run_root.display()
        )));
    }
    fs::create_dir_all(&run_root)
        .map_err(|e| XtaskError::io(format!("criando {}", run_root.display()), e))?;
    let run_root = canonical(&run_root)?;
    let plan = RunPlan {
        corpus_root,
        settings: RunSettings {
            tool: Tool::Tlc,
            jar,
            java: options.get("java").unwrap_or("java").to_string(),
            timeout: Duration::from_secs(positive(
                "timeout-secs",
                options.number("timeout-secs")?,
                DEFAULT_TIMEOUT_SECS,
            )?),
            workers: 1,
            fp: 0,
            seed: 1,
            lncheck: None,
            asb_call: false,
        },
        repeat: 1,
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
        FsStore::new(run_root.clone()),
    );
    let (hasher, disk) = (FsHasher, DfProbe);
    OracleRun {
        corpus: &corpus,
        sandboxer: &sandboxer,
        runner: &runner,
        store: &store,
        hasher: &hasher,
        disk: &disk,
    }
    .execute(&plan, &mut |_| {})?;
    let manifest = run_root.join("manifest.tsv");
    store.write_report("manifest.tsv", &compact_manifest(&store)?)?;
    println!("rodada gravada em {}", run_root.display());
    Ok(manifest)
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|e| XtaskError::io(format!("lendo {}", path.display()), e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_requires_exactly_one_source() {
        let none = Options::parse(
            ["--manifest", "m.tsv"].map(String::from).into_iter(),
            VERIFY_FLAGS,
        )
        .expect("opções");
        let error = oracle_verify(&none).expect_err("faltam --run e --jar");
        assert_eq!(error.exit_code(), 2);

        let both = Options::parse(
            ["--manifest", "m.tsv", "--run", "r", "--jar", "j"]
                .map(String::from)
                .into_iter(),
            VERIFY_FLAGS,
        )
        .expect("opções");
        assert_eq!(
            oracle_verify(&both)
                .expect_err("as duas fontes")
                .exit_code(),
            2
        );
    }
}
