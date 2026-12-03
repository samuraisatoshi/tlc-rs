//! As falhas do leitor de `.cfg`: as que o TLC lança de propósito (`ConfigFileException`, com a
//! mensagem do catálogo) e as exceções do Java que escapam do código dele.
//!
//! Derivado de `tlc2/output/MP.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b), mensagens
//! `EC.CFG_*` (linhas 212 e 1271-1296) e substituição de parâmetros. Licença MIT do original:
//! veja NOTICE.

use std::fmt;

use super::model::ConfigValue;

/// A classe da exceção que o Java lançaria.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureKind {
    /// `tlc2.tool.ConfigFileException`: o `.cfg` está errado.
    ConfigFile,
    /// `java.lang.NullPointerException`: o léxico recusou um trecho e o leitor usou o texto nulo
    /// do token que ele devolve nesse caso.
    NullPointer,
    /// `java.lang.NumberFormatException`: `Integer.parseInt` recusou o número.
    NumberFormat,
}

impl FailureKind {
    /// O nome completo da classe no Java.
    pub fn class_name(self) -> &'static str {
        match self {
            FailureKind::ConfigFile => "tlc2.tool.ConfigFileException",
            FailureKind::NullPointer => "java.lang.NullPointerException",
            FailureKind::NumberFormat => "java.lang.NumberFormatException",
        }
    }
}

/// Por que o `.cfg` foi recusado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigFailure {
    pub kind: FailureKind,
    /// A mensagem que `getMessage()` devolve. Para o NPE útil do JDK é o texto que o jar imprime
    /// depois da classe; para o `ConfigFileException`, a do catálogo.
    pub message: String,
    /// As cadeias e os valores de modelo que o leitor já tinha criado (e internado) quando
    /// recusou o arquivo, na ordem.
    pub created: Vec<ConfigValue>,
}

impl ConfigFailure {
    /// `tt.image.equals(...)` com texto nulo (`ModelConfig.java:274`): o JDK 14+ monta a mensagem
    /// do NPE útil a partir do bytecode, e é ela que o jar imprime depois da classe. Os outros
    /// `tt.image.equals` do leitor (`ModelConfig.java:465-471`) dão a mesma mensagem.
    pub(super) fn null_pointer() -> ConfigFailure {
        ConfigFailure {
            kind: FailureKind::NullPointer,
            message: "Cannot invoke \"String.equals(Object)\" because \"tt.image\" is null"
                .to_string(),
            created: Vec::new(),
        }
    }

    /// `Integer.parseInt` recusou o texto (`NumberFormatException.forInputString`).
    pub(super) fn number_format(text: &str) -> ConfigFailure {
        ConfigFailure {
            kind: FailureKind::NumberFormat,
            message: format!("For input string: \"{text}\""),
            created: Vec::new(),
        }
    }

    pub(super) fn config_file(error: ConfigError) -> ConfigFailure {
        ConfigFailure {
            kind: FailureKind::ConfigFile,
            message: error.message(),
            created: Vec::new(),
        }
    }
}

impl fmt::Display for ConfigFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.kind.class_name(), self.message)
    }
}

impl std::error::Error for ConfigFailure {}

/// Os erros do catálogo `EC.CFG_*`, cada um com a linha onde o TLC o acusa e, quando há, o
/// símbolo de que fala.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ConfigError {
    /// `CFG_MISSING_ID`: a palavra-chave não foi seguida de um identificador.
    MissingId { line: u32, keyword: &'static str },
    /// `CFG_TWICE_KEYWORD`: a palavra-chave apareceu duas vezes.
    TwiceKeyword { line: u32, keyword: &'static str },
    /// `CFG_EXPECT_ID`: faltou um identificador depois de `<-`, `=[` e semelhantes.
    ExpectId { line: u32, after: &'static str },
    /// `CFG_EXPECTED_SYMBOL`: faltou um símbolo.
    ExpectedSymbol { line: u32, symbol: &'static str },
    /// `CFG_GENERAL`: só a linha, sem explicação.
    General { line: u32 },
}

impl ConfigError {
    fn message(&self) -> String {
        let header =
            |line: u32| format!("TLC found an error in the configuration file at line {line}\n");
        match self {
            ConfigError::MissingId { line, keyword } => format!(
                "{}The keyword {keyword} was not followed by an identifier.",
                header(*line)
            ),
            ConfigError::TwiceKeyword { line, keyword } => {
                format!("{}The keyword {keyword} appeared twice.", header(*line))
            }
            ConfigError::ExpectId { line, after } => {
                format!("{}Expected an identifier after {after}.", header(*line))
            }
            ConfigError::ExpectedSymbol { line, symbol } => format!(
                "{}It was expecting {symbol}, but did not find it.",
                header(*line)
            ),
            ConfigError::General { line } => header(*line),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_follow_the_catalogue_of_the_jar() {
        let line = |error: ConfigError| ConfigFailure::config_file(error).message;
        assert_eq!(
            line(ConfigError::MissingId { line: 3, keyword: "INIT" }),
            "TLC found an error in the configuration file at line 3\nThe keyword INIT was not followed by an identifier."
        );
        assert_eq!(
            line(ConfigError::TwiceKeyword { line: 9, keyword: "NEXT" }),
            "TLC found an error in the configuration file at line 9\nThe keyword NEXT appeared twice."
        );
        assert_eq!(
            line(ConfigError::ExpectId { line: 2, after: "<-" }),
            "TLC found an error in the configuration file at line 2\nExpected an identifier after <-."
        );
        assert_eq!(
            line(ConfigError::ExpectedSymbol { line: 5, symbol: "= or <-" }),
            "TLC found an error in the configuration file at line 5\nIt was expecting = or <-, but did not find it."
        );
        assert_eq!(
            line(ConfigError::General { line: 1 }),
            "TLC found an error in the configuration file at line 1\n"
        );
    }

    #[test]
    fn each_failure_kind_names_its_java_class() {
        assert_eq!(
            FailureKind::ConfigFile.class_name(),
            "tlc2.tool.ConfigFileException"
        );
        assert_eq!(
            FailureKind::NullPointer.class_name(),
            "java.lang.NullPointerException"
        );
        assert_eq!(
            FailureKind::NumberFormat.class_name(),
            "java.lang.NumberFormatException"
        );
        assert_eq!(
            ConfigFailure::number_format("99").message,
            "For input string: \"99\""
        );
    }
}
