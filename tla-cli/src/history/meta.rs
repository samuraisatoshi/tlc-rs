//! Os metadados de uma execução guardada (`meta.tsv`): pares `chave TAB valor`, uma por linha, na ordem em que foram escritos. É o índice do histórico: a execução só está completa quando o `meta.tsv` existe.

/// Os campos de uma execução, em ordem.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Meta {
    fields: Vec<(String, String)>,
}

impl Meta {
    pub fn new() -> Meta {
        Meta::default()
    }

    /// Acrescenta um campo (ou troca o valor de um que já existe). O valor perde tabulações e
    /// quebras de linha, que o formato não comporta.
    pub fn set(&mut self, key: &str, value: &str) {
        let clean: String = value
            .chars()
            .map(|c| {
                if c == '\t' || c == '\n' || c == '\r' {
                    ' '
                } else {
                    c
                }
            })
            .collect();
        match self.fields.iter_mut().find(|(known, _)| known == key) {
            Some(field) => field.1 = clean,
            None => self.fields.push((key.to_string(), clean)),
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(known, _)| known == key)
            .map(|(_, value)| value.as_str())
    }

    /// O texto do arquivo.
    pub fn render(&self) -> String {
        self.fields
            .iter()
            .map(|(key, value)| format!("{key}\t{value}\n"))
            .collect()
    }

    /// Lê o texto de um `meta.tsv`; uma linha sem tabulação é erro.
    pub fn parse(text: &str) -> Result<Meta, String> {
        let mut meta = Meta::new();
        for (index, line) in text.lines().enumerate() {
            let Some((key, value)) = line.split_once('\t') else {
                return Err(format!("meta line {}: `key<TAB>value` expected", index + 1));
            };
            if key.is_empty() {
                return Err(format!("meta line {}: empty key", index + 1));
            }
            meta.set(key, value);
        }
        Ok(meta)
    }

    /// Um campo numérico (zero se falta ou não é número).
    pub fn number(&self, key: &str) -> u64 {
        self.get(key).and_then(|v| v.parse().ok()).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_keep_their_order_and_a_second_set_replaces_the_value() {
        let mut meta = Meta::new();
        meta.set("tool", "tlc-rs 0.1.0");
        meta.set("exit", "0");
        meta.set("tool", "tlc-rs 0.2.0");
        assert_eq!(meta.render(), "tool\ttlc-rs 0.2.0\nexit\t0\n");
        assert_eq!(meta.get("exit"), Some("0"));
        assert_eq!(meta.get("none"), None);
        assert_eq!(meta.number("exit"), 0);
    }

    #[test]
    fn a_rendered_meta_reads_back_equal() {
        let mut meta = Meta::new();
        meta.set("args", "-config Ok.cfg Ok.tla");
        meta.set("bytes", "1234");
        assert_eq!(Meta::parse(&meta.render()).unwrap(), meta);
        assert_eq!(meta.number("bytes"), 1234);
    }

    #[test]
    fn tabs_and_line_breaks_in_a_value_become_spaces() {
        let mut meta = Meta::new();
        meta.set("args", "a\tb\nc\r");
        assert_eq!(meta.get("args"), Some("a b c "));
        assert_eq!(meta.render().lines().count(), 1);
    }

    #[test]
    fn a_line_without_a_tab_or_with_an_empty_key_is_refused() {
        assert!(Meta::parse("no tab here\n").is_err());
        assert!(Meta::parse("\tvalue\n").is_err());
        assert_eq!(Meta::parse("").unwrap(), Meta::new());
    }
}
