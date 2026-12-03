//! Materialização da pasta de fixtures de uma spec mutada: os arquivos planos da spec de origem
//! mais os arquivos que a receita reescreveu (inclusive bytes que não são UTF-8).

use std::fs;
use std::path::{Path, PathBuf};

use crate::domain::errors::{Result, XtaskError};
use crate::domain::robust::Mutant;
use crate::domain::spec_case::slug_of;

use super::fs_sandbox::{copy_flat, make_dir};

/// Cria `root/<slug-do-caso>` com a cópia da pasta de origem e os arquivos mutados por cima.
/// A pasta precisa ser nova: uma rodada nunca reaproveita fixtures de outra.
pub fn materialize(root: &Path, mutant: &Mutant) -> Result<PathBuf> {
    let dir = root.join(slug_of(&mutant.id));
    if dir.exists() {
        return Err(XtaskError::Corpus(format!(
            "a pasta de fixtures {} já existe: cada mutação precisa de uma pasta nova",
            dir.display()
        )));
    }
    make_dir(&dir)?;
    copy_flat(&mutant.source_dir, &dir)?;
    for file in &mutant.files {
        let path = dir.join(&file.name);
        fs::write(&path, &file.bytes)
            .map_err(|e| XtaskError::io(format!("gravando {}", path.display()), e))?;
    }
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::robust::MutantFile;
    use crate::infra::scratch_dir;

    fn mutant(source_dir: &Path) -> Mutant {
        Mutant {
            id: "suite/Foo#tla-empty".to_string(),
            source: "suite/Foo".to_string(),
            source_dir: source_dir.to_path_buf(),
            kind: "tla-empty",
            tla_name: "Foo.tla".to_string(),
            cfg_name: "Foo.cfg".to_string(),
            files: vec![MutantFile {
                name: "Foo.tla".to_string(),
                bytes: Vec::new(),
            }],
        }
    }

    #[test]
    fn the_mutant_overrides_the_original_files_and_keeps_the_rest() {
        let source = scratch_dir("mutants-src");
        fs::write(source.join("Foo.tla"), "---- MODULE Foo ----\n").expect("tla");
        fs::write(source.join("Foo.cfg"), "SPECIFICATION Spec\n").expect("cfg");
        fs::write(source.join("Aux.tla"), "---- MODULE Aux ----\n").expect("aux");
        let root = scratch_dir("mutants-out");
        let dir = materialize(&root, &mutant(&source)).expect("materializar");
        assert_eq!(
            fs::read(dir.join("Foo.tla")).expect("ler"),
            Vec::<u8>::new()
        );
        assert_eq!(
            fs::read_to_string(dir.join("Foo.cfg")).expect("cfg"),
            "SPECIFICATION Spec\n"
        );
        assert!(dir.join("Aux.tla").is_file());
        assert!(dir.ends_with("suite__Foo#tla-empty"));
    }

    #[test]
    fn materializing_the_same_case_twice_is_refused() {
        let source = scratch_dir("mutants-twice-src");
        fs::write(source.join("Foo.tla"), "x").expect("tla");
        let root = scratch_dir("mutants-twice-out");
        materialize(&root, &mutant(&source)).expect("primeira");
        assert!(materialize(&root, &mutant(&source)).is_err());
    }
}
