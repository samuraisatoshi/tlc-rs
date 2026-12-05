//! O gravador do histórico (card CD-TLARS-020): enquanto a execução anda, copia cada linha da saída para `incoming/<execução>/` e, no fim, escreve o `meta.tsv`, renomeia a pasta para `runs/<hash>/<execução>/` e aplica a retenção.
//!
//! O protocolo, só com primitivas atômicas do sistema: (1) cria o arquivo de trava `incoming/<execução>.lock` (só se não existe) e toma a trava exclusiva dele; (2) só então cria a pasta `incoming/<execução>/`, de modo que uma pasta nunca aparece sem a trava já tomada; (3) grava `stdout.txt` e `stderr.txt`; (4) no fim, `meta.tsv` por último (escrito num nome temporário e renomeado), e a pasta é renomeada para o destino, que não existe. A trava é a do próprio arquivo e o sistema a solta se o processo morre.
//!
//! O que a cópia conta no limite de disco do card 019: cada linha, antes de gravá-la; a que passaria do limite não é gravada (e o resto da saída com ela), mas as linhas escritas fora da conta dos limites (a mensagem da parada, os totais, a linha de fim) e o `meta.tsv` sempre entram, para uma parada por disco terminar uma execução completa no histórico, só marcada como truncada.

use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tla_msg::limits::{self, LimitState};
use tla_msg::sink::{Stream, Tee};

use super::home::{create_private_dir, Home};
use super::id::new_id;
use super::job::job_hash;
use super::meta::Meta;
use super::retention::{self, Retention};
use super::runs::{lock_path, Saved};

/// O que se pede ao gravador: onde e quanto reter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub home: Home,
    pub retention: Retention,
}

/// O que o gravador sabe da execução quando ela começa.
#[derive(Debug, Clone)]
pub struct Request {
    /// A linha de comando como foi dada.
    pub args: Vec<String>,
    /// O nome do módulo principal, como foi dado.
    pub spec: String,
    /// As opções explícitas que entram no hash, com o texto que o usuário deu.
    pub hashed: Vec<(String, String)>,
    /// A versão do programa (entra no hash).
    pub release: String,
}

/// Como a execução terminou, para o `meta.tsv`.
#[derive(Debug, Clone, Copy)]
pub struct Finish {
    pub exit: i32,
    /// `verdict`, `refused`, `stopped` ou `defect`.
    pub outcome: &'static str,
    /// O limite que parou a execução, se foi um.
    pub limit: Option<&'static str>,
}

/// O gravador, compartilhado entre a thread da busca (que copia as linhas) e quem fecha a
/// execução (a mesma thread, ou a do relógio dos limites na parada rígida).
#[derive(Clone)]
pub struct Recorder {
    shared: Arc<Mutex<Inner>>,
}

struct Inner {
    home: Home,
    request: Request,
    retention: Retention,
    state: &'static LimitState,
    id: String,
    dir: PathBuf,
    lock: Option<File>,
    stdout: Option<BufWriter<File>>,
    stderr: Option<BufWriter<File>>,
    stdout_bytes: u64,
    stderr_bytes: u64,
    started: Instant,
    started_unix: i64,
    /// O primeiro erro de gravação: depois dele nada mais se grava.
    error: Option<String>,
    /// O limite de disco cortou a cópia.
    disk_stopped: bool,
    done: bool,
}

/// O que a execução guardada deixou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stored {
    pub saved: Saved,
    /// O que não deu certo e não impede o resto (a retenção que não apagou algo, a gravação que
    /// falhou no meio).
    pub warnings: Vec<String>,
}

pub(crate) fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

impl Recorder {
    /// Começa a gravar: cria a pasta gerenciada se falta, a trava e a pasta da execução, e liga o
    /// registro dos arquivos lidos. Um erro aqui (pasta que não abre) quer dizer que a execução não
    /// deve nem começar.
    pub fn begin(settings: &Settings, request: Request) -> Result<Recorder, String> {
        Recorder::begin_with(settings, request, limits::state())
    }

    pub fn begin_with(
        settings: &Settings,
        request: Request,
        state: &'static LimitState,
    ) -> Result<Recorder, String> {
        let home = settings.home.clone();
        let opened = |reason: String| {
            format!(
                "Error: cannot open the history in {}: {reason}",
                home.root().display()
            )
        };
        home.create().map_err(opened)?;
        let incoming = home.incoming_dir();
        let started_unix = unix_now();
        let (id, lock) = take_lock(&incoming, started_unix).map_err(opened)?;
        let dir = incoming.join(&id);
        create_private_dir(&dir).map_err(opened)?;
        let create = |name: &str| {
            File::create(dir.join(name))
                .map(BufWriter::new)
                .map_err(|e| opened(format!("cannot create {name}: {e}")))
        };
        let stdout = create("stdout.txt")?;
        let stderr = create("stderr.txt")?;
        tla_msg::reads::start();
        Ok(Recorder {
            shared: Arc::new(Mutex::new(Inner {
                home,
                request,
                retention: settings.retention,
                state,
                id,
                dir,
                lock: Some(lock),
                stdout: Some(stdout),
                stderr: Some(stderr),
                stdout_bytes: 0,
                stderr_bytes: 0,
                started: Instant::now(),
                started_unix,
                error: None,
                disk_stopped: false,
                done: false,
            })),
        })
    }

    /// A cópia a ligar no `sink` da thread que escreve a saída.
    pub fn tee(&self) -> Box<dyn Tee> {
        Box::new(RecorderTee(Arc::clone(&self.shared)))
    }

    pub fn id(&self) -> String {
        lock(&self.shared).id.clone()
    }

    pub fn run_dir(&self) -> PathBuf {
        lock(&self.shared).dir.clone()
    }

    /// Fecha a execução: grava o `meta.tsv`, move a pasta para `runs/` e aplica a retenção.
    pub fn finish(&self, finish: Finish) -> Result<Stored, String> {
        lock(&self.shared).finish(finish)
    }

    /// O fim da parada rígida (a thread do relógio, antes de encerrar o processo): grava as
    /// linhas que a parada vai escrever na saída e fecha a execução, sem esperar mais que um
    /// instante por quem esteja copiando uma linha.
    pub fn finish_hard(&self, lines: &[String], limit: &'static str) -> Result<Stored, String> {
        let deadline = Instant::now() + Duration::from_millis(300);
        let mut inner = loop {
            match self.shared.try_lock() {
                Ok(guard) => break guard,
                Err(std::sync::TryLockError::Poisoned(poisoned)) => break poisoned.into_inner(),
                Err(std::sync::TryLockError::WouldBlock) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(std::sync::TryLockError::WouldBlock) => {
                    return Err("the history is busy and was left incomplete".to_string());
                }
            }
        };
        for line in lines {
            inner.append(Stream::Out, line, true);
        }
        inner.finish(Finish {
            exit: crate::refusal::EXIT_LIMIT,
            outcome: "stopped",
            limit: Some(limit),
        })
    }

    /// Dá a uma gravação o erro que a cópia teria dado (para os testes do aviso).
    #[cfg(test)]
    pub(crate) fn inject_error(&self, reason: &str) {
        lock(&self.shared).error = Some(reason.to_string());
    }
}

fn lock(shared: &Arc<Mutex<Inner>>) -> MutexGuard<'_, Inner> {
    shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Cria o arquivo de trava de uma execução nova e toma a trava dele. O nome só é usado se o
/// arquivo não existia (a criação é atômica), então duas execuções nunca dividem um nome.
fn take_lock(incoming: &Path, started_unix: i64) -> Result<(String, File), String> {
    let mut taken = Vec::new();
    for _ in 0..1000 {
        let id = new_id(started_unix, std::process::id(), &|name| {
            taken.iter().any(|known: &String| known == name)
        });
        match File::create_new(lock_path(incoming, &id)) {
            Ok(file) => {
                file.try_lock()
                    .map_err(|e| format!("cannot lock {id}: {e}"))?;
                return Ok((id, file));
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => taken.push(id),
            Err(error) => return Err(format!("cannot create the lock file: {error}")),
        }
    }
    Err("cannot find a free name for the execution".to_string())
}

struct RecorderTee(Arc<Mutex<Inner>>);

impl Tee for RecorderTee {
    fn line(&mut self, stream: Stream, text: &str) {
        lock(&self.0).append(stream, text, limits::is_unmetered());
    }
}

impl Inner {
    /// Grava uma linha: fora da conta do disco se `unmetered`; senão, antes de gravar, pede ao
    /// contador do limite de disco, e a que passaria do limite (com tudo o que vem depois) não é
    /// gravada.
    fn append(&mut self, stream: Stream, text: &str, unmetered: bool) {
        if self.done || self.error.is_some() {
            return;
        }
        let bytes = text.len() as u64 + 1;
        if !unmetered {
            if self.disk_stopped {
                return;
            }
            if !self.state.admit_disk(bytes) {
                self.disk_stopped = true;
                return;
            }
        }
        let (writer, count, name) = match stream {
            Stream::Out => (&mut self.stdout, &mut self.stdout_bytes, "stdout.txt"),
            Stream::Err => (&mut self.stderr, &mut self.stderr_bytes, "stderr.txt"),
        };
        let Some(writer) = writer.as_mut() else {
            return;
        };
        match writer
            .write_all(text.as_bytes())
            .and_then(|()| writer.write_all(b"\n"))
        {
            Ok(()) => *count += bytes,
            Err(error) => self.error = Some(format!("cannot write {name}: {error}")),
        }
    }

    fn finish(&mut self, finish: Finish) -> Result<Stored, String> {
        if self.done {
            return Err("the history of this execution is already closed".to_string());
        }
        self.done = true;
        for (writer, name) in [
            (&mut self.stdout, "stdout.txt"),
            (&mut self.stderr, "stderr.txt"),
        ] {
            if let Some(mut writer) = writer.take() {
                if let Err(error) = writer.flush() {
                    self.error
                        .get_or_insert(format!("cannot write {name}: {error}"));
                }
            }
        }
        let reads = tla_msg::reads::take();
        let hash = job_hash(&reads, &self.request.hashed, &self.request.release);
        let hash_dir = self.home.runs_dir().join(&hash);
        create_private_dir(&hash_dir).map_err(|e| self.incomplete(e))?;
        let final_id = self.free_name_in(&hash_dir);
        let meta = self.meta(&hash, &final_id, finish);
        let _ = fs::remove_file(self.dir.join(crate::live::LIVE_FILE));
        let _ = fs::remove_file(self.dir.join(crate::live::CONTROL_FILE));
        let _ = fs::remove_file(self.dir.join("live.tsv.tmp"));
        self.write_meta(&meta)?;
        let destination = hash_dir.join(&final_id);
        fs::rename(&self.dir, &destination).map_err(|e| {
            self.incomplete(format!(
                "cannot move the run to {}: {e}",
                destination.display()
            ))
        })?;
        let lock_file = self.lock.take();
        drop(lock_file);
        let _ = fs::remove_file(lock_path(&self.home.incoming_dir(), &self.id));
        let mut warnings = Vec::new();
        if let Some(error) = &self.error {
            warnings.push(error.clone());
        }
        warnings.extend(retention::apply(
            &self.home,
            &self.retention,
            &destination,
            unix_now(),
        ));
        Ok(Stored {
            saved: Saved {
                hash,
                id: final_id,
                dir: destination,
                meta,
            },
            warnings,
        })
    }

    /// O nome da execução dentro da pasta do hash: o da pasta de `incoming/` se ainda está livre,
    /// senão o primeiro livre com sufixo (duas execuções do mesmo trabalho com o mesmo número de
    /// processo no mesmo segundo).
    fn free_name_in(&self, hash_dir: &Path) -> String {
        if !hash_dir.join(&self.id).exists() {
            return self.id.clone();
        }
        new_id(self.started_unix, std::process::id(), &|name| {
            hash_dir.join(name).exists()
        })
    }

    fn meta(&self, hash: &str, id: &str, finish: Finish) -> Meta {
        let mut meta = Meta::new();
        meta.set("tool", &self.request.release);
        meta.set("hash", hash);
        meta.set("run", id);
        meta.set("started", &tla_msg::clock::format_civil(self.started_unix));
        meta.set(
            "finished",
            &tla_msg::clock::format_civil(unix_now().max(self.started_unix)),
        );
        meta.set(
            "duration_ms",
            &self.started.elapsed().as_millis().to_string(),
        );
        meta.set("exit", &finish.exit.to_string());
        meta.set("outcome", finish.outcome);
        meta.set("limit", finish.limit.unwrap_or("-"));
        meta.set("spec", &self.request.spec);
        meta.set("args", &self.request.args.join(" "));
        let hashed: Vec<String> = self
            .request
            .hashed
            .iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect();
        meta.set("hashed_options", &hashed.join(" "));
        meta.set("stdout_bytes", &self.stdout_bytes.to_string());
        meta.set("stderr_bytes", &self.stderr_bytes.to_string());
        meta.set(
            "bytes",
            &(self.stdout_bytes + self.stderr_bytes).to_string(),
        );
        let history = match (&self.error, self.disk_stopped) {
            (Some(error), _) => format!("error: {error}"),
            (None, true) => "truncated: disk limit".to_string(),
            (None, false) => "complete".to_string(),
        };
        meta.set("history", &history);
        meta
    }

    /// Escreve o `meta.tsv` por último: num nome temporário e renomeado, para ninguém o ver pela
    /// metade.
    fn write_meta(&mut self, meta: &Meta) -> Result<(), String> {
        let temporary = self.dir.join("meta.tsv.tmp");
        fs::write(&temporary, meta.render())
            .and_then(|()| fs::rename(&temporary, self.dir.join("meta.tsv")))
            .map_err(|e| self.incomplete(format!("cannot write meta.tsv: {e}")))
    }

    fn incomplete(&self, reason: String) -> String {
        format!(
            "{reason}; the run was left in {} as incomplete",
            self.dir.display()
        )
    }
}

#[cfg(test)]
mod tests;
