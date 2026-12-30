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
        for dir in &self.config.library_dirs {
            let candidate = dir.join(&source_file_name);
            if candidate.exists() {
                let display = std::fs::canonicalize(&candidate)
                    .unwrap_or_else(|_| candidate.clone())
                    .display()
                    .to_string();
                return Some(Resolved {
                    file_name: source_file_name,
                    module_name: source_module_name,
                    source: Source::File(candidate),
                    display_path: display,
                });
            }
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
        if let Some(root_path) = self.units.first().and_then(|unit| match &unit.source {
            Source::File(path) => Some(path.clone()),
            _ => None,
        }) {
            if let Some(extracted) = extract_monolith_module(&root_path, &source_module_name) {
                let display = format!("{source_file_name} ({})", root_path.display());
                return Some(Resolved {
                    file_name: source_file_name,
                    module_name: source_module_name,
                    source: Source::Extracted(std::sync::Arc::from(extracted)),
                    display_path: display,
                });
            }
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

fn is_module_header(line: &str, name: &str) -> bool {
    let left_dashes = line.bytes().take_while(|&b| b == b'-').count();
    if left_dashes < 4 {
        return false;
    }
    let rest = line[left_dashes..].trim_start();
    let Some(after_kw) = rest.strip_prefix("MODULE") else {
        return false;
    };
    if !after_kw.starts_with(char::is_whitespace) {
        return false;
    }
    let rest = after_kw.trim_start();
    let Some(after_name) = rest.strip_prefix(name) else {
        return false;
    };
    if !after_name.starts_with(char::is_whitespace) {
        return false;
    }
    let tail = after_name.trim_start();
    let right_dashes = tail.bytes().take_while(|&b| b == b'-').count();
    right_dashes >= 4 && right_dashes == tail.trim_end().len()
}

fn is_any_module_header(line: &str) -> bool {
    let left_dashes = line.bytes().take_while(|&b| b == b'-').count();
    if left_dashes < 4 {
        return false;
    }
    let rest = line[left_dashes..].trim_start();
    let Some(after_kw) = rest.strip_prefix("MODULE") else {
        return false;
    };
    if !after_kw.starts_with(char::is_whitespace) {
        return false;
    }
    let rest = after_kw.trim_start();
    let name_len = rest
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
        .count();
    if name_len == 0 {
        return false;
    }
    let after_name = &rest[name_len..];
    if !after_name.starts_with(char::is_whitespace) {
        return false;
    }
    let tail = after_name.trim_start();
    let right_dashes = tail.bytes().take_while(|&b| b == b'-').count();
    right_dashes >= 4 && right_dashes == tail.trim_end().len()
}

fn extract_monolith_module(root_path: &std::path::Path, name: &str) -> Option<String> {
    let text = std::fs::read_to_string(root_path).ok()?;
    let mut active = false;
    let mut depth = 0usize;
    let mut out = String::new();
    for line in text.lines() {
        if active {
            out.push_str(line);
            out.push('\n');
            if is_any_module_header(line) {
                depth += 1;
            } else if line.starts_with("====") {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    break;
                }
            }
            continue;
        }
        if is_any_module_header(line) {
            if depth == 0 && is_module_header(line, name) {
                active = true;
                depth = 1;
                out.push_str(line);
                out.push('\n');
                continue;
            }
            depth += 1;
        } else if line.starts_with("====") {
            depth = depth.saturating_sub(1);
        }
    }
    active.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_matching_requires_four_dashes_and_exact_name() {
        assert!(is_module_header("---- MODULE Common ----", "Common"));
        assert!(is_module_header(
            "-------- MODULE RandomAccessFile --------",
            "RandomAccessFile"
        ));
        assert!(!is_module_header("--- MODULE Common ----", "Common"));
        assert!(!is_module_header("---- MODULE Common2 ----", "Common"));
        assert!(!is_module_header("---- MODULE Common ---", "Common"));
        assert!(!is_module_header("---- MODULE Common ---- extra", "Common"));
    }

    #[test]
    fn extract_monolith_module_returns_exact_bounded_slice() {
        let dir = std::env::temp_dir().join(format!(
            "tlcrs-monolith-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Root.tla");
        std::fs::write(
            &file,
            "---- MODULE Root ----\n---- MODULE Inner ----\nY == 2\n====\nEXTENDS Helper\n====\n\n---- MODULE Helper ----\nX == 1\n====\n",
        )
        .unwrap();
        let got = extract_monolith_module(&file, "Helper").expect("extracted");
        assert_eq!(got, "---- MODULE Helper ----\nX == 1\n====\n");
        assert!(extract_monolith_module(&file, "Inner").is_none());
        assert!(extract_monolith_module(&file, "Missing").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
