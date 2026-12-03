//! O comando `check-oracle`: de uma rodada do `oracle-run` do TLC, grava o manifesto e o censo da
//! régua da busca (card CD-TLARS-006) e, se pedido, o resumo canônico de cada par.

use std::fs;
use std::path::Path;

use super::options::Options;
use crate::app::check_oracle::{build, describe};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::ArtifactStore;
use crate::domain::spec_case::slug_of;
use crate::infra::fs_store::FsStore;
use crate::infra::sha256::Sha256Text;

pub(super) const CHECK_ORACLE_FLAGS: &[&str] = &["run", "out", "summaries"];

const DEFAULT_OUT: &str = "golden";
const MANIFEST_FILE: &str = "check-corpus.tsv";
const CENSUS_FILE: &str = "check-census.tsv";

pub(super) fn check_oracle(options: &Options) -> Result<()> {
    let store = FsStore::new(options.required("run")?.into());
    let records = store.load_all()?;
    let report = build(&records, &Sha256Text)?;
    let out = options.path_or("out", DEFAULT_OUT);
    write(&out.join(MANIFEST_FILE), &report.manifest)?;
    write(&out.join(CENSUS_FILE), &report.census)?;
    if let Some(dir) = options.get("summaries") {
        let dir = Path::new(dir);
        fs::create_dir_all(dir)
            .map_err(|e| XtaskError::io(format!("criando {}", dir.display()), e))?;
        for (id, text) in &report.summaries {
            write(&dir.join(format!("{}.check", slug_of(id))), text)?;
        }
    }
    println!("{}", describe(&report));
    println!(
        "gravados {} e {} em {}",
        MANIFEST_FILE,
        CENSUS_FILE,
        out.display()
    );
    Ok(())
}

fn write(path: &Path, text: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| XtaskError::io(format!("criando {}", parent.display()), e))?;
    }
    fs::write(path, text).map_err(|e| XtaskError::io(format!("gravando {}", path.display()), e))
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    fn golden(name: &str) -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("golden")
            .join(name);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("lendo {}: {e}", path.display()))
    }

    use super::*;

    /// As linhas de dados de um TSV (sem o cabeçalho), cada uma em colunas.
    fn rows(text: &str) -> Vec<Vec<String>> {
        text.lines()
            .skip(1)
            .map(|line| line.split('\t').map(str::to_string).collect())
            .collect()
    }

    fn ids(text: &str) -> BTreeSet<String> {
        rows(text).into_iter().map(|row| row[0].clone()).collect()
    }

    #[test]
    fn the_committed_census_covers_exactly_the_evaluation_corpus() {
        let census = golden(CENSUS_FILE);
        assert_eq!(ids(&census), ids(&golden("eval-corpus.tsv")));
        assert_eq!(rows(&census).len(), ids(&census).len(), "id repetido");
    }

    #[test]
    fn the_committed_manifest_has_exactly_the_compared_pairs() {
        let census = golden(CENSUS_FILE);
        let classes: BTreeMap<String, (String, String)> = rows(&census)
            .into_iter()
            .map(|row| (row[0].clone(), (row[1].clone(), row[2].clone())))
            .collect();
        let compared: BTreeSet<String> = classes
            .iter()
            .filter(|(_, (class, _))| !class.starts_with("excluded:"))
            .map(|(id, _)| id.clone())
            .collect();
        assert_eq!(ids(&golden(MANIFEST_FILE)), compared);
        for (id, (class, reason)) in &classes {
            let known = matches!(class.as_str(), "compare" | "compare-safety-side")
                || class.starts_with("excluded:");
            assert!(known, "{id}: classe desconhecida {class}");
            assert_eq!(
                reason.is_empty(),
                class == "compare",
                "{id}: só a classe compare dispensa o motivo"
            );
        }
    }
}
