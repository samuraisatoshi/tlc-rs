//! A pasta gerenciada do histórico (card CD-TLARS-020): onde fica, o que há dentro e como se cria. É a única pasta em que o histórico grava e em que a limpeza entra.
//!
//! O que há dentro: `runs/<hash>/<execução>/` (as execuções guardadas) e `incoming/` (as que estão andando, com um arquivo de trava ao lado de cada uma). As pastas são criadas só com permissão do dono (modo 0700 nos sistemas Unix).

use std::fs;
use std::path::{Path, PathBuf};

/// A subpasta das execuções guardadas.
pub const RUNS: &str = "runs";
/// A subpasta das execuções em andamento.
pub const INCOMING: &str = "incoming";

/// A pasta gerenciada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Home {
    root: PathBuf,
}

impl Home {
    #[cfg(test)]
    pub fn at(root: PathBuf) -> Home {
        Home { root }
    }

    /// Onde é a pasta: a opção, senão `TLCRS_HOME`, senão o padrão do sistema. Um caminho relativo
    /// é recusado (a pasta não pode depender de onde o programa foi chamado).
    pub fn resolve(
        option: Option<&str>,
        lookup: &dyn Fn(&str) -> Option<String>,
    ) -> Result<Home, String> {
        let (path, source) = match option {
            Some(path) => (PathBuf::from(path), "--tlcrs-home"),
            None => match lookup("TLCRS_HOME").filter(|text| !text.is_empty()) {
                Some(path) => (PathBuf::from(path), "TLCRS_HOME"),
                None => (default_root(lookup)?, "the default folder"),
            },
        };
        if !path.is_absolute() {
            return Err(format!(
                "Error: the history folder from {source} must be an absolute path, and it is {}",
                path.display()
            ));
        }
        Ok(Home { root: path })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn runs_dir(&self) -> PathBuf {
        self.root.join(RUNS)
    }

    pub fn incoming_dir(&self) -> PathBuf {
        self.root.join(INCOMING)
    }

    /// Cria a pasta e as duas subpastas, só com permissão do dono.
    pub fn create(&self) -> Result<(), String> {
        for dir in [self.root.clone(), self.runs_dir(), self.incoming_dir()] {
            create_private_dir(&dir)?;
        }
        Ok(())
    }
}

/// Cria uma pasta (e as que faltam acima dela) com modo 0700 nos sistemas Unix.
pub fn create_private_dir(dir: &Path) -> Result<(), String> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder
        .create(dir)
        .map_err(|e| format!("cannot create {}: {e}", dir.display()))
}

/// O padrão por sistema: no macOS `~/Library/Application Support/tlc-rs`, no Linux
/// `$XDG_STATE_HOME/tlc-rs` ou `~/.local/state/tlc-rs`; nos outros, nenhum.
fn default_root(lookup: &dyn Fn(&str) -> Option<String>) -> Result<PathBuf, String> {
    let home = lookup("HOME").filter(|text| !text.is_empty());
    let no_default = || {
        "Error: there is no default history folder on this system or HOME is not set; give --tlcrs-home or TLCRS_HOME".to_string()
    };
    if cfg!(target_os = "macos") {
        let home = home.ok_or_else(no_default)?;
        Ok(PathBuf::from(home).join("Library/Application Support/tlc-rs"))
    } else if cfg!(target_os = "linux") {
        match lookup("XDG_STATE_HOME").filter(|text| !text.is_empty()) {
            Some(state) => Ok(PathBuf::from(state).join("tlc-rs")),
            None => Ok(PathBuf::from(home.ok_or_else(no_default)?).join(".local/state/tlc-rs")),
        }
    } else {
        Err(no_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn environment<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        }
    }

    #[test]
    fn the_option_wins_over_the_variable_and_the_variable_over_the_default() {
        let env = environment(&[("TLCRS_HOME", "/from/variable"), ("HOME", "/home/u")]);
        assert_eq!(
            Home::resolve(Some("/from/option"), &env).unwrap().root(),
            Path::new("/from/option")
        );
        assert_eq!(
            Home::resolve(None, &env).unwrap().root(),
            Path::new("/from/variable")
        );
    }

    #[test]
    fn an_empty_variable_counts_as_unset_and_the_default_is_per_system() {
        let env = environment(&[
            ("TLCRS_HOME", ""),
            ("HOME", "/home/u"),
            ("XDG_STATE_HOME", ""),
        ]);
        let resolved = Home::resolve(None, &env);
        if cfg!(target_os = "macos") {
            assert_eq!(
                resolved.unwrap().root(),
                Path::new("/home/u/Library/Application Support/tlc-rs")
            );
        } else if cfg!(target_os = "linux") {
            assert_eq!(
                resolved.unwrap().root(),
                Path::new("/home/u/.local/state/tlc-rs")
            );
            let xdg = environment(&[("XDG_STATE_HOME", "/state"), ("HOME", "/home/u")]);
            assert_eq!(
                Home::resolve(None, &xdg).unwrap().root(),
                Path::new("/state/tlc-rs")
            );
        } else {
            assert!(resolved.is_err());
        }
    }

    #[test]
    fn without_a_home_variable_there_is_no_default_and_the_error_says_what_to_give() {
        let env = environment(&[]);
        let error = Home::resolve(None, &env).unwrap_err();
        assert!(error.contains("--tlcrs-home or TLCRS_HOME"), "{error}");
    }

    #[test]
    fn a_relative_folder_is_refused_naming_where_it_came_from() {
        let env = environment(&[("TLCRS_HOME", "relative/dir")]);
        let from_variable = Home::resolve(None, &env).unwrap_err();
        assert!(
            from_variable.contains("TLCRS_HOME") && from_variable.contains("absolute"),
            "{from_variable}"
        );
        let from_option = Home::resolve(Some("also/relative"), &env).unwrap_err();
        assert!(from_option.contains("--tlcrs-home"), "{from_option}");
    }

    #[test]
    fn creating_the_home_makes_runs_and_incoming_private_to_the_owner() {
        let base = std::env::temp_dir().join(format!("tlcrs-home-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let home = Home::at(base.join("deep/er/tlc-rs"));
        home.create().expect("criar");
        home.create().expect("criar de novo não falha");
        assert!(home.runs_dir().is_dir() && home.incoming_dir().is_dir());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for dir in [
                home.root().to_path_buf(),
                home.runs_dir(),
                home.incoming_dir(),
            ] {
                let mode = fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
                assert_eq!(mode, 0o700, "{}", dir.display());
            }
        }
        let blocked = base.join("file");
        fs::write(&blocked, "x").unwrap();
        let error = Home::at(blocked.join("sub")).create().unwrap_err();
        assert!(error.starts_with("cannot create "), "{error}");
        fs::remove_dir_all(&base).unwrap();
    }
}
