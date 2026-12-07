//! O ponto de checagem do `-checkpoint` e a retomada do `-recover`: o que a busca guarda (as
//! impressões digitais vistas, o traço e a fila) e como ela volta ao mesmo lugar.
//!
//! O jar grava três estruturas em arquivos binários de Java dentro do diretório de metadados; aqui
//! o formato é deste programa (texto, um registro por linha) e o arquivo tem o mesmo nome do
//! primeiro que o jar lê, para a mensagem de diretório ausente citar o mesmo caminho.
//!
//! Derivado de `tlc2/TLC.java` (`handleParameters`, `process`), `tlc2/tool/ModelChecker.java`
//! (`checkpoint`, `recover`, `cleanup`), `tlc2/tool/TLCTrace.java` e `util/FileUtil.java`
//! (`makeMetaDir`) do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use tla_msg::clock;

use crate::store::{TraceLog, TraceRecord};

/// O arquivo do ponto: `UniqueString.internTbl.recover` é a primeira leitura da retomada, e a
/// mensagem de diretório ausente cita `<diretório>/vars.chkpt`.
pub const FILE: &str = "vars.chkpt";
/// A primeira linha do arquivo: o que distingue um ponto deste programa de outro qualquer.
const HEADER: &str = "tlc-rs-checkpoint 1";
/// O nome da pasta de metadados quando a linha não dá `-metadir` (`TLCGlobals.metaRoot`).
const META_ROOT: &str = "states";

/// O ponto de checagem: o conjunto de impressões digitais, o traço e as posições da fila.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Checkpoint {
    pub fingerprints: Vec<u64>,
    pub records: Vec<TraceRecord>,
    pub queue: Vec<usize>,
}

impl Checkpoint {
    /// O texto do arquivo: o cabeçalho e os três blocos, contados antes de cada um.
    pub fn render(&self) -> String {
        let mut text = String::new();
        let _ = writeln!(text, "{HEADER}");
        let _ = writeln!(text, "fingerprints {}", self.fingerprints.len());
        for fingerprint in &self.fingerprints {
            let _ = writeln!(text, "{fingerprint:016x}");
        }
        let _ = writeln!(text, "records {}", self.records.len());
        for record in &self.records {
            let parent = match record.predecessor {
                Some(parent) => parent.to_string(),
                None => "-".to_string(),
            };
            let _ = writeln!(
                text,
                "{:016x} {parent} {}",
                record.fingerprint, record.level
            );
        }
        let _ = writeln!(text, "queue {}", self.queue.len());
        for location in &self.queue {
            let _ = writeln!(text, "{location}");
        }
        text
    }

    /// Lê o texto do arquivo. `None` é um arquivo que não é um ponto deste programa.
    pub fn parse(text: &str) -> Option<Checkpoint> {
        let mut lines = text.lines();
        if lines.next() != Some(HEADER) {
            return None;
        }
        let fingerprints = parse_block(&mut lines, "fingerprints", |line| {
            u64::from_str_radix(line, 16).ok()
        })?;
        let records = parse_block(&mut lines, "records", |line| {
            let mut columns = line.split(' ');
            let fingerprint = u64::from_str_radix(columns.next()?, 16).ok()?;
            let predecessor = match columns.next()? {
                "-" => None,
                parent => Some(parent.parse::<usize>().ok()?),
            };
            let level = columns.next()?.parse::<u32>().ok()?;
            columns.next().is_none().then_some(TraceRecord {
                fingerprint,
                predecessor,
                level,
            })
        })?;
        let queue = parse_block(&mut lines, "queue", |line| line.parse::<usize>().ok())?;
        Some(Checkpoint {
            fingerprints,
            records,
            queue,
        })
    }

    /// Grava o ponto no diretório, criando-o (o jar o cria em `makeMetaDir`).
    pub fn write(&self, dir: &Path) -> Result<(), String> {
        static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        std::fs::create_dir_all(dir)
            .map_err(|error| format!("could not create {}: {error}", dir.display()))?;
        let path = dir.join(FILE);
        let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let tmp = dir.join(format!("{FILE}.{}.{seq}.tmp", std::process::id()));
        std::fs::write(&tmp, self.render())
            .and_then(|()| std::fs::rename(&tmp, &path))
            .map_err(|error| {
                let _ = std::fs::remove_file(&tmp);
                format!("could not write {}: {error}", path.display())
            })
    }
}

/// Lê `"<rótulo> <n>"` e depois `n` linhas, cada uma lida por `read`.
fn parse_block<T>(
    lines: &mut std::str::Lines<'_>,
    label: &str,
    read: impl Fn(&str) -> Option<T>,
) -> Option<Vec<T>> {
    let header = lines.next()?;
    let count: usize = header.strip_prefix(label)?.trim().parse().ok()?;
    let mut items = Vec::with_capacity(count);
    for _ in 0..count {
        items.push(read(lines.next()?)?);
    }
    Some(items)
}

/// O diretório do ponto de checagem (`makeMetaDir`): o `-metadir` ou `<pasta da spec>/states`, e o
/// carimbo do relógio no formato `yy-MM-dd-HH-mm-ss`.
pub fn metadir(spec_dir: &Path, meta: Option<&str>) -> PathBuf {
    let base = match meta {
        Some(dir) => PathBuf::from(format!("{dir}{}", std::path::MAIN_SEPARATOR)),
        None => spec_dir.join(META_ROOT),
    };
    base.join(stamp())
}

/// A pasta da spec como o jar a enxerga (`TLC.java:935-943`): só um caminho absoluto tem pasta; um
/// caminho relativo (`sub/Ok.tla`) deixa o metadir na pasta de trabalho.
pub fn spec_dir(main_file: &Path) -> PathBuf {
    match main_file.is_absolute() {
        true => main_file
            .parent()
            .unwrap_or_else(|| Path::new(""))
            .to_path_buf(),
        false => PathBuf::new(),
    }
}

/// Prepara o metadir da execução, como `TLC.handleParameters`: com `-recover` o diretório é o dado
/// (e não se cria nem se confere nada); com `-cleanup` a pasta `states` relativa é apagada antes;
/// senão o diretório do carimbo é criado. Um diretório que já existe é a exceção do jar.
pub fn prepare(
    main_file: &Path,
    meta: Option<&str>,
    recover: Option<&str>,
    cleanup: bool,
) -> Result<PathBuf, String> {
    if let Some(from) = recover {
        return Ok(PathBuf::from(from_chkpt(from)));
    }
    // `TLC.java:949-952`: a limpeza é da `TLCGlobals.metaRoot` relativa, não do `-metadir`.
    if cleanup {
        let _ = std::fs::remove_dir_all(Path::new(META_ROOT));
    }
    let dir = metadir(&spec_dir(main_file), meta);
    if let Some(parent) = dir.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|_| {
            let absolute = absolute_path(&dir);
            assert_exception(&format!(
                "TLC could not make a directory {absolute} for the disk files it needs to write."
            ))
        })?;
    }
    match std::fs::create_dir(&dir) {
        Ok(()) => return Ok(dir),
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(_) => {
            let absolute = absolute_path(&dir);
            return Err(assert_exception(&format!(
                "TLC could not make a directory {absolute} for the disk files it needs to write."
            )));
        }
    }
    let base_text = dir.display().to_string();
    let pid = std::process::id();
    for seq in 0..4096u32 {
        let candidate = if seq == 0 {
            PathBuf::from(format!("{base_text}-{pid}"))
        } else {
            PathBuf::from(format!("{base_text}-{pid}-{seq}"))
        };
        match std::fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => break,
        }
    }
    let absolute = absolute_path(&dir);
    Err(assert_exception(&format!(
        "TLC could not make a directory {absolute} for the disk files it needs to write."
    )))
}

/// O caminho absoluto como o `File.getAbsolutePath` do jar: a pasta atual na frente do relativo.
fn absolute_path(path: &Path) -> String {
    match path.is_absolute() {
        true => path.display().to_string(),
        false => std::env::current_dir()
            .map(|current| current.join(path).display().to_string())
            .unwrap_or_else(|_| path.display().to_string()),
    }
}

/// O texto de uma exceção não capturada de `main` (`Assert.check` fora dos `try` do TLC).
fn assert_exception(message: &str) -> String {
    format!("Exception in thread \"main\" util.Assert$TLCRuntimeException: {message}")
}

/// `FileUtil.deleteDir(this.metadir, success)`: apaga a árvore quando a busca teve sucesso; numa
/// falha a remoção é a simples (que só vence um diretório vazio, como no jar).
pub fn remove(dir: &Path, success: bool) {
    if success {
        let _ = std::fs::remove_dir_all(dir);
    } else {
        let _ = std::fs::remove_dir(dir);
    }
}

/// `yy-MM-dd-HH-mm-ss`: a hora local de agora no formato do `SimpleDateFormat` do jar.
fn stamp() -> String {
    let now = clock::now();
    let tail = &now[2..];
    tail.replace([' ', ':'], "-")
}

/// O diretório do `-recover`, com o separador que o jar acrescenta (`fromChkpt = args + separator`).
pub fn from_chkpt(dir: &str) -> String {
    format!("{dir}{}", std::path::MAIN_SEPARATOR)
}

/// O que há no diretório de um `-recover`.
pub enum Found {
    /// Um ponto deste programa, pronto para voltar.
    Ready(Checkpoint),
    /// A primeira leitura da retomada falhou: o texto da exceção do jar, com o caminho e o motivo.
    Missing(String),
    /// O arquivo existe e não é um ponto deste programa (por exemplo, um ponto do próprio jar).
    Foreign(String),
}

/// Lê o ponto do diretório dado ao `-recover`.
pub fn read(dir: &str) -> Found {
    let path = Path::new(&from_chkpt(dir)).join(FILE);
    match std::fs::read_to_string(&path) {
        Ok(text) => match Checkpoint::parse(&text) {
            Some(checkpoint) => Found::Ready(checkpoint),
            None => Found::Foreign(format!(
                "{} is not a tlc-rs checkpoint (TLC 2.19 writes its own binary format)",
                path.display()
            )),
        },
        Err(error) => Found::Missing(format!("{} ({})", path.display(), reason(&error))),
    }
}

/// O motivo da falha como o Java o escreve ao lado do caminho: `No such file or directory`.
fn reason(error: &std::io::Error) -> String {
    match error.kind() {
        std::io::ErrorKind::NotFound => "No such file or directory".to_string(),
        std::io::ErrorKind::PermissionDenied => "Permission denied".to_string(),
        _ => error.to_string(),
    }
}

/// O `-checkpoint N` resolvido: o diretório do ponto e o intervalo, em minutos (`0` desliga,
/// `TLCGlobals.doCheckPoint`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// O diretório onde o ponto é gravado (e o que a mensagem de início mostra).
    pub dir: PathBuf,
    /// `-checkpoint N`: `N` minutos.
    pub minutes: i64,
}

impl Settings {
    /// `TLCGlobals.chkptExplicitlyEnabled`: um intervalo de zero não liga o ponto de checagem.
    pub fn explicitly_enabled(&self) -> bool {
        self.minutes > 0
    }

    /// `TLCGlobals.chkptDuration`.
    pub fn duration(&self) -> std::time::Duration {
        std::time::Duration::from_secs((self.minutes.max(0) as u64) * 60)
    }

    /// `now - lastChkpt >= chkptDuration`.
    pub fn due(&self, since: std::time::Instant) -> bool {
        since.elapsed() >= self.duration()
    }
}

/// O traço lido do ponto volta com as mesmas posições, que a fila aponta.
pub fn trace_of(checkpoint: &Checkpoint) -> TraceLog {
    TraceLog::restore(checkpoint.records.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Checkpoint {
        Checkpoint {
            fingerprints: vec![0xdead_beef, 7],
            records: vec![
                TraceRecord {
                    fingerprint: 0xdead_beef,
                    predecessor: None,
                    level: 1,
                },
                TraceRecord {
                    fingerprint: 7,
                    predecessor: Some(0),
                    level: 2,
                },
            ],
            queue: vec![1],
        }
    }

    #[test]
    fn the_checkpoint_survives_a_round_trip_of_the_text() {
        let checkpoint = sample();
        let text = checkpoint.render();
        assert!(text.starts_with("tlc-rs-checkpoint 1\nfingerprints 2\n"));
        assert_eq!(Checkpoint::parse(&text), Some(checkpoint));
    }

    #[test]
    fn an_empty_checkpoint_is_read_back_as_empty() {
        let checkpoint = Checkpoint::default();
        assert_eq!(Checkpoint::parse(&checkpoint.render()), Some(checkpoint));
    }

    #[test]
    fn a_file_of_another_program_is_not_a_checkpoint() {
        assert_eq!(Checkpoint::parse(""), None);
        assert_eq!(Checkpoint::parse("outra coisa\n"), None);
        assert_eq!(
            Checkpoint::parse("tlc-rs-checkpoint 1\nfingerprints 2\n00\n"),
            None,
            "faltou um registro"
        );
        assert_eq!(
            Checkpoint::parse("tlc-rs-checkpoint 1\nfingerprints 0\nrecords 0\nqueue 1\nx\n"),
            None
        );
    }

    #[test]
    fn the_metadata_directory_follows_make_meta_dir() {
        let dir = metadir(Path::new(""), None);
        let text = dir.display().to_string();
        assert!(text.starts_with("states/"), "{text}");
        assert_eq!(text.len(), "states/".len() + 17, "{text}");
        let explicit = metadir(Path::new("/w"), Some("/m"));
        assert!(explicit.display().to_string().starts_with("/m/"));
        let spec = metadir(Path::new("/w/"), None);
        assert!(spec.display().to_string().starts_with("/w/states/"));
    }

    #[test]
    fn the_stamp_has_the_shape_of_the_jar() {
        let text = stamp();
        assert_eq!(text.len(), 17, "{text}");
        let bytes = text.as_bytes();
        for at in [2, 5, 8, 11, 14] {
            assert_eq!(bytes[at], b'-', "{text}");
        }
    }

    #[test]
    fn the_recovery_directory_gets_the_separator_of_the_jar() {
        assert!(from_chkpt("nothing").ends_with(std::path::MAIN_SEPARATOR));
        assert!(from_chkpt("nothing/").ends_with("//"));
    }

    #[test]
    fn a_missing_directory_names_the_first_file_that_the_jar_reads() {
        let dir = std::env::temp_dir().join(format!("tlc-rs-chkpt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let answer = read(&dir.display().to_string());
        match answer {
            Found::Missing(message) => assert!(
                message.ends_with("vars.chkpt (No such file or directory)"),
                "{message}"
            ),
            Found::Ready(_) | Found::Foreign(_) => panic!("esperava Missing"),
        }
    }

    #[test]
    fn concurrent_prepare_in_same_second_allocates_distinct_directories() {
        let root = std::env::temp_dir().join(format!("tlc-rs-meta-race-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let meta_arg = root.join("states").display().to_string();
        let mut created = std::collections::HashSet::new();
        for _ in 0..16 {
            let dir = prepare(Path::new("Spec.tla"), Some(&meta_arg), None, false).unwrap();
            assert!(dir.is_dir());
            assert!(created.insert(dir));
        }
        assert_eq!(created.len(), 16);
        let _ = std::fs::remove_dir_all(&root);
    }
}
