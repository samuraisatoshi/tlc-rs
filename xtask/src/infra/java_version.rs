//! A versão do `java` que as réguas vão usar: o `-version` do JDK escreve a dela em stderr, não em
//! stdout.

use std::process::Command;

use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::JavaProbe;

pub struct PathJava;

impl JavaProbe for PathJava {
    fn version(&self, java: &str) -> Result<String> {
        let context = format!("{java} -version");
        let output = Command::new(java)
            .arg("-version")
            .output()
            .map_err(|source| XtaskError::Spawn {
                context: context.clone(),
                source,
            })?;
        let text = String::from_utf8_lossy(&output.stderr);
        parse_version(&text)
            .or_else(|| {
                let stdout = String::from_utf8_lossy(&output.stdout);
                parse_version(&stdout)
            })
            .ok_or_else(|| {
                XtaskError::Process(format!(
                    "{context} não disse a versão: {}",
                    first_line(&text)
                ))
            })
    }
}

/// `openjdk version "27.0.1.1" 2026-11-17` → `openjdk 27.0.1.1`; `java version "1.8.0_402"` →
/// `java 1.8.0_402`.
fn parse_version(text: &str) -> Option<String> {
    let line = first_line(text);
    let quoted = line.split('"').nth(1)?;
    let vendor = line.split_whitespace().next()?;
    Some(format!("{vendor} {quoted}"))
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or_default().trim()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_vendor_and_the_quoted_version_of_each_jdk_layout() {
        let openjdk = "openjdk version \"27.0.1.1\" 2026-11-17\nOpenJDK Runtime Environment (build 27.0.1.1+1)\n";
        assert_eq!(parse_version(openjdk).as_deref(), Some("openjdk 27.0.1.1"));
        let oracle = "java version \"1.8.0_402\"\nJava(TM) SE Runtime Environment\n";
        assert_eq!(parse_version(oracle).as_deref(), Some("java 1.8.0_402"));
        let temurin = "openjdk version \"21.0.4\" 2024-07-16 LTS\n";
        assert_eq!(parse_version(temurin).as_deref(), Some("openjdk 21.0.4"));
    }

    #[test]
    fn without_a_quoted_version_there_is_nothing_to_report() {
        assert_eq!(parse_version(""), None);
        assert_eq!(parse_version("erro: java nao encontrado"), None);
    }

    #[test]
    fn an_absent_java_binary_is_a_spawn_error_and_not_a_panic() {
        let error = PathJava
            .version("java-que-nao-existe-tlars")
            .expect_err("deveria falhar");
        assert!(
            error.to_string().contains("java-que-nao-existe-tlars"),
            "{error}"
        );
    }
}
