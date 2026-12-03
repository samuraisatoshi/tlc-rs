//! Descoberta dos casos do corpus: percorre as pastas e pareia cada `.cfg` com um `.tla`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::domain::errors::{Result, XtaskError};
use crate::domain::pairing::pair_cfg;
use crate::domain::ports::CorpusSource;
use crate::domain::spec_case::{Corpus, Pairing, SpecCase, UnpairedCfg};

pub struct FsCorpus;

/// O que cada caso é: um `.cfg` pareado a um `.tla` (TLC), um `.tla` sozinho (SANY) ou um `.cfg`
/// sozinho (o leitor de configuração).
#[derive(Clone, Copy)]
enum Mode {
    Cfg,
    Tla,
    CfgFiles,
    Script,
}

impl CorpusSource for FsCorpus {
    fn discover(&self, root: &Path) -> Result<Corpus> {
        scan(root, Mode::Cfg)
    }

    fn discover_tla(&self, root: &Path) -> Result<Corpus> {
        scan(root, Mode::Tla)
    }

    fn discover_cfg_files(&self, root: &Path) -> Result<Corpus> {
        scan(root, Mode::CfgFiles)
    }

    fn discover_scripts(&self, root: &Path) -> Result<Corpus> {
        scan(root, Mode::Script)
    }
}

fn scan(root: &Path, mode: Mode) -> Result<Corpus> {
    if !root.is_dir() {
        return Err(XtaskError::Corpus(format!(
            "{} não é uma pasta",
            root.display()
        )));
    }
    let mut corpus = Corpus::default();
    walk(root, root, &mut corpus, mode)?;
    corpus.drop_skipped();
    corpus.cases.sort_by(|a, b| a.id.cmp(&b.id));
    corpus.unpaired.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(corpus)
}

fn walk(root: &Path, dir: &Path, corpus: &mut Corpus, mode: Mode) -> Result<()> {
    let context = format!("listando {}", dir.display());
    let mut tla_stems = Vec::new();
    let mut cfg_stems = Vec::new();
    let mut script_stems = Vec::new();
    let mut subdirs: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| XtaskError::io(context.clone(), e))? {
        let entry = entry.map_err(|e| XtaskError::io(context.clone(), e))?;
        let kind = entry
            .file_type()
            .map_err(|e| XtaskError::io(context.clone(), e))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if kind.is_dir() {
            subdirs.push(entry.path());
        } else if let Some(stem) = name.strip_suffix(".tla") {
            tla_stems.push(stem.to_string());
        } else if let Some(stem) = name.strip_suffix(".cfg") {
            cfg_stems.push(stem.to_string());
        } else if let Some(stem) = name.strip_suffix(".vscript") {
            script_stems.push(stem.to_string());
        }
    }
    cfg_stems.sort();
    tla_stems.sort();
    script_stems.sort();
    let rel_dir = relative_id(root, dir)?;
    let id_of = |stem: &str| {
        if rel_dir.is_empty() {
            stem.to_string()
        } else {
            format!("{rel_dir}/{stem}")
        }
    };
    match mode {
        Mode::Cfg => {
            for cfg_stem in &cfg_stems {
                let id = id_of(cfg_stem);
                match pair_cfg(cfg_stem, &tla_stems) {
                    Some((tla_stem, pairing)) => corpus.cases.push(SpecCase {
                        id,
                        dir: dir.to_path_buf(),
                        tla: format!("{tla_stem}.tla"),
                        cfg: format!("{cfg_stem}.cfg"),
                        pairing,
                    }),
                    None => corpus.unpaired.push(UnpairedCfg { id }),
                }
            }
        }
        Mode::Tla => {
            for tla_stem in &tla_stems {
                corpus.cases.push(SpecCase {
                    id: id_of(tla_stem),
                    dir: dir.to_path_buf(),
                    tla: format!("{tla_stem}.tla"),
                    cfg: String::new(),
                    pairing: Pairing::SameName,
                });
            }
        }
        Mode::Script => {
            for script_stem in &script_stems {
                corpus.cases.push(SpecCase {
                    id: id_of(script_stem),
                    dir: dir.to_path_buf(),
                    tla: format!("{script_stem}.vscript"),
                    cfg: String::new(),
                    pairing: Pairing::SameName,
                });
            }
        }
        Mode::CfgFiles => {
            for cfg_stem in &cfg_stems {
                corpus.cases.push(SpecCase {
                    id: id_of(cfg_stem),
                    dir: dir.to_path_buf(),
                    tla: String::new(),
                    cfg: format!("{cfg_stem}.cfg"),
                    pairing: Pairing::SameName,
                });
            }
        }
    }
    subdirs.sort();
    for sub in subdirs {
        walk(root, &sub, corpus, mode)?;
    }
    Ok(())
}

/// Pasta relativa à raiz, com `/` como separador (vazia na raiz).
fn relative_id(root: &Path, dir: &Path) -> Result<String> {
    let rel = dir.strip_prefix(root).map_err(|_| {
        XtaskError::Corpus(format!(
            "{} não está dentro de {}",
            dir.display(),
            root.display()
        ))
    })?;
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    Ok(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::spec_case::Pairing;
    use crate::infra::scratch_dir;

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().expect("pai")).expect("criar pasta");
        fs::write(path, "x").expect("gravar arquivo");
    }

    #[test]
    fn discovers_pairs_sorted_and_reports_unpaired() {
        let root = scratch_dir("corpus");
        for file in [
            "A.tla",
            "Other.tla",
            "A.cfg",
            "B.cfg",
            "sub/Core.tla",
            "sub/Core1.cfg",
            "sub/Z.cfg",
            "sub/Lib.tla",
        ] {
            touch(&root.join(file));
        }
        let corpus = FsCorpus.discover(&root).expect("descobrir");
        let ids: Vec<&str> = corpus.cases.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["A", "sub/Core1"]);
        assert_eq!(corpus.cases[0].pairing, Pairing::SameName);
        assert_eq!(corpus.cases[1].pairing, Pairing::Prefix);
        assert_eq!(corpus.cases[1].tla, "Core.tla");
        let unpaired: Vec<&str> = corpus.unpaired.iter().map(|u| u.id.as_str()).collect();
        assert_eq!(unpaired, ["B", "sub/Z"]);
    }

    #[test]
    fn a_missing_root_is_an_error_not_an_empty_corpus() {
        let missing = scratch_dir("corpus-missing").join("nao-existe");
        assert!(FsCorpus.discover(&missing).is_err());
    }

    #[test]
    fn a_folder_with_a_single_tla_pairs_every_cfg_with_it() {
        let root = scratch_dir("corpus-sole");
        for file in ["solo/Only.tla", "solo/X.cfg", "solo/Y.cfg"] {
            touch(&root.join(file));
        }
        let corpus = FsCorpus.discover(&root).expect("descobrir");
        let paired: Vec<(&str, &str, Pairing)> = corpus
            .cases
            .iter()
            .map(|c| (c.id.as_str(), c.tla.as_str(), c.pairing))
            .collect();
        assert_eq!(
            paired,
            [
                ("solo/X", "Only.tla", Pairing::SoleTla),
                ("solo/Y", "Only.tla", Pairing::SoleTla)
            ]
        );
        assert!(corpus.unpaired.is_empty());
    }

    #[test]
    fn tla_discovery_lists_every_tla_without_needing_a_cfg() {
        let root = scratch_dir("corpus-tla");
        for file in ["A.tla", "A.cfg", "B.tla", "sub/C.tla", "sub/notes.txt"] {
            touch(&root.join(file));
        }
        let corpus = FsCorpus.discover_tla(&root).expect("descobrir");
        let found: Vec<(&str, &str, &str)> = corpus
            .cases
            .iter()
            .map(|c| (c.id.as_str(), c.tla.as_str(), c.cfg.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                ("A", "A.tla", ""),
                ("B", "B.tla", ""),
                ("sub/C", "C.tla", "")
            ]
        );
        assert!(corpus.cases.iter().all(|c| c.cfg_name().is_none()));
        assert!(corpus.unpaired.is_empty());
    }

    #[test]
    fn cfg_file_discovery_lists_every_cfg_even_without_a_tla() {
        let root = scratch_dir("corpus-cfg-files");
        for file in ["A.tla", "A.cfg", "Orphan.cfg", "sub/Z.cfg", "sub/only.tla"] {
            touch(&root.join(file));
        }
        let corpus = FsCorpus.discover_cfg_files(&root).expect("descobrir");
        let found: Vec<(&str, &str, &str)> = corpus
            .cases
            .iter()
            .map(|c| (c.id.as_str(), c.tla.as_str(), c.cfg.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                ("A", "", "A.cfg"),
                ("Orphan", "", "Orphan.cfg"),
                ("sub/Z", "", "Z.cfg")
            ]
        );
        assert!(corpus.unpaired.is_empty());
    }
}
