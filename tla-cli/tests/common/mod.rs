//! Apoio dos testes de processo do histórico (card CD-TLARS-020): uma pasta de trabalho com as fixtures e uma pasta gerenciada, sob a pasta temporária do cargo e apagadas no fim; nenhuma variável `TLCRS_*` do ambiente chega ao binário.

#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub const SUCCESS: &str = "Model checking completed. No error has been found.";

pub struct World {
    pub root: PathBuf,
    pub work: PathBuf,
    pub home: PathBuf,
}

impl World {
    pub fn new(label: &str) -> World {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("history-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let work = root.join("work");
        fs::create_dir_all(&work).expect("criar a pasta de trabalho");
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        for fixtures in ["../xtask/cli-fixtures", "../xtask/limit-fixtures"] {
            for entry in fs::read_dir(manifest.join(fixtures)).expect("ler as fixtures") {
                let path = entry.expect("entrada").path();
                let spec = matches!(
                    path.extension().and_then(|e| e.to_str()),
                    Some("tla" | "cfg")
                );
                if path.is_file() && spec {
                    fs::copy(&path, work.join(path.file_name().expect("nome"))).expect("copiar");
                }
            }
        }
        World {
            home: root.join("home"),
            root,
            work,
        }
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_tlc-rs"));
        command.current_dir(&self.work).args(args);
        for (name, _) in std::env::vars() {
            if name.starts_with("TLCRS_") {
                command.env_remove(name);
            }
        }
        command.env("TLCRS_HOME", &self.home);
        command
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().expect("rodar o tlc-rs")
    }

    /// Uma verificação de `Finite` (ou `Ok`) com o histórico ligado e fp e semente fixos.
    pub fn run_checked(&self, extra: &[&str], spec: &str) -> Output {
        let mut args = vec!["--tlcrs-history", "-fp", "0", "-seed", "1"];
        args.extend_from_slice(extra);
        args.push(spec);
        self.run(&args)
    }

    pub fn listing(&self, dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .map(|entries| {
                entries
                    .map(|e| {
                        e.expect("entrada")
                            .file_name()
                            .to_string_lossy()
                            .into_owned()
                    })
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    }

    /// As execuções guardadas (`runs/<hash>/<execução>`), como caminhos.
    pub fn saved_runs(&self) -> Vec<PathBuf> {
        let mut found = Vec::new();
        for hash in self.listing(&self.home.join("runs")) {
            for run in self.listing(&self.home.join("runs").join(&hash)) {
                found.push(self.home.join("runs").join(&hash).join(run));
            }
        }
        found
    }

    pub fn list_rows(&self) -> Vec<Vec<String>> {
        let output = self.run(&["--tlcrs-runs", "list"]);
        assert_eq!(code(&output), 0, "{}", text(&output));
        text(&output)
            .lines()
            .skip(1)
            .filter(|line| !line.starts_with('#'))
            .map(|line| line.split('\t').map(String::from).collect())
            .collect()
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

pub fn text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

pub fn code(output: &Output) -> i32 {
    output.status.code().expect("o processo saiu com um código")
}

pub fn meta(run: &Path) -> Vec<(String, String)> {
    fs::read_to_string(run.join("meta.tsv"))
        .expect("meta.tsv")
        .lines()
        .map(|line| {
            let (key, value) = line.split_once('\t').expect("chave e valor");
            (key.to_string(), value.to_string())
        })
        .collect()
}

pub fn field(run: &Path, key: &str) -> String {
    meta(run)
        .into_iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
        .unwrap_or_else(|| panic!("o meta.tsv não tem {key}"))
}

/// O tempo, o número do processo e a duração, que mudam de uma execução para outra.
pub fn masked(output: &str) -> String {
    output
        .lines()
        .map(|line| {
            if line.starts_with("Finished in ") {
                return "Finished in <TIME>".to_string();
            }
            let mut out = String::new();
            let bytes = line.as_bytes();
            let mut at = 0;
            while at < line.len() {
                let rest = &line[at..];
                let is_time = rest.len() >= 19
                    && rest.as_bytes()[..19]
                        .iter()
                        .enumerate()
                        .all(|(i, b)| match i {
                            4 | 7 => *b == b'-',
                            10 => *b == b' ',
                            13 | 16 => *b == b':',
                            _ => b.is_ascii_digit(),
                        });
                if is_time {
                    out.push_str("<TIME>");
                    at += 19;
                } else if rest.starts_with("[pid: ") {
                    let end = rest.find(']').unwrap_or(rest.len());
                    out.push_str("[pid: <PID>");
                    at += end;
                } else {
                    out.push(bytes[at] as char);
                    at += 1;
                }
            }
            out
        })
        .collect::<Vec<_>>()
        .join("\n")
}
