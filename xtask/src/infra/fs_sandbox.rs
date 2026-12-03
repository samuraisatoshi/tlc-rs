//! Sandbox de uma execução: uma pasta nova com cópias dos arquivos da pasta da spec.
//!
//! Observado: o `test-model/` traz `tlc2/overrides/TLCOverrides.class`, e o TLC carrega essa
//! classe a partir da pasta de execução. Ela referencia uma classe de teste fora do jar e
//! derruba até uma spec trivial. Por isso só se copiam os arquivos regulares da própria pasta
//! da spec (profundidade zero); subpastas nunca entram.

use std::fs;
use std::path::{Path, PathBuf};

use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::Sandboxer;
use crate::domain::run::Sandbox;
use crate::domain::spec_case::SpecCase;

pub struct FsSandboxer {
    run_root: PathBuf,
}

impl FsSandboxer {
    pub fn new(run_root: PathBuf) -> Self {
        FsSandboxer { run_root }
    }
}

impl Sandboxer for FsSandboxer {
    fn stage(&self, case: &SpecCase, attempt: u32) -> Result<Sandbox> {
        if !self.run_root.is_absolute() {
            return Err(XtaskError::Corpus(format!("a raiz da rodada {} precisa ser absoluta: o jar roda com o diretório de trabalho trocado", self.run_root.display())));
        }
        let leaf = format!("{}/attempt-{attempt}", case.slug());
        let dir = self.run_root.join("sandbox").join(&leaf);
        let metadir = self.run_root.join("metadir").join(&leaf);
        if dir.exists() {
            return Err(XtaskError::Corpus(format!(
                "o sandbox {} já existe: cada execução precisa de uma pasta nova",
                dir.display()
            )));
        }
        make_dir(&dir)?;
        if let Some(parent) = metadir.parent() {
            make_dir(parent)?;
        }
        copy_flat(&case.dir, &dir)?;
        Ok(Sandbox { dir, metadir })
    }
}

pub(super) fn make_dir(path: &Path) -> Result<()> {
    fs::create_dir_all(path).map_err(|e| XtaskError::io(format!("criando {}", path.display()), e))
}

pub(super) fn copy_flat(from: &Path, to: &Path) -> Result<()> {
    let context = format!("copiando {} para {}", from.display(), to.display());
    for entry in fs::read_dir(from).map_err(|e| XtaskError::io(context.clone(), e))? {
        let entry = entry.map_err(|e| XtaskError::io(context.clone(), e))?;
        let kind = entry
            .file_type()
            .map_err(|e| XtaskError::io(context.clone(), e))?;
        if kind.is_file() && !entry.file_name().to_string_lossy().starts_with('.') {
            fs::copy(entry.path(), to.join(entry.file_name()))
                .map_err(|e| XtaskError::io(context.clone(), e))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::spec_case::Pairing;
    use crate::infra::scratch_dir;

    fn case_in(dir: &Path) -> SpecCase {
        SpecCase {
            id: "suite/Foo".to_string(),
            dir: dir.to_path_buf(),
            tla: "Foo.tla".to_string(),
            cfg: "Foo.cfg".to_string(),
            pairing: Pairing::SameName,
        }
    }

    #[test]
    fn copies_only_regular_files_of_the_spec_folder() {
        let source = scratch_dir("sandbox-src");
        fs::write(source.join("Foo.tla"), "tla").expect("gravar");
        fs::write(source.join("Foo.cfg"), "cfg").expect("gravar");
        fs::create_dir_all(source.join("tlc2").join("overrides")).expect("criar");
        fs::write(
            source
                .join("tlc2")
                .join("overrides")
                .join("TLCOverrides.class"),
            "bytecode",
        )
        .expect("gravar");

        let out = scratch_dir("sandbox-out");
        let sandbox = FsSandboxer::new(out.clone())
            .stage(&case_in(&source), 1)
            .expect("stage");

        assert!(sandbox.dir.join("Foo.tla").is_file());
        assert!(sandbox.dir.join("Foo.cfg").is_file());
        assert!(
            !sandbox.dir.join("tlc2").exists(),
            "subpastas não podem entrar no sandbox"
        );
        assert!(sandbox
            .dir
            .starts_with(out.join("sandbox").join("suite__Foo")));
        assert!(
            !sandbox.metadir.starts_with(&sandbox.dir),
            "o metadir fica fora do sandbox"
        );
        assert!(sandbox.metadir.parent().expect("pai").is_dir());
    }

    #[test]
    fn staging_the_same_attempt_twice_is_refused() {
        let source = scratch_dir("sandbox-twice-src");
        fs::write(source.join("Foo.tla"), "tla").expect("gravar");
        let sandboxer = FsSandboxer::new(scratch_dir("sandbox-twice-out"));
        sandboxer.stage(&case_in(&source), 1).expect("primeira vez");
        assert!(sandboxer.stage(&case_in(&source), 1).is_err());
        assert!(sandboxer.stage(&case_in(&source), 2).is_ok());
    }

    #[test]
    fn hidden_files_are_not_copied() {
        let source = scratch_dir("sandbox-hidden-src");
        fs::write(source.join("Foo.tla"), "tla").expect("gravar");
        fs::write(source.join(".gitignore"), "x").expect("gravar");
        let sandbox = FsSandboxer::new(scratch_dir("sandbox-hidden-out"))
            .stage(&case_in(&source), 1)
            .expect("stage");
        assert!(sandbox.dir.join("Foo.tla").is_file());
        assert!(!sandbox.dir.join(".gitignore").exists());
    }

    #[test]
    fn a_relative_run_root_is_refused() {
        let source = scratch_dir("sandbox-relative-src");
        fs::write(source.join("Foo.tla"), "tla").expect("gravar");
        let err = FsSandboxer::new(PathBuf::from(".oracle-out/run-x"))
            .stage(&case_in(&source), 1)
            .expect_err("deveria recusar");
        assert!(err.to_string().contains("absoluta"));
    }
}
