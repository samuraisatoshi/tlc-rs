//! O comando `fetch-oracle` (card CD-TLARS-054-T02): obtém o jar pinado e o corpus no commit
//! fixado, conferindo o SHA-256 e o HEAD antes de renomear, e não baixa de novo o que já está no
//! lugar. É o remédio que o `doctor` aponta quando falta o oráculo.

use super::options::Options;
use crate::app::fetch_oracle::{FetchOracle, FetchRequest};
use crate::domain::errors::Result;
use crate::domain::fetch_oracle::BENCH_CORPUS_DIR;
use crate::infra::fs_fetch::FsFetchStore;
use crate::infra::process_fetch::ShellFetcher;
use crate::infra::sha256::FsHasher;

pub(super) const FETCH_ORACLE_FLAGS: &[&str] = &["into", "bench-into"];

/// O destino padrão do jar e do primeiro corpus: a pasta ignorada pelo git onde o `doctor`
/// procura os dois artefatos.
pub(super) const DEFAULT_INTO: &str = ".refs";

pub(super) fn fetch_oracle(options: &Options) -> Result<()> {
    let request = FetchRequest {
        into: options.path_or("into", DEFAULT_INTO),
        bench_into: options.path_or("bench-into", BENCH_CORPUS_DIR),
    };
    let report = FetchOracle {
        fetcher: &ShellFetcher::default(),
        store: &FsFetchStore,
        hasher: &FsHasher,
    }
    .fetch(&request);
    print!("{}", report.text());
    report.into_result()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::domain::fetch_oracle::{CORPUS_DIR, JAR_FILE};

    #[test]
    fn the_default_destination_is_where_the_doctor_looks_for_the_jar() {
        let default = PathBuf::from(DEFAULT_INTO);
        assert_eq!(default.join(JAR_FILE), PathBuf::from(".refs/tla2tools.jar"));
        assert_eq!(
            default.join(CORPUS_DIR),
            PathBuf::from(".refs/tlaplus-v1.7.4")
        );
    }

    #[test]
    fn the_bench_default_is_the_path_bench_check_and_the_doctor_use() {
        assert_eq!(
            PathBuf::from(BENCH_CORPUS_DIR),
            PathBuf::from("benchmark/tlaplus-examples")
        );
        assert!(
            FETCH_ORACLE_FLAGS.contains(&"bench-into"),
            "o destino do segundo corpus é configurável"
        );
    }
}
