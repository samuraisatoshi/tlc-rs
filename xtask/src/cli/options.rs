//! As opções de linha de comando: pares `--chave valor`, validados contra a lista de opções
//! de cada comando.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use crate::domain::errors::{Result, XtaskError};

pub(super) fn usage(message: impl Into<String>) -> XtaskError {
    XtaskError::Usage(message.into())
}

/// Caminho absoluto e resolvido. O jar roda com o diretório de trabalho trocado para o sandbox,
/// então qualquer caminho relativo passado a ele apontaria para o lugar errado.
pub(super) fn canonical(path: &Path) -> Result<PathBuf> {
    fs::canonicalize(path)
        .map_err(|e| XtaskError::io(format!("resolvendo o caminho {}", path.display()), e))
}

/// Valor da opção, ou o padrão; zero é recusado porque nenhuma delas faz sentido com zero.
pub(super) fn positive<T: Copy + PartialEq + From<u8>>(
    name: &str,
    given: Option<T>,
    default: T,
) -> Result<T> {
    let value = given.unwrap_or(default);
    if value == T::from(0u8) {
        return Err(usage(format!("--{name} precisa ser maior que zero")));
    }
    Ok(value)
}

pub(super) struct Options {
    values: HashMap<String, String>,
}

impl Options {
    pub(super) fn parse(mut args: impl Iterator<Item = String>, allowed: &[&str]) -> Result<Self> {
        let mut values = HashMap::new();
        while let Some(flag) = args.next() {
            let key = flag
                .strip_prefix("--")
                .ok_or_else(|| usage(format!("argumento inesperado: {flag}")))?;
            if !allowed.contains(&key) {
                return Err(usage(format!("opção desconhecida: --{key}")));
            }
            let value = args
                .next()
                .ok_or_else(|| usage(format!("falta o valor de --{key}")))?;
            if values.insert(key.to_string(), value).is_some() {
                return Err(usage(format!("--{key} foi repetida")));
            }
        }
        Ok(Options { values })
    }

    pub(super) fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    pub(super) fn required(&self, key: &str) -> Result<&str> {
        self.get(key)
            .ok_or_else(|| usage(format!("falta a opção obrigatória --{key}")))
    }

    pub(super) fn path_or(&self, key: &str, default: &str) -> PathBuf {
        PathBuf::from(self.get(key).unwrap_or(default))
    }

    pub(super) fn number<T: FromStr>(&self, key: &str) -> Result<Option<T>> {
        self.get(key)
            .map(|raw| {
                raw.parse::<T>()
                    .map_err(|_| usage(format!("--{key} precisa de um número, recebido {raw:?}")))
            })
            .transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAGS: &[&str] = &["jar", "repeat", "workers"];

    fn parse(args: &[&str], allowed: &[&str]) -> Result<Options> {
        Options::parse(args.iter().map(|a| a.to_string()), allowed)
    }

    #[test]
    fn parses_flag_value_pairs() {
        let options = parse(&["--jar", "x.jar", "--repeat", "2"], FLAGS).expect("parse");
        assert_eq!(options.required("jar").expect("jar"), "x.jar");
        assert_eq!(options.number::<u32>("repeat").expect("n"), Some(2));
        assert_eq!(options.number::<u32>("workers").expect("n"), None);
    }

    #[test]
    fn rejects_unknown_missing_and_repeated_options() {
        assert!(parse(&["--nope", "1"], FLAGS).is_err());
        assert!(parse(&["--jar"], FLAGS).is_err());
        assert!(parse(&["positional"], FLAGS).is_err());
        assert!(parse(&["--jar", "a", "--jar", "b"], FLAGS).is_err());
        assert!(
            parse(&["--jar", "a"], &["run"]).is_err(),
            "cada comando só aceita as suas opções"
        );
    }

    #[test]
    fn a_missing_required_option_and_a_bad_number_are_usage_errors() {
        let options = parse(&["--repeat", "abc"], FLAGS).expect("parse");
        assert!(options.required("jar").is_err());
        assert!(options.number::<u32>("repeat").is_err());
    }

    #[test]
    fn zero_is_refused_for_counts_and_timeouts() {
        assert!(positive::<u32>("repeat", Some(0), 1).is_err());
        assert_eq!(positive::<u32>("repeat", None, 1).expect("padrão"), 1);
        assert_eq!(
            positive::<u64>("timeout-secs", Some(45), 30).expect("valor"),
            45
        );
    }

    #[test]
    fn a_path_option_falls_back_to_its_default() {
        let options = parse(&["--jar", "x.jar"], FLAGS).expect("parse");
        assert_eq!(options.path_or("jar", "padrao.jar"), PathBuf::from("x.jar"));
        assert_eq!(options.path_or("repeat", "1"), PathBuf::from("1"));
    }
}
