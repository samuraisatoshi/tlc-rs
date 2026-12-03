//! Quais casos e quais arquivos de entrada cada tipo de dump usa: o léxico lê os `.tla`, o
//! leitor de configuração lê os `.cfg`.

use std::path::{Path, PathBuf};

use crate::domain::dump::DumpKind;
use crate::domain::errors::Result;
use crate::domain::ports::CorpusSource;
use crate::domain::spec_case::SpecCase;

/// Os casos do corpus para o tipo de dump: um por `.tla` ou um por `.cfg`.
pub fn discover(corpus: &dyn CorpusSource, kind: DumpKind, root: &Path) -> Result<Vec<SpecCase>> {
    let found = match kind {
        DumpKind::Tokens | DumpKind::Tree | DumpKind::Semantic | DumpKind::Intern => {
            corpus.discover_tla(root)?
        }
        DumpKind::Config => corpus.discover_cfg_files(root)?,
        DumpKind::Eval | DumpKind::Search => corpus.discover(root)?,
        DumpKind::Value => corpus.discover_scripts(root)?,
    };
    Ok(found.cases)
}

/// O arquivo que o dump do caso lê.
pub fn source_path(kind: DumpKind, case: &SpecCase) -> PathBuf {
    let name = match kind {
        DumpKind::Tokens
        | DumpKind::Tree
        | DumpKind::Semantic
        | DumpKind::Eval
        | DumpKind::Search
        | DumpKind::Intern
        | DumpKind::Value => &case.tla,
        DumpKind::Config => &case.cfg,
    };
    case.dir.join(name)
}

/// O `.cfg` pareado ao caso, para os dumps que leem o par (a avaliação e a busca).
pub fn cfg_path(kind: DumpKind, case: &SpecCase) -> Option<PathBuf> {
    matches!(kind, DumpKind::Eval | DumpKind::Search).then(|| case.dir.join(&case.cfg))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::test_support::FakeCorpus;

    #[test]
    fn tokens_read_the_tla_and_the_configuration_reads_the_cfg() {
        let corpus = FakeCorpus {
            ids: vec!["A", "sub/B"],
            unpaired: vec!["orphan"],
        };
        let root = Path::new("/corpus");
        let tokens = discover(&corpus, DumpKind::Tokens, root).expect("descobrir");
        assert_eq!(
            source_path(DumpKind::Tokens, &tokens[1]),
            Path::new("/corpus/B.tla")
        );
        let configs = discover(&corpus, DumpKind::Config, root).expect("descobrir");
        assert_eq!(configs.len(), 2);
        assert_eq!(
            source_path(DumpKind::Config, &configs[1]),
            Path::new("/corpus/B.cfg")
        );
    }
}
