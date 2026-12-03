//! O manifesto dos hashes: uma linha por tópico (e a linha `*` do conjunto inteiro), em TSV. É o que o `xtask` gera e o que o programa e a conferência de fora comparam com os textos.

use crate::corpus::Corpus;
use crate::sha256::sha256_hex;

/// O nome da linha do conjunto inteiro: o hash dos bytes do arquivo de textos.
pub const CORPUS_ROW: &str = "*";

const HEADER: &str = "topic\tbytes\tsha256";

/// Uma linha do manifesto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub topic: String,
    pub bytes: usize,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    rows: Vec<Row>,
}

impl Manifest {
    /// O manifesto dos textos de `source` (o arquivo inteiro) já lidos em `corpus`.
    pub fn seal(source: &str, corpus: &Corpus) -> Manifest {
        let mut rows = vec![Row {
            topic: CORPUS_ROW.to_string(),
            bytes: source.len(),
            sha256: sha256_hex(source.as_bytes()),
        }];
        rows.extend(corpus.topics().iter().map(|topic| Row {
            topic: topic.name.clone(),
            bytes: topic.text.len(),
            sha256: sha256_hex(topic.text.as_bytes()),
        }));
        Manifest { rows }
    }

    /// O texto do manifesto, com o cabeçalho.
    pub fn render(&self) -> String {
        let mut text = format!("{HEADER}\n");
        for row in &self.rows {
            text.push_str(&format!("{}\t{}\t{}\n", row.topic, row.bytes, row.sha256));
        }
        text
    }

    /// Lê um manifesto; a forma é rígida (cabeçalho, três colunas, hash de 64 hexadecimais).
    pub fn parse(text: &str) -> Result<Manifest, String> {
        let mut lines = text.lines();
        if lines.next() != Some(HEADER) {
            return Err("the manifest header is not `topic<TAB>bytes<TAB>sha256`".to_string());
        }
        let mut rows: Vec<Row> = Vec::new();
        for (index, line) in lines.enumerate() {
            let number = index + 2;
            let fields: Vec<&str> = line.split('\t').collect();
            let [topic, bytes, sha256] = fields[..] else {
                return Err(format!("manifest line {number}: three columns expected"));
            };
            let bytes = bytes
                .parse::<usize>()
                .map_err(|_| format!("manifest line {number}: `{bytes}` is not a size"))?;
            let hexadecimal = sha256.len() == 64
                && sha256
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
            if !hexadecimal || topic.is_empty() {
                return Err(format!("manifest line {number}: malformed topic or hash"));
            }
            if rows.iter().any(|row| row.topic == topic) {
                return Err(format!("manifest line {number}: {topic} appears twice"));
            }
            rows.push(Row {
                topic: topic.to_string(),
                bytes,
                sha256: sha256.to_string(),
            });
        }
        Ok(Manifest { rows })
    }

    pub fn row(&self, topic: &str) -> Option<&Row> {
        self.rows.iter().find(|row| row.topic == topic)
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "@topic a\nalpha\n@topic b\nbeta\n";

    #[test]
    fn the_manifest_has_the_corpus_row_then_one_row_per_topic() {
        let corpus = Corpus::parse(SOURCE).unwrap();
        let manifest = Manifest::seal(SOURCE, &corpus);
        let names: Vec<&str> = manifest.rows().iter().map(|r| r.topic.as_str()).collect();
        assert_eq!(names, ["*", "a", "b"]);
        assert_eq!(
            manifest.row("*").unwrap().sha256,
            sha256_hex(SOURCE.as_bytes())
        );
        assert_eq!(manifest.row("a").unwrap().sha256, sha256_hex(b"alpha\n"));
        assert_eq!(manifest.row("b").unwrap().bytes, 5);
    }

    #[test]
    fn a_rendered_manifest_reads_back_equal() {
        let corpus = Corpus::parse(SOURCE).unwrap();
        let manifest = Manifest::seal(SOURCE, &corpus);
        assert_eq!(Manifest::parse(&manifest.render()).unwrap(), manifest);
    }

    #[test]
    fn a_malformed_manifest_is_refused() {
        let hash = "0".repeat(64);
        for (text, part) in [
            ("nope\n".to_string(), "header"),
            (format!("{HEADER}\na\t1\n"), "three columns"),
            (format!("{HEADER}\na\tx\t{hash}\n"), "not a size"),
            (format!("{HEADER}\na\t1\t{}\n", "g".repeat(64)), "malformed"),
            (format!("{HEADER}\na\t1\t{}\n", "0".repeat(63)), "malformed"),
            (format!("{HEADER}\na\t1\t{}\n", "A".repeat(64)), "malformed"),
            (format!("{HEADER}\na\t1\t{hash}\na\t1\t{hash}\n"), "twice"),
        ] {
            let error = Manifest::parse(&text).unwrap_err();
            assert!(error.contains(part), "{text:?}: {error}");
        }
    }
}
