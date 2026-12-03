//! O registro dos arquivos que o avaliador lê (a spec, os módulos do usuário que ela carrega e o `.cfg`), para o hash do trabalho do histórico de execuções (card CD-TLARS-020). Desligado por padrão: sem `start`, `record` não faz nada, e nada é copiado.
//!
//! Um arquivo por caminho (o último texto lido vale), guardado com o nome do arquivo e os bytes lidos. Os módulos padrão, embutidos no programa, não passam por aqui: a versão do programa os cobre. O registro é do processo (e não da thread) porque quem o fecha pode ser outra thread: a parada rígida dos limites, que grava o que dá do histórico antes de encerrar o processo.

use std::path::Path;
use std::sync::Mutex;

/// Um arquivo lido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadFile {
    /// O caminho como o avaliador o abriu.
    pub path: String,
    /// O nome do arquivo, sem a pasta.
    pub name: String,
    pub bytes: Vec<u8>,
}

static LOG: Mutex<Option<Vec<ReadFile>>> = Mutex::new(None);

fn log() -> std::sync::MutexGuard<'static, Option<Vec<ReadFile>>> {
    LOG.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Liga o registro, vazio.
pub fn start() {
    *log() = Some(Vec::new());
}

/// Registra o arquivo que acabou de ser lido, se o registro está ligado.
pub fn record(path: &Path, bytes: &[u8]) {
    let mut log = log();
    let Some(files) = log.as_mut() else {
        return;
    };
    let path_text = path.display().to_string();
    let file = ReadFile {
        name: path
            .file_name()
            .map_or_else(|| path_text.clone(), |n| n.to_string_lossy().into_owned()),
        path: path_text,
        bytes: bytes.to_vec(),
    };
    match files.iter_mut().find(|known| known.path == file.path) {
        Some(known) => *known = file,
        None => files.push(file),
    }
}

/// O que o registro tem agora, sem desligá-lo (vazio se está desligado).
pub fn snapshot() -> Vec<ReadFile> {
    log().clone().unwrap_or_default()
}

/// Desliga o registro e devolve o que ele guardou, na ordem em que os arquivos foram lidos.
pub fn take() -> Vec<ReadFile> {
    log().take().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O registro é do processo, e os testes rodam em threads: um de cada vez.
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

    fn serial() -> std::sync::MutexGuard<'static, ()> {
        ONE_AT_A_TIME
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[test]
    fn nothing_is_kept_until_the_log_is_started() {
        let _guard = serial();
        take();
        record(Path::new("/w/A.tla"), b"text");
        assert!(take().is_empty());
        assert!(snapshot().is_empty());
    }

    #[test]
    fn the_files_come_back_in_reading_order_with_name_and_bytes_and_the_log_stops() {
        let _guard = serial();
        start();
        record(Path::new("/w/Main.tla"), b"main");
        record(Path::new("/w/Mod.tla"), b"module");
        record(Path::new("/w/Main.cfg"), b"cfg");
        assert_eq!(snapshot().len(), 3, "o retrato não desliga o registro");
        let files = take();
        let names: Vec<&str> = files.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["Main.tla", "Mod.tla", "Main.cfg"]);
        assert_eq!(files[1].bytes, b"module");
        assert_eq!(files[0].path, "/w/Main.tla");
        record(Path::new("/w/Late.tla"), b"late");
        assert!(
            take().is_empty(),
            "depois do take o registro está desligado"
        );
    }

    #[test]
    fn reading_the_same_path_twice_keeps_one_entry_with_the_last_text() {
        let _guard = serial();
        start();
        record(Path::new("/w/A.tla"), b"one");
        record(Path::new("/w/A.tla"), b"two");
        let files = take();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].bytes, b"two");
    }
}
