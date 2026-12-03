//! As mensagens de aborto, erro e aviso de uma fase do SANY e o texto que o SANY imprime com elas.
//!
//! Derivado de `tla2sany/semantic/Errors.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use crate::location::Location;

/// `AbortException`: o aborto da análise (o `throw` de `addAbort`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbortException;

/// As mensagens de uma fase, sem repetição (a mesma posição e texto entra uma vez só).
#[derive(Debug, Clone, Default)]
pub struct Errors {
    failed: bool,
    aborts: Vec<String>,
    errors: Vec<String>,
    warnings: Vec<String>,
}

impl Errors {
    pub fn new() -> Errors {
        Errors::default()
    }

    fn message(location: &Location, text: &str) -> String {
        format!("{location}\n\n{text}")
    }

    pub fn add_warning(&mut self, location: &Location, text: &str) {
        let message = Errors::message(location, text);
        if !self.warnings.contains(&message) {
            self.warnings.push(message);
        }
    }

    pub fn add_error(&mut self, location: &Location, text: &str) {
        let message = Errors::message(location, text);
        if !self.errors.contains(&message) {
            self.errors.push(message);
        }
        self.failed = true;
    }

    /// `addAbort(loc, text, abort)`: registra o aborto e, se `abort`, devolve a exceção para o
    /// chamador propagar.
    pub fn add_abort(
        &mut self,
        location: &Location,
        text: &str,
        abort: bool,
    ) -> Result<(), AbortException> {
        let message = Errors::message(location, text);
        if !self.aborts.contains(&message) {
            self.aborts.push(message);
        }
        self.failed = true;
        if abort {
            Err(AbortException)
        } else {
            Ok(())
        }
    }

    pub fn is_success(&self) -> bool {
        !self.failed
    }

    pub fn num_errors(&self) -> usize {
        self.errors.len()
    }

    pub fn num_aborts(&self) -> usize {
        self.aborts.len()
    }

    pub fn num_aborts_and_errors(&self) -> usize {
        self.aborts.len() + self.errors.len()
    }

    pub fn num_messages(&self) -> usize {
        self.aborts.len() + self.errors.len() + self.warnings.len()
    }

    pub fn errors(&self) -> &[String] {
        &self.errors
    }

    pub fn aborts(&self) -> &[String] {
        &self.aborts
    }

    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }
}

impl std::fmt::Display for Errors {
    /// `Errors.toString()`: abortos, erros e avisos, cada um com o contador e três quebras de
    /// linha depois da mensagem.
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let section = |out: &mut std::fmt::Formatter<'_>, title: &str, items: &[String]| {
            if items.is_empty() {
                return Ok(());
            }
            write!(out, "*** {title}: {}\n\n", items.len())?;
            for item in items {
                write!(out, "{item}\n\n\n")?;
            }
            Ok(())
        };
        section(out, "Abort messages", &self.aborts)?;
        section(out, "Errors", &self.errors)?;
        section(out, "Warnings", &self.warnings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loc() -> Location {
        Location::new(Some("M".to_string()), 3, 8, 3, 11)
    }

    #[test]
    fn repeated_messages_are_kept_once_and_the_text_matches_the_jar() {
        let mut errors = Errors::new();
        errors.add_error(
            &loc(),
            "Argument number 1 to operator 'D' \nshould be a 1-parameter operator.",
        );
        errors.add_error(
            &loc(),
            "Argument number 1 to operator 'D' \nshould be a 1-parameter operator.",
        );
        assert_eq!(errors.num_errors(), 1);
        assert!(!errors.is_success());
        assert_eq!(
            errors.to_string(),
            "*** Errors: 1\n\nline 3, col 8 to line 3, col 11 of module M\n\n\
             Argument number 1 to operator 'D' \nshould be a 1-parameter operator.\n\n\n"
        );
    }

    #[test]
    fn an_abort_that_asks_to_stop_returns_the_exception() {
        let mut errors = Errors::new();
        assert_eq!(errors.add_abort(&Location::null(), "x", false), Ok(()));
        assert_eq!(
            errors.add_abort(&Location::null(), "y", true),
            Err(AbortException)
        );
        assert_eq!(errors.num_aborts(), 2);
    }
}
