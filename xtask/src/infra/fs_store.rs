//! Armazenamento dos artefatos de uma rodada em `<rodada>/results/<spec>/attempt-N/`.
//! Uma execução grava numa pasta nova e a saída bruta nunca é sobrescrita; só o arquivo
//! derivado `normalized.txt` pode ser regravado.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::ArtifactStore;
use crate::domain::run::{RawRun, RunRecord, RunStatus, Tool};
use crate::domain::spec_case::{slug_of, Pairing};

pub struct FsStore {
    root: PathBuf,
}

impl FsStore {
    pub fn new(root: PathBuf) -> Self {
        FsStore { root }
    }

    fn results_dir(&self) -> PathBuf {
        self.root.join("results")
    }

    fn attempt_dir(&self, record: &RunRecord) -> PathBuf {
        self.results_dir()
            .join(slug_of(&record.id))
            .join(format!("attempt-{}", record.attempt))
    }
}

impl ArtifactStore for FsStore {
    fn save(&self, record: &RunRecord, raw: &RawRun, normalized: &str) -> Result<()> {
        let dir = self.attempt_dir(record);
        if let Some(parent) = dir.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| XtaskError::io(format!("criando {}", parent.display()), e))?;
        }
        fs::create_dir(&dir)
            .map_err(|e| XtaskError::io(format!("criando {}", dir.display()), e))?;
        write(&dir.join("stdout.txt"), &raw.stdout)?;
        write(&dir.join("stderr.txt"), &raw.stderr)?;
        write(&dir.join("normalized.txt"), normalized.as_bytes())?;
        write(&dir.join("meta.txt"), meta_text(record).as_bytes())
    }

    fn load_all(&self) -> Result<Vec<RunRecord>> {
        let results = self.results_dir();
        if !results.is_dir() {
            return Err(XtaskError::Corpus(format!(
                "nenhum resultado em {}",
                results.display()
            )));
        }
        let mut records = Vec::new();
        for spec_dir in sorted_subdirs(&results)? {
            for attempt_dir in sorted_subdirs(&spec_dir)? {
                records.push(load_record(&attempt_dir)?);
            }
        }
        records.sort_by(|a, b| a.id.cmp(&b.id).then(a.attempt.cmp(&b.attempt)));
        Ok(records)
    }

    fn rewrite_normalized(&self, record: &RunRecord, normalized: &str) -> Result<()> {
        write(
            &self.attempt_dir(record).join("normalized.txt"),
            normalized.as_bytes(),
        )
    }

    fn write_report(&self, name: &str, content: &str) -> Result<()> {
        if name.contains('/') || name.contains(std::path::MAIN_SEPARATOR) || name.starts_with('.') {
            return Err(XtaskError::Usage(format!(
                "nome de relatório inválido: {name}"
            )));
        }
        write(&self.root.join(name), content.as_bytes())
    }
}

fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::write(path, bytes).map_err(|e| XtaskError::io(format!("gravando {}", path.display()), e))
}

fn sorted_subdirs(dir: &Path) -> Result<Vec<PathBuf>> {
    let context = format!("listando {}", dir.display());
    let mut dirs = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| XtaskError::io(context.clone(), e))? {
        let entry = entry.map_err(|e| XtaskError::io(context.clone(), e))?;
        if entry
            .file_type()
            .map_err(|e| XtaskError::io(context.clone(), e))?
            .is_dir()
        {
            dirs.push(entry.path());
        }
    }
    dirs.sort();
    Ok(dirs)
}

fn load_record(dir: &Path) -> Result<RunRecord> {
    let meta_path = dir.join("meta.txt");
    let meta = fs::read_to_string(&meta_path)
        .map_err(|e| XtaskError::io(format!("lendo {}", meta_path.display()), e))?;
    let read_text = |name: &str| -> Result<String> {
        let path = dir.join(name);
        let bytes =
            fs::read(&path).map_err(|e| XtaskError::io(format!("lendo {}", path.display()), e))?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    };
    parse_meta(&meta, read_text("stdout.txt")?, read_text("stderr.txt")?)
        .map_err(|why| XtaskError::Corpus(format!("{} inválido: {why}", meta_path.display())))
}

fn meta_text(record: &RunRecord) -> String {
    format!(
        "tool={}\nid={}\ndir={}\ntla={}\ncfg={}\npairing={}\nattempt={}\nstatus={}\nelapsed_ms={}\nsandbox_dir={}\n",
        record.tool.label(),
        record.id,
        record.dir,
        record.tla,
        record.cfg,
        record.pairing.label(),
        record.attempt,
        record.status.label(),
        record.elapsed_ms,
        record.sandbox_dir
    )
}

fn parse_meta(
    meta: &str,
    stdout: String,
    stderr: String,
) -> std::result::Result<RunRecord, String> {
    let fields: HashMap<&str, &str> = meta
        .lines()
        .filter_map(|line| line.split_once('='))
        .collect();
    let get = |key: &str| {
        fields
            .get(key)
            .copied()
            .ok_or_else(|| format!("falta o campo {key}"))
    };
    let pairing = get("pairing")?;
    let status = get("status")?;
    // Rodadas gravadas antes do SANY não têm o campo e eram todas do TLC.
    let tool = match fields.get("tool") {
        None => Tool::Tlc,
        Some(label) => Tool::parse(label).ok_or_else(|| format!("tool desconhecida: {label}"))?,
    };
    Ok(RunRecord {
        tool,
        id: get("id")?.to_string(),
        dir: get("dir")?.to_string(),
        tla: get("tla")?.to_string(),
        cfg: get("cfg")?.to_string(),
        pairing: Pairing::parse(pairing)
            .ok_or_else(|| format!("pairing desconhecido: {pairing}"))?,
        attempt: get("attempt")?
            .parse()
            .map_err(|_| "attempt inválido".to_string())?,
        status: RunStatus::parse(status).ok_or_else(|| format!("status desconhecido: {status}"))?,
        elapsed_ms: get("elapsed_ms")?
            .parse()
            .map_err(|_| "elapsed_ms inválido".to_string())?,
        sandbox_dir: get("sandbox_dir")?.to_string(),
        stdout,
        stderr,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::scratch_dir;
    use std::time::Duration;

    fn record(id: &str, attempt: u32, status: RunStatus) -> RunRecord {
        RunRecord {
            tool: Tool::Tlc,
            id: id.to_string(),
            dir: "/corpus/suite".to_string(),
            tla: "Foo.tla".to_string(),
            cfg: "Foo.cfg".to_string(),
            pairing: Pairing::Prefix,
            attempt,
            status,
            elapsed_ms: 1234,
            sandbox_dir: "/out/sandbox/x".to_string(),
            stdout: "saida".to_string(),
            stderr: String::new(),
        }
    }

    fn raw(status: RunStatus) -> RawRun {
        RawRun {
            status,
            stdout: b"saida".to_vec(),
            stderr: Vec::new(),
            elapsed: Duration::from_millis(1234),
        }
    }

    #[test]
    fn saved_runs_are_loaded_back_sorted() {
        let store = FsStore::new(scratch_dir("store"));
        store
            .save(
                &record("suite/B", 1, RunStatus::TimedOut),
                &raw(RunStatus::TimedOut),
                "n",
            )
            .expect("salvar");
        store
            .save(
                &record("suite/A", 2, RunStatus::Exited(0)),
                &raw(RunStatus::Exited(0)),
                "n",
            )
            .expect("salvar");
        store
            .save(
                &record("suite/A", 1, RunStatus::Exited(0)),
                &raw(RunStatus::Exited(0)),
                "n",
            )
            .expect("salvar");

        let loaded = store.load_all().expect("carregar");
        let keys: Vec<(String, u32)> = loaded.iter().map(|r| (r.id.clone(), r.attempt)).collect();
        assert_eq!(
            keys,
            [
                ("suite/A".to_string(), 1),
                ("suite/A".to_string(), 2),
                ("suite/B".to_string(), 1)
            ]
        );
        assert_eq!(loaded[2].status, RunStatus::TimedOut);
        assert_eq!(loaded[0].pairing, Pairing::Prefix);
        assert_eq!(loaded[0].elapsed_ms, 1234);
        assert_eq!(loaded[0].stdout, "saida");
    }

    #[test]
    fn saving_the_same_attempt_twice_is_refused() {
        let store = FsStore::new(scratch_dir("store-twice"));
        let rec = record("suite/A", 1, RunStatus::Exited(0));
        store
            .save(&rec, &raw(RunStatus::Exited(0)), "n")
            .expect("primeira vez");
        assert!(store.save(&rec, &raw(RunStatus::Exited(0)), "n").is_err());
    }

    #[test]
    fn rewriting_normalized_never_touches_the_raw_output() {
        let root = scratch_dir("store-rewrite");
        let store = FsStore::new(root.clone());
        let rec = record("suite/A", 1, RunStatus::Exited(0));
        store
            .save(&rec, &raw(RunStatus::Exited(0)), "antiga")
            .expect("salvar");
        store.rewrite_normalized(&rec, "nova").expect("regravar");
        let dir = root.join("results").join("suite__A").join("attempt-1");
        assert_eq!(
            fs::read_to_string(dir.join("normalized.txt")).expect("ler"),
            "nova"
        );
        assert_eq!(
            fs::read_to_string(dir.join("stdout.txt")).expect("ler"),
            "saida"
        );
    }

    #[test]
    fn rewriting_an_unsaved_attempt_is_an_error() {
        let store = FsStore::new(scratch_dir("store-rewrite-missing"));
        assert!(store
            .rewrite_normalized(&record("suite/A", 1, RunStatus::Exited(0)), "x")
            .is_err());
    }

    #[test]
    fn loading_without_results_is_an_error() {
        assert!(FsStore::new(scratch_dir("store-empty")).load_all().is_err());
    }

    #[test]
    fn report_names_cannot_escape_the_run_folder() {
        let store = FsStore::new(scratch_dir("store-report"));
        assert!(store.write_report("report.txt", "ok").is_ok());
        assert!(store.write_report("../evil.txt", "x").is_err());
        assert!(store.write_report(".hidden", "x").is_err());
    }

    #[test]
    fn corrupt_meta_is_rejected_with_the_reason() {
        let err = parse_meta("id=x\n", String::new(), String::new()).expect_err("deveria falhar");
        assert!(err.contains("falta o campo"));
    }

    #[test]
    fn the_tool_round_trips_and_legacy_records_default_to_tlc() {
        let mut sany = record("sany/A", 1, RunStatus::Exited(0));
        sany.tool = Tool::Sany;
        let parsed = parse_meta(&meta_text(&sany), String::new(), String::new()).expect("meta");
        assert_eq!(parsed.tool, Tool::Sany);

        let legacy =
            meta_text(&record("suite/A", 1, RunStatus::Exited(0))).replace("tool=tlc\n", "");
        let parsed = parse_meta(&legacy, String::new(), String::new()).expect("meta");
        assert_eq!(
            parsed.tool,
            Tool::Tlc,
            "rodadas gravadas antes do SANY eram todas do TLC"
        );

        let unknown = meta_text(&sany).replace("tool=sany", "tool=javac");
        assert!(parse_meta(&unknown, String::new(), String::new()).is_err());
    }
}
