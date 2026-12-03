//! A procura do arquivo de um módulo: primeiro na pasta da especificação, depois nos módulos
//! padrão que o jar traz. Quando nenhum existe, o SANY escreve no erro padrão onde procurou.
//!
//! Derivado de `util/FileUtil.java` (`createNamedInputStream`) e de
//! `util/SimpleFilenameToStream.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do
//! original: veja NOTICE.

use super::{Source, Spec};

/// O arquivo achado para um nome de módulo (`NamedInputStream`).
pub(crate) struct Resolved {
    pub file_name: String,
    pub module_name: String,
    pub source: Source,
    pub display_path: String,
}

const TLA_EXTENSION: &str = ".tla";

impl Spec {
    /// `FileUtil.createNamedInputStream(name, resolver)`.
    pub(crate) fn create_named_input_stream(&mut self, name: &str) -> Option<Resolved> {
        let mut name = name.to_string();
        if let Some(newline) = name.find('\n') {
            let text = format!(
                "*** Warning: module name '{name}' contained NEWLINE; Only the part before NEWLINE is considered."
            );
            self.println(&text);
            name.truncate(newline);
        }
        if name.to_lowercase().ends_with(TLA_EXTENSION) {
            name.truncate(name.len() - TLA_EXTENSION.len());
        }
        let source_file_name = format!("{name}{TLA_EXTENSION}");
        let source_module_name = name
            .rsplit_once('/')
            .map_or(name.as_str(), |(_, tail)| tail)
            .to_string();

        let user_file = self.config.user_dir.join(&source_file_name);
        if user_file.exists() {
            let display = std::fs::canonicalize(&user_file)
                .unwrap_or_else(|_| user_file.clone())
                .display()
                .to_string();
            return Some(Resolved {
                file_name: source_file_name,
                module_name: source_module_name,
                source: Source::File(user_file),
                display_path: display,
            });
        }
        let standard = source_file_name
            .strip_suffix(TLA_EXTENSION)
            .and_then(tla_syntax::standard_modules::standard_module);
        if let Some(module) = standard {
            let display = format!("{}/{}", self.config.standard_dir_display, source_file_name);
            return Some(Resolved {
                file_name: source_file_name,
                module_name: source_module_name,
                source: Source::Standard(module.source),
                display_path: display,
            });
        }
        let text = format!(
            "File does not exist: {} while looking in these directories: {}",
            user_file.display(),
            self.config.library_path_display
        );
        self.eprintln(&text);
        None
    }
}
