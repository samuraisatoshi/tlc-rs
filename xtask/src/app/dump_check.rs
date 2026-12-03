//! Caso de uso: comparar, arquivo a arquivo, o dump da implementação nova com o do oráculo. A
//! paridade do léxico (tokens) e do leitor de configuração (`.cfg`) é medida aqui.
//!
//! O gabarito vem de duas formas: os dumps do oráculo (linha a linha, com o primeiro ponto de
//! divergência) ou o manifesto (`id`, número de linhas e SHA-256 de cada dump), que dispensa o
//! Java e os dumps e é o que fica versionado.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::dump_cases::{cfg_path, discover, source_path};
use super::selection;
use crate::domain::dump::{dump_file_name, DumpKind};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::{CorpusSource, DumpProducer, TextDigest, TextReader};

pub struct DumpCheck<'a> {
    pub corpus: &'a dyn CorpusSource,
    pub texts: &'a dyn TextReader,
    pub producer: &'a dyn DumpProducer,
    pub digest: &'a dyn TextDigest,
}

/// De onde vem o que a implementação nova deve produzir.
#[derive(Debug, Clone)]
pub enum Expected {
    /// A pasta com um dump do oráculo por arquivo.
    Dumps(PathBuf),
    /// O manifesto TSV: `id`, `lines`, `sha256`, com cabeçalho.
    Manifest(PathBuf),
}

pub struct DumpCheckPlan {
    pub kind: DumpKind,
    pub corpus_root: PathBuf,
    pub expected: Expected,
    pub filter: Option<String>,
    pub limit: Option<usize>,
    /// Um manifesto TSV que diz quais casos comparar (a primeira coluna): os outros ficam de fora,
    /// sem linha no relatório. A régua da busca só compara os pares que o censo manda comparar.
    pub restrict_to: Option<PathBuf>,
    /// Um TSV `id<TAB>motivo` com os casos que dependem de algo que a implementação nova não faz
    /// (PlusCal, override Java). Eles não são comparados e o motivo sai no relatório, para o
    /// vermelho não ser lido como divergência da implementação.
    pub excluded: Option<PathBuf>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Equal,
    /// A primeira linha em que os dumps divergem (a partir de 1).
    Different {
        line: usize,
        expected: String,
        actual: String,
    },
    /// Com o manifesto só há o hash: o dump novo não tem o SHA-256 esperado.
    HashDiffers {
        expected: String,
        actual: String,
    },
    /// O gabarito do arquivo não pôde ser lido, ou o manifesto não o lista: o motivo.
    NoExpectation(String),
    /// O caso depende de algo que não está implementado: o motivo (e o card que o remove).
    Excluded(String),
}

#[derive(Debug)]
pub struct Row {
    pub id: String,
    pub outcome: Outcome,
}

#[derive(Debug)]
pub struct DumpReport {
    pub kind: DumpKind,
    pub rows: Vec<Row>,
}

impl DumpReport {
    /// Verdadeiro quando não há divergência entre os casos **comparados**; os excluídos com motivo
    /// não contam, mas o relatório os mostra.
    pub fn all_equal(&self) -> bool {
        let compared: Vec<&Row> = self
            .rows
            .iter()
            .filter(|row| !matches!(row.outcome, Outcome::Excluded(_)))
            .collect();
        !compared.is_empty() && compared.iter().all(|row| row.outcome == Outcome::Equal)
    }
}

impl DumpCheck<'_> {
    pub fn execute(&self, plan: &DumpCheckPlan) -> Result<DumpReport> {
        let mut cases = discover(self.corpus, plan.kind, &plan.corpus_root)?;
        if let Some(path) = &plan.restrict_to {
            let listed = parse_manifest(&self.texts.read_text(path)?)?;
            cases.retain(|case| listed.contains_key(&case.id));
        }
        let cases = selection::select(cases, plan.filter.as_deref(), plan.limit);
        let manifest = match &plan.expected {
            Expected::Manifest(path) => Some(parse_manifest(&self.texts.read_text(path)?)?),
            Expected::Dumps(_) => None,
        };
        let excluded = match &plan.excluded {
            Some(path) => Some(parse_exclusions(&self.texts.read_text(path)?)?),
            None => None,
        };
        let mut rows = Vec::with_capacity(cases.len());
        for case in &cases {
            if let Some(reasons) = &excluded {
                if let Some(reason) = reasons.get(&case.id) {
                    rows.push(Row {
                        id: case.id.clone(),
                        outcome: Outcome::Excluded(reason.clone()),
                    });
                    continue;
                }
            }
            let path = source_path(plan.kind, case);
            let source = self.texts.read_text(&path)?;
            let actual = match cfg_path(plan.kind, case) {
                Some(cfg) => self.producer.dump_of_pair(&path, &cfg, &source),
                None => self.producer.dump_of_file(&path, &source),
            };
            let outcome = match (&plan.expected, &manifest) {
                (Expected::Dumps(dir), _) => {
                    let file = dir.join(dump_file_name(plan.kind, &case.id));
                    match self.texts.read_text(&file) {
                        Ok(expected) => compare(&expected, &actual),
                        Err(error) => Outcome::NoExpectation(error.to_string()),
                    }
                }
                (Expected::Manifest(_), Some(entries)) => match entries.get(&case.id) {
                    None => Outcome::NoExpectation("o arquivo não está no manifesto".to_string()),
                    Some(expected) => {
                        let actual = self.digest.sha256_hex_of_text(&actual);
                        if *expected == actual {
                            Outcome::Equal
                        } else {
                            Outcome::HashDiffers {
                                expected: expected.clone(),
                                actual,
                            }
                        }
                    }
                },
                (Expected::Manifest(_), None) => unreachable!("o manifesto foi lido acima"),
            };
            rows.push(Row {
                id: case.id.clone(),
                outcome,
            });
        }
        Ok(DumpReport {
            kind: plan.kind,
            rows,
        })
    }
}

/// `id` -> SHA-256 de cada linha do manifesto; o cabeçalho e as linhas vazias são ignorados.
fn parse_manifest(text: &str) -> Result<HashMap<String, String>> {
    let mut entries = HashMap::new();
    for (index, line) in text.lines().enumerate().skip(1) {
        if line.is_empty() {
            continue;
        }
        let columns: Vec<&str> = line.split('\t').collect();
        let [id, _lines, sha256, ..] = columns[..] else {
            return Err(XtaskError::Corpus(format!(
                "manifesto: a linha {} não tem as colunas id, lines e sha256",
                index + 1
            )));
        };
        if entries.insert(id.to_string(), sha256.to_string()).is_some() {
            return Err(XtaskError::Corpus(format!(
                "manifesto: o id {id} aparece duas vezes"
            )));
        }
    }
    Ok(entries)
}

/// `id` -> motivo, do TSV `id<TAB>motivo`; o cabeçalho, as linhas vazias e as começadas por `#`
/// são ignorados.
fn parse_exclusions(text: &str) -> Result<HashMap<String, String>> {
    let mut entries = HashMap::new();
    for (index, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') || (index == 0 && line.starts_with("id\t")) {
            continue;
        }
        let columns: Vec<&str> = line.split('\t').collect();
        let [id, reason, ..] = columns[..] else {
            return Err(XtaskError::Corpus(format!(
                "exclusões: a linha {} não tem as colunas id e motivo",
                index + 1
            )));
        };
        if reason.trim().is_empty() {
            return Err(XtaskError::Corpus(format!(
                "exclusões: o caso {id} ficou sem motivo"
            )));
        }
        if entries.insert(id.to_string(), reason.to_string()).is_some() {
            return Err(XtaskError::Corpus(format!(
                "exclusões: o id {id} aparece duas vezes"
            )));
        }
    }
    Ok(entries)
}

fn compare(expected: &str, actual: &str) -> Outcome {
    let mut expected_lines = expected.lines();
    let mut actual_lines = actual.lines();
    for line in 1.. {
        match (expected_lines.next(), actual_lines.next()) {
            (None, None) => return Outcome::Equal,
            (left, right) if left == right => {}
            (left, right) => {
                return Outcome::Different {
                    line,
                    expected: left.unwrap_or("(fim do dump)").to_string(),
                    actual: right.unwrap_or("(fim do dump)").to_string(),
                }
            }
        }
    }
    unreachable!("o laço só sai por `return`")
}

/// O relatório em texto: as contagens e, para cada arquivo que diverge, o que se sabe da divergência.
pub fn render(report: &DumpReport, source: &Path) -> String {
    let excluded: Vec<&Row> = report
        .rows
        .iter()
        .filter(|r| matches!(r.outcome, Outcome::Excluded(_)))
        .collect();
    let total = report.rows.len() - excluded.len();
    let equal = report
        .rows
        .iter()
        .filter(|r| r.outcome == Outcome::Equal)
        .count();
    let mut out = format!(
        "# Paridade ({}) (gabarito: {})\n\n",
        report.kind.label(),
        source.display()
    );
    out.push_str(&format!(
        "Arquivos comparados: {total} | iguais: {equal} | diferentes ou sem gabarito: {} | excluídos com motivo: {}\n",
        total - equal,
        excluded.len()
    ));
    for row in &excluded {
        if let Outcome::Excluded(reason) = &row.outcome {
            out.push_str(&format!("\n- {}: excluído ({reason})\n", row.id));
        }
    }
    for row in &report.rows {
        match &row.outcome {
            Outcome::Equal => {}
            Outcome::Different { line, expected, actual } => out.push_str(&format!(
                "\n- {}: diverge na linha {line} do dump\n    oráculo: {expected}\n    novo:    {actual}\n",
                row.id
            )),
            Outcome::HashDiffers { expected, actual } => out.push_str(&format!(
                "\n- {}: SHA-256 do dump diverge\n    esperado: {expected}\n    novo:     {actual}\n    (rode com --dumps para ver a primeira linha diferente)\n",
                row.id
            )),
            Outcome::NoExpectation(reason) => {
                out.push_str(&format!("\n- {}: sem gabarito ({reason})\n", row.id));
            }
            // Os excluídos com motivo saem numa seção própria, acima.
            Outcome::Excluded(_) => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::test_support::FakeCorpus;

    /// Um leitor de texto com o conteúdo de cada caminho; o que não está no mapa não existe.
    struct MapText(HashMap<String, String>);

    impl TextReader for MapText {
        fn read_text(&self, path: &Path) -> Result<String> {
            self.0
                .get(path.to_string_lossy().as_ref())
                .cloned()
                .ok_or_else(|| XtaskError::Process(format!("{} não existe", path.display())))
        }
    }

    /// Uma "implementação" que devolve o texto de entrada em maiúsculas.
    struct Shout;

    impl DumpProducer for Shout {
        fn dump_of(&self, text: &str) -> String {
            text.to_uppercase()
        }
    }

    /// Um "hash" que só prefixa o texto, para os testes preverem o resultado.
    struct Prefix;

    impl TextDigest for Prefix {
        fn sha256_hex_of_text(&self, text: &str) -> String {
            format!("h:{text}")
        }
    }

    fn plan(kind: DumpKind, expected: Expected) -> DumpCheckPlan {
        DumpCheckPlan {
            kind,
            corpus_root: PathBuf::from("/corpus"),
            expected,
            filter: None,
            limit: None,
            restrict_to: None,
            excluded: None,
        }
    }

    fn dumps(kind: DumpKind) -> DumpCheckPlan {
        plan(kind, Expected::Dumps(PathBuf::from("/dumps")))
    }

    fn texts(files: &[(&str, &str)]) -> MapText {
        MapText(
            files
                .iter()
                .map(|(p, t)| (p.to_string(), t.to_string()))
                .collect(),
        )
    }

    fn check<'a>(corpus: &'a FakeCorpus, texts: &'a MapText) -> DumpCheck<'a> {
        DumpCheck {
            corpus,
            texts,
            producer: &Shout,
            digest: &Prefix,
        }
    }

    /// Caso excluído com motivo: não é comparado, não conta como divergência e o motivo sai no
    /// relatório (o vermelho não pode ser lido como divergência do avaliador).
    #[test]
    fn a_case_excluded_with_a_reason_is_not_compared_and_is_reported() {
        let corpus = FakeCorpus {
            ids: vec!["A", "B"],
            unpaired: vec![],
        };
        let texts = texts(&[
            ("/corpus/A.tla", "x\n"),
            ("/dumps/A.tokens", "X\n"),
            ("/corpus/B.tla", "y\n"),
            ("/dumps/B.tokens", "outra coisa\n"),
            ("/excluded.tsv", "id\tmotivo\nB\tPlusCal (CD-010)\n"),
        ]);
        let mut plan = dumps(DumpKind::Tokens);
        plan.excluded = Some(PathBuf::from("/excluded.tsv"));
        let report = check(&corpus, &texts).execute(&plan).expect("comparar");
        assert_eq!(report.rows[0].outcome, Outcome::Equal);
        assert_eq!(
            report.rows[1].outcome,
            Outcome::Excluded("PlusCal (CD-010)".to_string())
        );
        assert!(report.all_equal(), "excluído com motivo não é divergência");
        let text = render(&report, Path::new("/dumps"));
        assert!(text.contains("excluídos com motivo: 1"), "{text}");
        assert!(text.contains("B: excluído (PlusCal (CD-010))"), "{text}");
    }

    /// Sem motivo, a exclusão é erro: é o motivo que impede a linha de virar desculpa.
    #[test]
    fn an_exclusion_without_a_reason_is_an_error() {
        let corpus = FakeCorpus {
            ids: vec!["A"],
            unpaired: vec![],
        };
        let texts = texts(&[
            ("/corpus/A.tla", "x\n"),
            ("/dumps/A.tokens", "X\n"),
            ("/excluded.tsv", "A\t\n"),
        ]);
        let mut plan = dumps(DumpKind::Tokens);
        plan.excluded = Some(PathBuf::from("/excluded.tsv"));
        let error = check(&corpus, &texts)
            .execute(&plan)
            .expect_err("sem motivo");
        assert!(format!("{error}").contains("ficou sem motivo"), "{error}");
    }

    #[test]
    fn equal_dumps_are_equal_and_the_first_difference_is_located() {
        let corpus = FakeCorpus {
            ids: vec!["A", "B", "C"],
            unpaired: vec![],
        };
        let texts = texts(&[
            ("/corpus/A.tla", "x\ny\n"),
            ("/dumps/A.tokens", "X\nY\n"),
            ("/corpus/B.tla", "x\ny\nz\n"),
            ("/dumps/B.tokens", "X\nQ\nZ\n"),
            ("/corpus/C.tla", "x\n"),
            ("/dumps/C.tokens", "X\nextra\n"),
        ]);
        let report = check(&corpus, &texts)
            .execute(&dumps(DumpKind::Tokens))
            .expect("comparar");
        assert_eq!(report.rows[0].outcome, Outcome::Equal);
        assert_eq!(
            report.rows[1].outcome,
            Outcome::Different {
                line: 2,
                expected: "Q".to_string(),
                actual: "Y".to_string()
            }
        );
        assert_eq!(
            report.rows[2].outcome,
            Outcome::Different {
                line: 2,
                expected: "extra".to_string(),
                actual: "(fim do dump)".to_string()
            }
        );
        assert!(!report.all_equal());
    }

    #[test]
    fn the_config_kind_reads_cfg_files_and_cfgdump_files() {
        let corpus = FakeCorpus {
            ids: vec!["A"],
            unpaired: vec![],
        };
        let texts = texts(&[("/corpus/A.cfg", "init"), ("/dumps/A.cfgdump", "INIT")]);
        let report = check(&corpus, &texts)
            .execute(&dumps(DumpKind::Config))
            .expect("comparar");
        assert!(report.all_equal(), "{report:?}");
    }

    #[test]
    fn a_missing_oracle_dump_is_reported_and_not_hidden() {
        let corpus = FakeCorpus {
            ids: vec!["A"],
            unpaired: vec![],
        };
        let texts = texts(&[("/corpus/A.tla", "x")]);
        let report = check(&corpus, &texts)
            .execute(&dumps(DumpKind::Tokens))
            .expect("comparar");
        assert!(matches!(report.rows[0].outcome, Outcome::NoExpectation(_)));
        assert!(render(&report, Path::new("/dumps")).contains("sem gabarito"));
    }

    #[test]
    fn an_unreadable_source_is_an_error() {
        let corpus = FakeCorpus {
            ids: vec!["A"],
            unpaired: vec![],
        };
        let texts = texts(&[]);
        assert!(check(&corpus, &texts)
            .execute(&dumps(DumpKind::Tokens))
            .is_err());
    }

    #[test]
    fn the_manifest_compares_hashes_and_flags_unlisted_files() {
        let corpus = FakeCorpus {
            ids: vec!["A", "B", "C"],
            unpaired: vec![],
        };
        let texts = texts(&[
            ("/corpus/A.tla", "x"),
            ("/corpus/B.tla", "y"),
            ("/corpus/C.tla", "z"),
            (
                "/golden/manifest.tsv",
                "id\tlines\tsha256\nA\t1\th:X\nB\t1\th:outro\n",
            ),
        ]);
        let expected = Expected::Manifest(PathBuf::from("/golden/manifest.tsv"));
        let report = check(&corpus, &texts)
            .execute(&plan(DumpKind::Tokens, expected))
            .expect("comparar");
        assert_eq!(report.rows[0].outcome, Outcome::Equal);
        assert_eq!(
            report.rows[1].outcome,
            Outcome::HashDiffers {
                expected: "h:outro".to_string(),
                actual: "h:Y".to_string()
            }
        );
        assert!(
            matches!(&report.rows[2].outcome, Outcome::NoExpectation(r) if r.contains("manifesto"))
        );
        let text = render(&report, Path::new("/golden/manifest.tsv"));
        assert!(text.contains("- B: SHA-256 do dump diverge"));
        assert!(text.contains("- C: sem gabarito (o arquivo não está no manifesto)"));
    }

    #[test]
    fn a_malformed_or_duplicated_manifest_is_an_error() {
        let corpus = FakeCorpus {
            ids: vec!["A"],
            unpaired: vec![],
        };
        for manifest in [
            "id\tlines\tsha256\nA\t1\n",
            "id\tlines\tsha256\nA\t1\th\nA\t1\tg\n",
        ] {
            let texts = texts(&[("/corpus/A.tla", "x"), ("/m.tsv", manifest)]);
            let expected = Expected::Manifest(PathBuf::from("/m.tsv"));
            let result = check(&corpus, &texts).execute(&plan(DumpKind::Tokens, expected));
            assert!(result.is_err(), "{manifest:?}");
        }
    }

    #[test]
    fn an_empty_report_is_never_all_equal() {
        assert!(!DumpReport {
            kind: DumpKind::Tokens,
            rows: vec![]
        }
        .all_equal());
    }

    #[test]
    fn the_rendering_names_the_kind_and_lists_the_divergences_with_both_lines() {
        let report = DumpReport {
            kind: DumpKind::Config,
            rows: vec![
                Row {
                    id: "ok".to_string(),
                    outcome: Outcome::Equal,
                },
                Row {
                    id: "bad".to_string(),
                    outcome: Outcome::Different {
                        line: 7,
                        expected: "init\tA".to_string(),
                        actual: "init\tB".to_string(),
                    },
                },
            ],
        };
        let text = render(&report, Path::new("/dumps"));
        assert!(text.starts_with("# Paridade (configuração)"));
        assert!(text.contains("Arquivos comparados: 2 | iguais: 1 | diferentes ou sem gabarito: 1"));
        assert!(text.contains("- bad: diverge na linha 7 do dump"));
        assert!(text.contains("oráculo: init\tA"));
    }
}
