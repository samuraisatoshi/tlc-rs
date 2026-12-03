//! O sistema de arquivos do `fetch-oracle`: a pasta de destino, os temporários e o rename atômico
//! que só troca o artefato depois da conferência (card CD-TLARS-054-T02).

use std::fs;
use std::path::{Path, PathBuf};

use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::FetchStore;

pub struct FsFetchStore;

impl FetchStore for FsFetchStore {
    fn create_dir_all(&self, path: &Path) -> Result<()> {
        fs::create_dir_all(path)
            .map_err(|e| XtaskError::io(format!("criando {}", path.display()), e))
    }

    /// Presença sem abrir: um caminho que não dá para medir conta como ausente, como no `doctor`.
    fn exists(&self, path: &Path) -> bool {
        fs::symlink_metadata(path).is_ok()
    }

    fn is_dir(&self, path: &Path) -> bool {
        path.is_dir()
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        fs::rename(from, to).map_err(|e| {
            XtaskError::io(
                format!("renomeando {} para {}", from.display(), to.display()),
                e,
            )
        })
    }

    fn remove_file(&self, path: &Path) -> Result<()> {
        fs::remove_file(path).map_err(|e| XtaskError::io(format!("apagando {}", path.display()), e))
    }

    fn remove_dir_all(&self, path: &Path) -> Result<()> {
        fs::remove_dir_all(path)
            .map_err(|e| XtaskError::io(format!("apagando {}", path.display()), e))
    }

    fn dir_size(&self, path: &Path) -> Result<u64> {
        let mut total = 0u64;
        let mut pending = vec![PathBuf::from(path)];
        while let Some(dir) = pending.pop() {
            let context = format!("medindo {}", dir.display());
            let entries = fs::read_dir(&dir).map_err(|e| XtaskError::io(context.clone(), e))?;
            for entry in entries {
                let entry = entry.map_err(|e| XtaskError::io(context.clone(), e))?;
                let meta = entry
                    .metadata()
                    .map_err(|e| XtaskError::io(context.clone(), e))?;
                if meta.is_dir() {
                    pending.push(entry.path());
                } else {
                    total += meta.len();
                }
            }
        }
        Ok(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::scratch_dir;

    #[test]
    fn a_downloaded_file_is_renamed_over_the_destination_and_the_dir_size_sums_the_leaves() {
        let root = scratch_dir("fs-fetch");
        let store = FsFetchStore;
        store.create_dir_all(&root.join("a/b")).expect("criar");
        fs::write(root.join("a/b/um.txt"), b"12345").expect("gravar");
        fs::write(root.join("a/dois.txt"), b"123").expect("gravar");
        assert!(store.exists(&root.join("a")));
        assert!(store.is_dir(&root.join("a")));
        assert!(!store.is_dir(&root.join("a/dois.txt")));
        assert_eq!(store.dir_size(&root.join("a")).expect("medir"), 8);

        let temp = root.join(".jar.tmp");
        fs::write(&temp, b"novo").expect("gravar");
        let final_path = root.join("tla2tools.jar");
        fs::write(&final_path, b"velho").expect("gravar");
        store.rename(&temp, &final_path).expect("renomear");
        assert!(!store.exists(&temp));
        assert_eq!(fs::read(&final_path).expect("ler"), b"novo");

        store.remove_dir_all(&root.join("a")).expect("apagar");
        assert!(!store.exists(&root.join("a")));
        store.remove_file(&final_path).expect("apagar");
        assert!(!store.exists(&final_path));
    }

    #[test]
    fn a_path_that_does_not_exist_is_not_an_error_to_probe_but_is_to_measure() {
        let root = scratch_dir("fs-fetch-ausente");
        let missing = root.join("nada");
        assert!(!FsFetchStore.exists(&missing));
        assert!(!FsFetchStore.is_dir(&missing));
        assert!(FsFetchStore.dir_size(&missing).is_err());
    }
}
