//! Casos do corpus: um par `.tla` + `.cfg` da mesma pasta.

use std::path::PathBuf;

/// Como o `.cfg` foi pareado ao `.tla`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pairing {
    /// Mesmo nome-base.
    SameName,
    /// O `.tla` de maior nome-base que é prefixo do `.cfg`.
    Prefix,
    /// A pasta tem um único `.tla`, então o par é inequívoco.
    SoleTla,
}

impl Pairing {
    pub fn label(self) -> &'static str {
        match self {
            Pairing::SameName => "same-name",
            Pairing::Prefix => "prefix",
            Pairing::SoleTla => "sole-tla",
        }
    }

    pub fn parse(label: &str) -> Option<Self> {
        match label {
            "same-name" => Some(Pairing::SameName),
            "prefix" => Some(Pairing::Prefix),
            "sole-tla" => Some(Pairing::SoleTla),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SpecCase {
    /// Caminho relativo do `.cfg` sem extensão, com `/` (ex.: `suite/Foo`).
    pub id: String,
    /// Pasta original da spec no corpus.
    pub dir: PathBuf,
    pub tla: String,
    /// Vazio quando a ferramenta não usa `.cfg`: o SANY roda só sobre o `.tla`. Use `cfg_name`.
    pub cfg: String,
    pub pairing: Pairing,
}

impl SpecCase {
    /// Nome seguro para pastas de artefatos.
    pub fn slug(&self) -> String {
        slug_of(&self.id)
    }

    /// O `.cfg` do caso, ou `None` quando a ferramenta não usa um (o SANY).
    pub fn cfg_name(&self) -> Option<&str> {
        Some(self.cfg.as_str()).filter(|name| !name.is_empty())
    }
}

pub fn slug_of(id: &str) -> String {
    id.replace('/', "__")
}

/// `.cfg` para o qual nenhum `.tla` pôde ser pareado na mesma pasta.
#[derive(Debug, Clone)]
pub struct UnpairedCfg {
    pub id: String,
}

#[derive(Debug, Default)]
pub struct Corpus {
    pub cases: Vec<SpecCase>,
    pub unpaired: Vec<UnpairedCfg>,
    /// Grupos de spec que a descoberta descarta por decisão do dono (ver `SKIPPED_GROUPS`).
    pub skipped: Vec<String>,
}

/// Grupos do corpus que **não** entram nas réguas: o nome das specs de `CodePlexBug08` carrega
/// uma sigla que o dono pediu para não constar em nenhum arquivo do projeto. Excluir o grupo é a
/// única forma de não medir sem escrever o nome da spec em manifesto, código ou teste.
pub const SKIPPED_GROUPS: &[&str] = &["CodePlexBug08"];

impl Corpus {
    /// Verdadeiro quando o id pertence a um grupo fora das réguas.
    pub fn is_skipped(id: &str) -> bool {
        SKIPPED_GROUPS
            .iter()
            .any(|group| id == *group || id.starts_with(&format!("{group}/")))
    }

    /// Descarta os grupos fora das réguas, guardando os ids para o relatório.
    pub fn drop_skipped(&mut self) {
        let mut skipped = Vec::new();
        self.cases.retain(|case| {
            let fora = Self::is_skipped(&case.id);
            if fora {
                skipped.push(case.id.clone());
            }
            !fora
        });
        self.unpaired.retain(|case| !Self::is_skipped(&case.id));
        self.skipped = skipped;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn caso(id: &str) -> SpecCase {
        SpecCase {
            id: id.to_string(),
            dir: std::path::PathBuf::from("/tmp"),
            tla: "x.tla".into(),
            cfg: "x.cfg".into(),
            pairing: Pairing::SameName,
        }
    }

    #[test]
    fn a_skipped_group_leaves_the_corpus_and_is_reported() {
        let mut corpus = Corpus {
            skipped: Vec::new(),
            cases: vec![caso("CodePlexBug08/variante"), caso("Outro/Foo")],
            unpaired: vec![UnpairedCfg {
                id: "CodePlexBug08/orfa".into(),
            }],
        };
        corpus.drop_skipped();
        assert_eq!(corpus.cases.len(), 1);
        assert_eq!(corpus.cases[0].id, "Outro/Foo");
        assert_eq!(corpus.skipped, vec!["CodePlexBug08/variante".to_string()]);
        assert!(corpus.unpaired.is_empty(), "orfa do grupo tambem sai");
    }

    #[test]
    fn is_skipped_matches_the_group_and_its_children_only() {
        assert!(Corpus::is_skipped("CodePlexBug08"));
        assert!(Corpus::is_skipped("CodePlexBug08/variante"));
        assert!(!Corpus::is_skipped("CodePlexBug080/variante"));
        assert!(!Corpus::is_skipped("Outro/CodePlexBug08"));
    }

    #[test]
    fn pairing_labels_round_trip() {
        for pairing in [Pairing::SameName, Pairing::Prefix, Pairing::SoleTla] {
            assert_eq!(Pairing::parse(pairing.label()), Some(pairing));
        }
        assert_eq!(Pairing::parse("outro"), None);
    }

    #[test]
    fn slug_replaces_path_separators() {
        assert_eq!(slug_of("suite/sub/Foo"), "suite__sub__Foo");
    }
}
