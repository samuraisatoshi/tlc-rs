//! Preparação da pasta de uma execução a partir de uma pasta de fixtures: cópias dos arquivos
//! `.tla` e `.cfg` (e só deles, para o manifesto e os textos esperados que vivem na mesma pasta
//! não aparecerem na pasta de trabalho do programa medido).

use std::fs;
use std::path::{Path, PathBuf};

use super::fs_sandbox::make_dir;
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::FixtureStager;

pub struct FsFixtures;

impl FixtureStager for FsFixtures {
    fn stage(&self, fixtures: &Path, work: &Path, case_id: &str, attempt: u32) -> Result<PathBuf> {
        if !work.is_absolute() {
            return Err(XtaskError::Corpus(format!(
                "a pasta de trabalho {} precisa ser absoluta: o programa roda com o diretório de trabalho trocado",
                work.display()
            )));
        }
        let dir = work.join(case_id).join(format!("attempt-{attempt}"));
        if dir.exists() {
            return Err(XtaskError::Corpus(format!(
                "a pasta {} já existe: cada execução precisa de uma pasta nova",
                dir.display()
            )));
        }
        make_dir(&dir)?;
        let context = format!("copiando {} para {}", fixtures.display(), dir.display());
        for entry in fs::read_dir(fixtures).map_err(|e| XtaskError::io(context.clone(), e))? {
            let entry = entry.map_err(|e| XtaskError::io(context.clone(), e))?;
            let path = entry.path();
            let hidden = entry.file_name().to_string_lossy().starts_with('.');
            let is_spec_file = path.is_file()
                && !hidden
                && matches!(
                    path.extension().and_then(|e| e.to_str()),
                    Some("tla" | "cfg")
                );
            if is_spec_file {
                fs::copy(&path, dir.join(entry.file_name()))
                    .map_err(|e| XtaskError::io(context.clone(), e))?;
            }
        }
        Ok(dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::scratch_dir;

    fn absolute(path: &Path) -> PathBuf {
        fs::canonicalize(path).expect("caminho")
    }

    #[test]
    fn only_spec_and_config_files_are_copied_into_a_fresh_folder_per_attempt() {
        let fixtures = scratch_dir("fixtures-source");
        for name in [
            "A.tla",
            "A.cfg",
            "cases.tsv",
            "usage-corpus.tsv",
            ".hidden.tla",
        ] {
            fs::write(fixtures.join(name), name).expect("escrever");
        }
        fs::create_dir(fixtures.join("expected")).expect("subpasta");
        fs::write(fixtures.join("expected/x.tla"), "x").expect("escrever");
        let work = absolute(&scratch_dir("fixtures-work"));
        let dir = FsFixtures
            .stage(&fixtures, &work, "case-1", 1)
            .expect("preparar");
        let mut names: Vec<String> = fs::read_dir(&dir)
            .expect("listar")
            .map(|e| {
                e.expect("entrada")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        assert_eq!(names, ["A.cfg", "A.tla"]);
        assert!(dir.ends_with("case-1/attempt-1"));
        let second = FsFixtures
            .stage(&fixtures, &work, "case-1", 2)
            .expect("outra tentativa");
        assert!(second.ends_with("case-1/attempt-2"));
    }

    #[test]
    fn staging_the_same_attempt_twice_or_in_a_relative_folder_is_refused() {
        let fixtures = scratch_dir("fixtures-refusal");
        let work = absolute(&scratch_dir("fixtures-refusal-work"));
        FsFixtures
            .stage(&fixtures, &work, "c", 1)
            .expect("primeira");
        assert!(FsFixtures.stage(&fixtures, &work, "c", 1).is_err());
        assert!(FsFixtures
            .stage(&fixtures, Path::new("relativa"), "c", 1)
            .is_err());
    }
}
