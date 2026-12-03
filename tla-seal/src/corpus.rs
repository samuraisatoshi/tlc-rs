//! O conjunto de textos: um arquivo com blocos `@topic <nome>`, linhas `@alias <apelido> <tópico>` e linhas `@synonym <termo> <tópico>` (card 028). O texto de um tópico são as linhas do bloco, sem as linhas em branco do fim, com `\n` depois de cada uma. O apelido é outro nome do tópico; o sinônimo é uma palavra que leva ao tópico por busca solta (o mesmo termo em mais de um tópico é ambíguo, de propósito).
//!
//! O formato é estreito de propósito, para o hash ser o mesmo em qualquer máquina: só ASCII imprimível e fim de linha `\n` (nada de `\r`, tabulação ou escapes de terminal), sem espaço no fim da linha.

/// Um tópico: o nome e o texto, exatamente como é impresso antes da linha do selo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Topic {
    pub name: String,
    pub text: String,
}

/// Os tópicos e os apelidos de um arquivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Corpus {
    topics: Vec<Topic>,
    aliases: Vec<(String, String)>,
    synonyms: Vec<(String, String)>,
}

impl Corpus {
    /// Lê o conjunto; qualquer irregularidade do formato é erro, com o número da linha.
    pub fn parse(source: &str) -> Result<Corpus, String> {
        let mut topics: Vec<(String, Vec<&str>)> = Vec::new();
        let mut aliases: Vec<(String, String)> = Vec::new();
        // Os sinônimos com o número da linha, para os erros de depois da leitura.
        let mut synonyms: Vec<(String, String, usize)> = Vec::new();
        // O bloco aberto: um `@alias` o fecha, e o texto que vier depois dele não é de ninguém.
        let mut open: Option<usize> = None;
        for (index, line) in source.split('\n').enumerate() {
            let number = index + 1;
            if let Some(bad) = line.bytes().find(|byte| !(0x20..=0x7e).contains(byte)) {
                // O que sobra depois do último `\n` é uma linha vazia, que passa aqui.
                return Err(format!(
                    "line {number}: byte 0x{bad:02x} is not printable ASCII"
                ));
            }
            if line != line.trim_end() {
                return Err(format!("line {number}: space at the end of the line"));
            }
            if let Some(name) = line.strip_prefix("@topic ") {
                let name = single_word(name, number)?;
                if topics.iter().any(|(known, _)| known == name) {
                    return Err(format!("line {number}: topic {name} is defined twice"));
                }
                topics.push((name.to_string(), Vec::new()));
                open = Some(topics.len() - 1);
            } else if let Some(rest) = line.strip_prefix("@alias ") {
                let mut words = rest.split(' ');
                let (Some(alias), Some(target), None) = (words.next(), words.next(), words.next())
                else {
                    return Err(format!("line {number}: @alias takes an alias and a topic"));
                };
                aliases.push((
                    single_word(alias, number)?.to_string(),
                    single_word(target, number)?.to_string(),
                ));
                open = None;
            } else if let Some(rest) = line.strip_prefix("@synonym ") {
                let mut words = rest.split(' ');
                let (Some(term), Some(target), None) = (words.next(), words.next(), words.next())
                else {
                    return Err(format!("line {number}: @synonym takes a term and a topic"));
                };
                synonyms.push((
                    synonym_term(term, number)?.to_string(),
                    single_word(target, number)?.to_string(),
                    number,
                ));
                open = None;
            } else if line.starts_with('@') {
                return Err(format!("line {number}: unknown directive"));
            } else if let Some(position) = open {
                topics[position].1.push(line);
            } else if !line.is_empty() && !line.starts_with('#') {
                let place = if topics.is_empty() {
                    "before the first @topic"
                } else {
                    "after an @alias or @synonym, outside any topic"
                };
                return Err(format!("line {number}: text {place}"));
            }
        }
        let topics: Vec<Topic> = topics
            .into_iter()
            .map(|(name, mut lines)| {
                while lines.last() == Some(&"") {
                    lines.pop();
                }
                let mut text = lines.join("\n");
                text.push('\n');
                Topic { name, text }
            })
            .collect();
        for (alias, target) in &aliases {
            if !topics.iter().any(|topic| &topic.name == target) {
                return Err(format!("alias {alias}: topic {target} does not exist"));
            }
            if topics.iter().any(|topic| &topic.name == alias) {
                return Err(format!("alias {alias} has the name of a topic"));
            }
        }
        for (position, (alias, _)) in aliases.iter().enumerate() {
            if aliases[..position].iter().any(|(known, _)| known == alias) {
                return Err(format!("alias {alias} is defined twice"));
            }
        }
        for (position, (term, target, number)) in synonyms.iter().enumerate() {
            if !topics.iter().any(|topic| &topic.name == target) {
                return Err(format!(
                    "line {number}: synonym {term}: {target} is not a topic"
                ));
            }
            if topics.iter().any(|topic| &topic.name == term)
                || aliases.iter().any(|(alias, _)| alias == term)
            {
                return Err(format!(
                    "line {number}: synonym {term} has the name of a topic or an alias"
                ));
            }
            if synonyms[..position]
                .iter()
                .any(|(known, known_target, _)| known == term && known_target == target)
            {
                return Err(format!(
                    "line {number}: synonym {term} for {target} is defined twice"
                ));
            }
        }
        let synonyms = synonyms
            .into_iter()
            .map(|(term, target, _)| (term, target))
            .collect();
        Ok(Corpus {
            topics,
            aliases,
            synonyms,
        })
    }

    /// O tópico com esse nome ou apelido.
    pub fn topic(&self, name: &str) -> Option<&Topic> {
        let resolved = self
            .aliases
            .iter()
            .find(|(alias, _)| alias == name)
            .map_or(name, |(_, target)| target.as_str());
        self.topics.iter().find(|topic| topic.name == resolved)
    }

    /// Os tópicos, na ordem do arquivo.
    pub fn topics(&self) -> &[Topic] {
        &self.topics
    }

    /// Os apelidos (apelido, tópico), na ordem do arquivo.
    pub fn aliases(&self) -> &[(String, String)] {
        &self.aliases
    }

    /// Os sinônimos (termo, tópico), na ordem do arquivo; o mesmo termo pode levar a mais de um
    /// tópico.
    pub fn synonyms(&self) -> &[(String, String)] {
        &self.synonyms
    }
}

fn single_word(text: &str, number: usize) -> Result<&str, String> {
    if text.is_empty() || text.contains(' ') {
        return Err(format!("line {number}: a name is one word"));
    }
    Ok(text)
}

/// O termo de um sinônimo: de 2 a 32 caracteres entre `a-z`, `0-9`, `_` e `-`, sem começar por
/// `-` (a busca tira os traços do começo da palavra pedida, então um termo com traço no começo
/// nunca casaria).
fn synonym_term(text: &str, number: usize) -> Result<&str, String> {
    let valid = (2..=32).contains(&text.len())
        && !text.starts_with('-')
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-');
    if valid {
        Ok(text)
    } else {
        Err(format!(
            "line {number}: a synonym is 2 to 32 characters of a-z, 0-9, _ and -, and does not start with -"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "# comentario\n\n@topic general\nfirst line\n\nsecond line\n\n\n@topic -x\nx text\n@alias --xx -x\n";

    #[test]
    fn topics_keep_their_lines_and_drop_the_blank_lines_at_the_end() {
        let corpus = Corpus::parse(SOURCE).unwrap();
        let names: Vec<&str> = corpus.topics().iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["general", "-x"]);
        assert_eq!(
            corpus.topic("general").unwrap().text,
            "first line\n\nsecond line\n"
        );
        assert_eq!(corpus.topic("-x").unwrap().text, "x text\n");
    }

    #[test]
    fn an_alias_resolves_to_its_topic() {
        let corpus = Corpus::parse(SOURCE).unwrap();
        assert_eq!(corpus.topic("--xx").unwrap().name, "-x");
        assert_eq!(corpus.aliases(), [("--xx".to_string(), "-x".to_string())]);
        assert!(corpus.topic("unknown").is_none());
    }

    const WITH_SYNONYMS: &str = "@topic general\ng\n\n@topic -x\nx text\n@alias --xx -x\n@synonym cross -x\n@synonym both general\n@synonym both -x\n@synonym time-limit general\n";

    #[test]
    fn synonyms_keep_the_order_of_the_file_and_one_term_may_lead_to_several_topics() {
        let corpus = Corpus::parse(WITH_SYNONYMS).unwrap();
        let pairs: Vec<(&str, &str)> = corpus
            .synonyms()
            .iter()
            .map(|(term, topic)| (term.as_str(), topic.as_str()))
            .collect();
        assert_eq!(
            pairs,
            [
                ("cross", "-x"),
                ("both", "general"),
                ("both", "-x"),
                ("time-limit", "general")
            ]
        );
        // Um sinônimo não é um nome: não resolve como tópico nem como apelido.
        assert!(corpus.topic("cross").is_none());
        assert_eq!(corpus.topics().len(), 2);
        assert_eq!(corpus.aliases().len(), 1);
        assert!(Corpus::parse(SOURCE).unwrap().synonyms().is_empty());
    }

    #[test]
    fn a_bad_synonym_is_refused_with_the_line_number() {
        for (source, part) in [
            ("@topic a\n@synonym b\n", "line 2: @synonym takes"),
            ("@topic a\n@synonym b a c\n", "@synonym takes"),
            (
                "@topic a\n@synonym bb nope\n",
                "line 2: synonym bb: nope is not a topic",
            ),
            (
                "@topic a\n@alias al a\n@synonym bb al\n",
                "al is not a topic",
            ),
            (
                "@topic aa\n@synonym aa aa\n",
                "has the name of a topic or an alias",
            ),
            (
                "@topic a\n@alias al a\n@synonym al a\n",
                "line 3: synonym al has the name",
            ),
            (
                "@topic a\n@synonym bb a\n@synonym bb a\n",
                "line 3: synonym bb for a is defined twice",
            ),
            ("@topic a\n@synonym B a\n", "2 to 32 characters"),
            ("@topic a\n@synonym x a\n", "2 to 32 characters"),
            ("@topic a\n@synonym -bb a\n", "does not start with -"),
            ("@topic a\n@synonym b.b a\n", "2 to 32 characters"),
            (
                "@topic a\n@synonym abcdefghijklmnopqrstuvwxyz0123456 a\n",
                "2 to 32 characters",
            ),
            (
                "@topic a\n@synonym bb a\nstray text\n",
                "after an @alias or @synonym",
            ),
        ] {
            let error = Corpus::parse(source).unwrap_err();
            assert!(error.contains(part), "{source:?}: {error}");
        }
    }

    #[test]
    fn what_is_not_plain_ascii_or_not_lf_is_refused() {
        for (source, part) in [
            ("@topic a\r\nx\n", "0x0d"),
            ("@topic a\nx\ty\n", "0x09"),
            ("@topic a\n\u{1b}[1mx\n", "0x1b"),
            ("@topic a\nacentua\u{e7}\u{e3}o\n", "not printable ASCII"),
            ("@topic a\nx \n", "space at the end"),
        ] {
            let error = Corpus::parse(source).unwrap_err();
            assert!(error.contains(part), "{source:?}: {error}");
        }
    }

    #[test]
    fn a_malformed_structure_is_refused() {
        for (source, part) in [
            ("text first\n@topic a\n", "before the first @topic"),
            ("@topic a\n@topic a\n", "defined twice"),
            ("@topic a\n@topic two words\n", "one word"),
            ("@topic a\n@alias b\n", "@alias takes"),
            ("@topic a\n@alias b c\n", "does not exist"),
            ("@topic a\n@alias a a\n", "has the name of a topic"),
            ("@topic a\n@alias b a\n@alias b a\n", "defined twice"),
            ("@topic a\n@bogus\n", "unknown directive"),
            ("@topic a\n@alias b a\nstray text\n", "after an @alias"),
        ] {
            let error = Corpus::parse(source).unwrap_err();
            assert!(error.contains(part), "{source:?}: {error}");
        }
    }
}
