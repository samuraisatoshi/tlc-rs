//! A conferência que o programa faz antes de imprimir um texto: o hash do conjunto e o do tópico contra o manifesto. Se algum não bate, o texto não é impresso.

use std::fmt;

use crate::corpus::Corpus;
use crate::manifest::{Manifest, CORPUS_ROW};
use crate::sha256::sha256_hex;

/// Por que um texto não pode ser impresso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tamper {
    /// O conjunto ou o manifesto não têm a forma esperada.
    Malformed(String),
    /// O manifesto não tem a linha de um tópico (ou a do conjunto).
    MissingRow(String),
    /// O hash do conjunto de textos não é o do manifesto.
    Corpus { expected: String, found: String },
    /// O hash de um tópico não é o do manifesto.
    Topic {
        topic: String,
        expected: String,
        found: String,
    },
}

impl fmt::Display for Tamper {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tamper::Malformed(reason) => write!(formatter, "the help texts are malformed: {reason}"),
            Tamper::MissingRow(topic) => {
                write!(formatter, "the seal manifest has no row for {topic}")
            }
            Tamper::Corpus { expected, found } => write!(
                formatter,
                "the help texts do not match their seal (expected sha256:{expected}, found sha256:{found})"
            ),
            Tamper::Topic {
                topic,
                expected,
                found,
            } => write!(
                formatter,
                "the help text of {topic} does not match its seal (expected sha256:{expected}, found sha256:{found})"
            ),
        }
    }
}

/// O conjunto de textos que passou na conferência do hash inteiro.
#[derive(Debug, Clone)]
pub struct Verified {
    corpus: Corpus,
    manifest: Manifest,
    corpus_digest: String,
}

/// Um tópico que passou na conferência, pronto para imprimir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sealed {
    pub topic: String,
    pub text: String,
    pub digest: String,
    pub corpus_digest: String,
}

/// Confere o hash do arquivo de textos inteiro contra a linha `*` do manifesto e lê os tópicos.
pub fn verify(source: &str, manifest: &str) -> Result<Verified, Tamper> {
    let manifest = Manifest::parse(manifest).map_err(Tamper::Malformed)?;
    let expected = manifest
        .row(CORPUS_ROW)
        .ok_or_else(|| Tamper::MissingRow(CORPUS_ROW.to_string()))?
        .sha256
        .clone();
    let found = sha256_hex(source.as_bytes());
    if found != expected {
        return Err(Tamper::Corpus { expected, found });
    }
    let corpus = Corpus::parse(source).map_err(Tamper::Malformed)?;
    Ok(Verified {
        corpus,
        manifest,
        corpus_digest: found,
    })
}

impl Verified {
    pub fn corpus(&self) -> &Corpus {
        &self.corpus
    }

    /// O tópico (ou apelido) conferido; `None` se não existe.
    pub fn seal(&self, name: &str) -> Result<Option<Sealed>, Tamper> {
        let Some(topic) = self.corpus.topic(name) else {
            return Ok(None);
        };
        let expected = self
            .manifest
            .row(&topic.name)
            .ok_or_else(|| Tamper::MissingRow(topic.name.clone()))?
            .sha256
            .clone();
        let found = sha256_hex(topic.text.as_bytes());
        if found != expected {
            return Err(Tamper::Topic {
                topic: topic.name.clone(),
                expected,
                found,
            });
        }
        Ok(Some(Sealed {
            topic: topic.name.clone(),
            text: topic.text.clone(),
            digest: found,
            corpus_digest: self.corpus_digest.clone(),
        }))
    }
}

impl Sealed {
    /// A linha do selo, a última do que se imprime: o hash é o do texto acima dela, que ela não
    /// inclui.
    pub fn seal_line(&self, release: &str) -> String {
        format!(
            "seal: sha256:{} topic:{} corpus:sha256:{} release:{release}",
            self.digest, self.topic, self.corpus_digest
        )
    }

    /// O que o programa imprime: o texto e a linha do selo.
    pub fn output(&self, release: &str) -> String {
        format!("{}{}\n", self.text, self.seal_line(release))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "@topic general\nhello\n@topic -x\nx text\n@alias --xx -x\n";

    fn manifest_of(source: &str) -> String {
        Manifest::seal(source, &Corpus::parse(source).unwrap()).render()
    }

    #[test]
    fn an_untouched_corpus_seals_every_topic_and_alias() {
        let verified = verify(SOURCE, &manifest_of(SOURCE)).unwrap();
        let sealed = verified.seal("--xx").unwrap().unwrap();
        assert_eq!(sealed.topic, "-x");
        assert_eq!(sealed.text, "x text\n");
        assert_eq!(sealed.digest, sha256_hex(b"x text\n"));
        assert_eq!(sealed.corpus_digest, sha256_hex(SOURCE.as_bytes()));
        assert!(verified.seal("nothing").unwrap().is_none());
    }

    #[test]
    fn the_output_is_the_text_then_one_seal_line_whose_hash_covers_only_the_text() {
        let verified = verify(SOURCE, &manifest_of(SOURCE)).unwrap();
        let output = verified
            .seal("general")
            .unwrap()
            .unwrap()
            .output("tlc-rs 0.1.0");
        let (text, line) = output.split_at(output.len() - output.lines().last().unwrap().len() - 1);
        assert_eq!(text, "hello\n");
        assert!(line.starts_with(&format!(
            "seal: sha256:{} topic:general ",
            sha256_hex(text.as_bytes())
        )));
        assert!(line.ends_with("release:tlc-rs 0.1.0\n"));
        assert_eq!(output.matches('\n').count(), 2);
    }

    #[test]
    fn one_changed_byte_in_the_corpus_is_caught_before_any_topic_is_read() {
        let manifest = manifest_of(SOURCE);
        let edited = SOURCE.replace("hello", "hellp");
        match verify(&edited, &manifest) {
            Err(Tamper::Corpus { expected, found }) => {
                assert_eq!(expected, sha256_hex(SOURCE.as_bytes()));
                assert_eq!(found, sha256_hex(edited.as_bytes()));
            }
            other => panic!("esperava Tamper::Corpus, veio {other:?}"),
        }
    }

    #[test]
    fn a_manifest_that_disagrees_with_a_topic_is_caught_even_if_the_corpus_row_matches() {
        let manifest = manifest_of(SOURCE).replace(&sha256_hex(b"hello\n"), &"0".repeat(64));
        let verified = verify(SOURCE, &manifest).expect("a linha do conjunto bate");
        assert!(matches!(
            verified.seal("general"),
            Err(Tamper::Topic { ref topic, .. }) if topic == "general"
        ));
        assert!(
            verified.seal("-x").unwrap().is_some(),
            "os outros tópicos seguem"
        );
    }

    #[test]
    fn a_missing_or_malformed_manifest_never_prints() {
        assert!(matches!(
            verify(SOURCE, "garbage"),
            Err(Tamper::Malformed(_))
        ));
        let no_corpus_row = "topic\tbytes\tsha256\n";
        assert!(matches!(
            verify(SOURCE, no_corpus_row),
            Err(Tamper::MissingRow(_))
        ));
        let source = "@topic a\nx\n";
        let manifest = manifest_of(source);
        let without_topic: String = manifest
            .lines()
            .filter(|l| !l.starts_with("a\t"))
            .map(|l| format!("{l}\n"))
            .collect();
        let verified = verify(source, &without_topic).unwrap();
        assert!(matches!(verified.seal("a"), Err(Tamper::MissingRow(_))));
    }

    #[test]
    fn the_messages_name_the_expected_and_found_hashes() {
        let error = Tamper::Corpus {
            expected: "e".repeat(64),
            found: "f".repeat(64),
        };
        let text = error.to_string();
        assert!(text.contains(&format!("expected sha256:{}", "e".repeat(64))));
        assert!(text.contains(&format!("found sha256:{}", "f".repeat(64))));
    }
}
