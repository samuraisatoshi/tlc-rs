//! O caso de uso do diagnóstico (card CD-TLARS-054): mede cada item pelas portas e devolve o
//! veredito com o remédio. Nenhuma falta interrompe o diagnóstico — cada uma vira um item —, e é
//! isso que torna o `doctor` útil: quem falta o jar precisa ver também o java e o corpus.

use std::path::{Path, PathBuf};

use crate::domain::doctor::{corpus_detail, is_pinned_sha, jar_detail, DoctorItem, DoctorReport};
use crate::domain::ports::{CorpusSource, FileHasher, FileProbe, JavaProbe};
use crate::domain::run::PINNED_JAR_SHA256;

/// O que conferir: o java, os candidatos a jar (na ordem), os dois corpus e o binário.
#[derive(Debug, Clone)]
pub struct DoctorRequest {
    pub java: String,
    /// O primeiro candidato que existir é o jar conferido; mais de um é a busca no lugar padrão.
    pub jar_candidates: Vec<PathBuf>,
    pub corpus: PathBuf,
    pub bench_corpus: PathBuf,
    /// Opcional: ausente, só avisa.
    pub binary: PathBuf,
}

const REMEDY_JAVA: &str = "instale um JDK 17+ e ponha o java no PATH (brew install openjdk)";
const REMEDY_JAR: &str =
    "rode `cargo xtask fetch-oracle` (CD-TLARS-054-T02) ou aponte o jar pinado com --jar";
const REMEDY_CORPUS: &str =
    "git clone --depth 1 --branch v1.7.4 https://github.com/tlaplus/tlaplus .refs/tlaplus-v1.7.4";
const REMEDY_BENCH: &str =
    "rode `cargo xtask fetch-oracle`, que clona o segundo corpus no commit pinado, ou clone \
     https://github.com/tlaplus/Examples em benchmark/tlaplus-examples";
const REMEDY_BINARY: &str = "cargo build --release";

pub struct Doctor<'a> {
    pub hasher: &'a dyn FileHasher,
    pub files: &'a dyn FileProbe,
    pub java: &'a dyn JavaProbe,
    pub corpus: &'a dyn CorpusSource,
}

impl Doctor<'_> {
    pub fn diagnose(&self, request: &DoctorRequest) -> DoctorReport {
        DoctorReport {
            items: vec![
                self.java_item(&request.java),
                self.jar_item(&request.jar_candidates),
                self.corpus_item("corpus", &request.corpus, REMEDY_CORPUS),
                self.corpus_item("corpus de benchmark", &request.bench_corpus, REMEDY_BENCH),
                self.binary_item(&request.binary),
            ],
        }
    }

    /// A versão que o `java` reporta: é a que as réguas usam (`java -cp <jar>`).
    fn java_item(&self, java: &str) -> DoctorItem {
        match self.java.version(java) {
            Ok(version) => DoctorItem::ok("java", version),
            Err(error) => DoctorItem::missing("java", error.to_string(), REMEDY_JAVA),
        }
    }

    /// O primeiro candidato que existe, com o SHA-256 que ele tem: o pinado reprova, outro hash não.
    fn jar_item(&self, candidates: &[PathBuf]) -> DoctorItem {
        let Some(path) = candidates.iter().find(|path| self.files.is_file(path)) else {
            return DoctorItem::missing("jar", absent_jar(candidates), REMEDY_JAR);
        };
        match self.hasher.sha256_hex(path) {
            Ok(actual) => {
                let detail = jar_detail(path, &actual, PINNED_JAR_SHA256);
                if is_pinned_sha(&actual) {
                    DoctorItem::ok("jar", detail)
                } else {
                    DoctorItem::missing("jar", detail, REMEDY_JAR)
                }
            }
            Err(error) => {
                DoctorItem::missing("jar", format!("{}: {error}", path.display()), REMEDY_JAR)
            }
        }
    }

    /// A pasta do corpus, com as contagens: um corpus vazio é tão inútil quanto um ausente.
    fn corpus_item(&self, name: &'static str, root: &Path, remedy: &str) -> DoctorItem {
        let tla = self
            .corpus
            .discover_tla(root)
            .map(|corpus| corpus.cases.len());
        let cfg = self
            .corpus
            .discover_cfg_files(root)
            .map(|corpus| corpus.cases.len());
        match (tla, cfg) {
            (Ok(tla), Ok(cfg)) if tla > 0 => DoctorItem::ok(name, corpus_detail(root, tla, cfg)),
            (Ok(_), Ok(_)) => DoctorItem::missing(
                name,
                format!("{} está vazio: nenhum .tla", root.display()),
                remedy,
            ),
            (Err(error), _) | (_, Err(error)) => {
                DoctorItem::missing(name, error.to_string(), remedy)
            }
        }
    }

    fn binary_item(&self, binary: &Path) -> DoctorItem {
        if self.files.is_file(binary) {
            DoctorItem::ok("binario", binary.display().to_string())
        } else {
            DoctorItem::advisory(
                "binario",
                format!("{} ausente", binary.display()),
                REMEDY_BINARY,
            )
        }
    }
}

/// Os caminhos procurados, para a falta dizer onde se procurou.
fn absent_jar(candidates: &[PathBuf]) -> String {
    let searched: Vec<String> = candidates
        .iter()
        .map(|path| path.display().to_string())
        .collect();
    match searched.as_slice() {
        [only] => format!("não existe: {only}"),
        many => format!("não existe (procurei em {})", many.join(" e ")),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::app::test_support::FixedHasher;
    use crate::domain::errors::{Result, XtaskError};
    use crate::domain::spec_case::{Corpus, Pairing, SpecCase};

    /// Um SHA-256 que não é o pinado.
    const OTHER: &str = "00ffeec0d6f1f6b7e0a1a1c2d3e4f5061728394a5b6c7d8e9f0a1b2c3d4e5f60";

    struct FixedFiles(&'static [&'static str]);

    impl FileProbe for FixedFiles {
        fn is_file(&self, path: &Path) -> bool {
            self.0.iter().any(|known| path == Path::new(known))
        }
    }

    struct FixedJava(&'static str);

    impl JavaProbe for FixedJava {
        fn version(&self, _java: &str) -> Result<String> {
            Ok(self.0.to_string())
        }
    }

    struct NoJava;

    impl JavaProbe for NoJava {
        fn version(&self, java: &str) -> Result<String> {
            Err(XtaskError::Spawn {
                context: format!("{java} -version"),
                source: std::io::Error::new(std::io::ErrorKind::NotFound, "não encontrado"),
            })
        }
    }

    /// Um corpus que existe e tem N specs.
    struct Counting(usize);

    impl CorpusSource for Counting {
        fn discover(&self, root: &Path) -> Result<Corpus> {
            self.discover_tla(root)
        }

        fn discover_tla(&self, _root: &Path) -> Result<Corpus> {
            let cases = (0..self.0).map(|_| placeholder_case()).collect();
            Ok(Corpus {
                skipped: Vec::new(),
                cases,
                unpaired: Vec::new(),
            })
        }

        fn discover_cfg_files(&self, root: &Path) -> Result<Corpus> {
            self.discover_tla(root)
        }

        fn discover_scripts(&self, root: &Path) -> Result<Corpus> {
            self.discover_tla(root)
        }
    }

    fn placeholder_case() -> SpecCase {
        SpecCase {
            id: String::new(),
            dir: PathBuf::new(),
            tla: String::new(),
            cfg: String::new(),
            pairing: Pairing::SameName,
        }
    }

    /// Um corpus cuja pasta não existe: a porta devolve o erro do corpus.
    struct Absent;

    impl CorpusSource for Absent {
        fn discover(&self, root: &Path) -> Result<Corpus> {
            self.discover_tla(root)
        }

        fn discover_tla(&self, root: &Path) -> Result<Corpus> {
            Err(XtaskError::Corpus(format!(
                "{} não é uma pasta",
                root.display()
            )))
        }

        fn discover_cfg_files(&self, root: &Path) -> Result<Corpus> {
            self.discover_tla(root)
        }

        fn discover_scripts(&self, root: &Path) -> Result<Corpus> {
            self.discover_tla(root)
        }
    }

    fn request() -> DoctorRequest {
        DoctorRequest {
            java: "java".to_string(),
            jar_candidates: vec![PathBuf::from("/jar/tla2tools.jar")],
            corpus: PathBuf::from("/corpus"),
            bench_corpus: PathBuf::from("/bench"),
            binary: PathBuf::from("/bin/tlc-rs"),
        }
    }

    #[test]
    fn a_pinned_jar_a_java_and_a_full_corpus_pass_and_the_binary_is_just_an_ok() {
        let doctor = Doctor {
            hasher: &FixedHasher(PINNED_JAR_SHA256),
            files: &FixedFiles(&["/jar/tla2tools.jar", "/bin/tlc-rs"]),
            java: &FixedJava("openjdk 27.0.1.1"),
            corpus: &Counting(312),
        };
        let report = doctor.diagnose(&request());
        let text = report.text();
        assert!(report.ok(), "{text}");
        assert!(text.contains("openjdk 27.0.1.1"), "{text}");
        assert!(text.contains("/jar/tla2tools.jar"), "{text}");
        assert!(text.contains("com 312 .tla e 312 .cfg"), "{text}");
        assert!(text.contains("binario"), "{text}");
        assert!(!text.contains("falta"), "{text}");
    }

    #[test]
    fn a_jar_with_another_hash_reproves_and_names_the_expected_and_the_obtained_hash() {
        let doctor = Doctor {
            hasher: &FixedHasher(OTHER),
            files: &FixedFiles(&["/jar/tla2tools.jar", "/bin/tlc-rs"]),
            java: &FixedJava("openjdk 27.0.1.1"),
            corpus: &Counting(2),
        };
        let report = doctor.diagnose(&request());
        let text = report.text();
        assert!(!report.ok(), "{text}");
        let names: Vec<&str> = report.missing().iter().map(|item| item.name).collect();
        assert_eq!(names, vec!["jar"]);
        assert!(text.contains(PINNED_JAR_SHA256), "{text}");
        assert!(text.contains(OTHER), "{text}");
        assert!(text.contains("remedio:"), "{text}");
    }

    #[test]
    fn every_missing_item_carries_the_exact_remedy() {
        let doctor = Doctor {
            hasher: &FixedHasher(PINNED_JAR_SHA256),
            files: &FixedFiles(&[]),
            java: &NoJava,
            corpus: &Absent,
        };
        let report = doctor.diagnose(&request());
        let text = report.text();
        assert!(!report.ok(), "{text}");
        let names: Vec<&str> = report.missing().iter().map(|item| item.name).collect();
        assert_eq!(
            names,
            vec!["java", "jar", "corpus", "corpus de benchmark"],
            "{text}"
        );
        for item in report.missing() {
            let remedy = item.remedy.as_deref().expect("todo falta tem remédio");
            assert!(!remedy.is_empty(), "{}", item.name);
            assert!(text.contains(remedy), "{}", item.name);
        }
        assert!(text.contains("não existe: /jar/tla2tools.jar"), "{text}");
        assert!(text.contains("/corpus não é uma pasta"), "{text}");
    }

    #[test]
    fn an_absent_binary_is_only_an_advisory_and_the_report_still_passes() {
        let doctor = Doctor {
            hasher: &FixedHasher(PINNED_JAR_SHA256),
            files: &FixedFiles(&["/jar/tla2tools.jar"]),
            java: &FixedJava("openjdk 27"),
            corpus: &Counting(1),
        };
        let report = doctor.diagnose(&request());
        let text = report.text();
        assert!(report.ok(), "{text}");
        assert!(text.contains("aviso"), "{text}");
        assert!(text.contains("/bin/tlc-rs ausente"), "{text}");
        assert!(!text.contains("falta"), "{text}");
    }

    #[test]
    fn the_first_candidate_that_exists_is_the_jar_that_is_measured() {
        let mut request = request();
        request.jar_candidates = vec![
            PathBuf::from("/a/tla2tools.jar"),
            PathBuf::from("/b/tla2tools.jar"),
        ];
        let doctor = Doctor {
            hasher: &FixedHasher(PINNED_JAR_SHA256),
            files: &FixedFiles(&["/b/tla2tools.jar"]),
            java: &FixedJava("openjdk 27"),
            corpus: &Counting(1),
        };
        let report = doctor.diagnose(&request);
        let text = report.text();
        assert!(report.ok(), "{text}");
        assert!(text.contains("/b/tla2tools.jar"), "{text}");
        assert!(!text.contains("/a/tla2tools.jar"), "{text}");
    }

    #[test]
    fn a_jar_that_exists_but_cannot_be_read_is_a_falta_with_the_io_reason() {
        struct Unreadable;

        impl FileHasher for Unreadable {
            fn sha256_hex(&self, path: &Path) -> Result<String> {
                Err(XtaskError::io(
                    format!("calculando o SHA-256 de {}", path.display()),
                    std::io::Error::new(std::io::ErrorKind::PermissionDenied, "sem permissão"),
                ))
            }
        }

        let doctor = Doctor {
            hasher: &Unreadable,
            files: &FixedFiles(&["/jar/tla2tools.jar"]),
            java: &FixedJava("openjdk 27"),
            corpus: &Counting(1),
        };
        let report = doctor.diagnose(&request());
        let text = report.text();
        assert!(!report.ok(), "{text}");
        assert!(text.contains("sem permissão"), "{text}");
    }

    #[test]
    fn an_empty_corpus_folder_is_a_falta_and_not_an_ok() {
        let doctor = Doctor {
            hasher: &FixedHasher(PINNED_JAR_SHA256),
            files: &FixedFiles(&["/jar/tla2tools.jar"]),
            java: &FixedJava("openjdk 27"),
            corpus: &Counting(0),
        };
        let report = doctor.diagnose(&request());
        let text = report.text();
        assert!(!report.ok(), "{text}");
        assert!(text.contains("está vazio: nenhum .tla"), "{text}");
    }
}
