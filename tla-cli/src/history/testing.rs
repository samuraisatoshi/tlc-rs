//! Apoio dos testes do histórico: uma pasta gerenciada de brinquedo, numa pasta temporária que some no fim, com execuções guardadas e em andamento fabricadas (ids e metadados escolhidos pelo teste, sem esperar o relógio).

use std::fs::{self, File};
use std::path::PathBuf;

use super::home::Home;
use super::meta::Meta;
use super::runs::lock_path;

pub(crate) struct Sandbox {
    pub home: Home,
    pub base: PathBuf,
}

impl Sandbox {
    pub(crate) fn new(label: &str) -> Sandbox {
        let base = std::env::temp_dir().join(format!("tlcrs-runs-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let home = Home::at(base.join("home"));
        home.create().unwrap();
        Sandbox { home, base }
    }

    pub(crate) fn saved(&self, hash: &str, id: &str, bytes: usize) -> PathBuf {
        let dir = self.home.runs_dir().join(hash).join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("stdout.txt"), vec![b'x'; bytes]).unwrap();
        let mut meta = Meta::new();
        meta.set("hash", hash);
        meta.set("run", id);
        fs::write(dir.join("meta.tsv"), meta.render()).unwrap();
        dir
    }

    /// Uma execução em `incoming/`, com a trava devolvida (tomada) se `hold`.
    pub(crate) fn incoming(&self, id: &str, hold: bool) -> Option<File> {
        let incoming = self.home.incoming_dir();
        fs::create_dir_all(incoming.join(id)).unwrap();
        fs::write(incoming.join(id).join("stdout.txt"), "partial").unwrap();
        let file = File::create(lock_path(&incoming, id)).unwrap();
        if hold {
            file.try_lock().unwrap();
            Some(file)
        } else {
            None
        }
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}
