//! As opções que geram artefatos (`-dump`), a que redireciona a saída do usuário (`-userFile`) e a
//! que o jar aceita sem o binário executar (`-coverage`), lidas como o `TLC.handleParameters`.
//!
//! Derivado de `tlc2/TLC.java` (`handleParameters`, `getDumpFile`) do TLA+ Tools, tag v1.7.4
//! (commit 5a47802b). Licença MIT do original: veja NOTICE.

use super::numbers::parse_int;
use super::{usage, Stop};

impl super::Reader<'_> {
    /// `-userFile <arquivo>`: `tlc2.module.TLC.OUTPUT`, aberto pelo programa antes de qualquer
    /// saída (o truncamento e o erro de abertura são da linha de comando).
    pub(super) fn user_file(&mut self) -> Result<(), Stop> {
        match self.value() {
            Some(file) => {
                self.user_file = Some(file);
                self.hashed.push(("-userFile".to_string(), "1".to_string()));
            }
            None => return usage("Error: need to specify the full qualified file."),
        }
        Ok(())
    }

    /// `-dump [dot opções] arquivo`: o nome ganha o sufixo `.dot` ou `.dump` quando falta.
    pub(super) fn dump(&mut self) -> Result<(), Stop> {
        let dot = self.index + 1 < self.args.len() && self.args[self.index].starts_with("dot");
        let (file, colorize, action_labels, snapshot) = if dot {
            let spec = self.args[self.index].to_ascii_lowercase();
            self.index += 1;
            let Some(text) = self.value() else {
                return usage("Error: A file name for dumping states required.");
            };
            (
                with_suffix(text, ".dot"),
                spec.contains("colorize"),
                spec.contains("actionlabels"),
                spec.contains("snapshot"),
            )
        } else {
            let Some(text) = self.value() else {
                return usage("Error: A file name for dumping states required.");
            };
            (with_suffix(text, ".dump"), false, false, false)
        };
        self.hashed.push(("-dump".to_string(), file.clone()));
        self.dump = Some(tla_check::DumpOptions {
            file,
            dot,
            colorize,
            action_labels,
            snapshot,
        });
        Ok(())
    }

    /// `-coverage N`: minutos, com a multiplicação que estoura `int` como no Java.
    pub(super) fn coverage(&mut self) -> Result<(), Stop> {
        let Some(text) = self.value() else {
            return usage("Error: coverage report interval required.");
        };
        match parse_int(&text) {
            Some(minutes) if minutes.wrapping_mul(60).wrapping_mul(1000) < 0 => {
                return usage("Error: expect a nonnegative integer for -coverage option.")
            }
            Some(minutes) => {
                self.coverage = Some(minutes);
                self.hashed
                    .push(("-coverage".to_string(), minutes.to_string()));
            }
            None => {
                return usage(format!(
                "Error: An integer for coverage report interval required. But encountered {text}"
            ))
            }
        }
        Ok(())
    }
}

/// O nome do arquivo com o sufixo do formato, quando ele falta (`getDumpFile`).
fn with_suffix(mut text: String, suffix: &str) -> String {
    if !text.ends_with(suffix) {
        text.push_str(suffix);
    }
    text
}
