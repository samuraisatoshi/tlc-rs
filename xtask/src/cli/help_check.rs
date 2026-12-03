//! Os comandos `help-seal` e `help-check` (card CD-TLARS-022): gerar o manifesto de hashes dos
//! textos da ajuda para agents, e rodar o binário em cada tópico e apelido conferindo a saída
//! contra os textos selados. O manifesto versionado em `golden/` é a âncora de fora do binário.

use std::fs;
use std::path::Path;
use std::time::Duration;

use super::options::{canonical, usage, Options};
use crate::app::help_seal::{self, HelpGround};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::CommandRunner;
use crate::infra::program_runner::ProgramRunner;

pub(super) const HELP_SEAL_FLAGS: &[&str] = &["texts", "manifest"];
pub(super) const HELP_CHECK_FLAGS: &[&str] =
    &["binary", "texts", "manifest", "work", "timeout-secs"];

pub(super) const DEFAULT_TEXTS: &str = "tla-cli/src/help/agent-help.txt";
pub(super) const DEFAULT_MANIFEST: &str = "golden/help-seals.tsv";
const DEFAULT_TIMEOUT_SECS: u64 = 30;

/// Lê os textos e grava o manifesto de hashes.
pub(super) fn help_seal(options: &Options) -> Result<()> {
    let texts = options.path_or("texts", DEFAULT_TEXTS);
    let manifest = options.path_or("manifest", DEFAULT_MANIFEST);
    let source = read(&texts)?;
    let text = help_seal::seal(&source)?;
    if let Some(parent) = manifest.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| XtaskError::io(format!("criando {}", parent.display()), e))?;
    }
    fs::write(&manifest, &text)
        .map_err(|e| XtaskError::io(format!("gravando {}", manifest.display()), e))?;
    println!(
        "Manifesto de {} linhas gravado em {} (hash do conjunto: {})",
        text.lines().count() - 1,
        manifest.display(),
        text.lines()
            .nth(1)
            .and_then(|l| l.split('\t').nth(2))
            .unwrap_or("?")
    );
    Ok(())
}

/// Confere o manifesto contra os textos e o binário contra os dois.
pub(super) fn help_check(options: &Options) -> Result<()> {
    let binary = canonical(Path::new(options.required("binary")?))?;
    let timeout = Duration::from_secs(super::options::positive(
        "timeout-secs",
        options.number("timeout-secs")?,
        DEFAULT_TIMEOUT_SECS,
    )?);
    let ground = HelpGround {
        source: read(&options.path_or("texts", DEFAULT_TEXTS))?,
        manifest: read(&options.path_or("manifest", DEFAULT_MANIFEST))?,
    };
    let mut problems: Vec<String> = help_seal::manifest_problems(&ground)
        .into_iter()
        .map(|p| format!("manifesto: {p}"))
        .collect();
    let mut checked = 0;
    if problems.is_empty() {
        let verified = help_seal::verified(&ground).map_err(XtaskError::Corpus)?;
        let work = options.path_or("work", ".oracle-out/help-check");
        if work.exists() {
            return Err(usage(format!(
                "a pasta de trabalho {} já existe; apague-a ou use outra em --work",
                work.display()
            )));
        }
        fs::create_dir_all(&work)
            .map_err(|e| XtaskError::io(format!("criando {}", work.display()), e))?;
        let work = canonical(&work)?;
        let runner = ProgramRunner::for_binary(&binary, timeout)?;
        let mut requests: Vec<(String, Vec<String>)> = help_seal::requests(&verified)
            .into_iter()
            .map(|name| {
                let args = help_seal::request_args(&name);
                (name, args)
            })
            .collect();
        for flag in ["-help", "--help"] {
            requests.push(("general".to_string(), vec![flag.to_string()]));
        }
        // O mesmo texto selado de cada nome também pelo pedido por palavras (card 027).
        for name in help_seal::requests(&verified) {
            requests.push((name.clone(), help_seal::llm_request_args(&name)));
        }
        for (name, args) in &requests {
            let raw = runner.run(args, &work)?;
            checked += 1;
            if let Some(problem) = help_seal::help_problem(&verified, name, &raw) {
                problems.push(format!("{}: {problem}", args.join(" ")));
            }
        }
        // Cada sinônimo (card 028): um tópico só pede o texto selado dele; vários é ambíguo e
        // tem de ser recusado com a lista dos tópicos.
        for (term, topics) in help_seal::synonym_groups(&verified) {
            let args = help_seal::llm_request_args(&term);
            let raw = runner.run(&args, &work)?;
            checked += 1;
            let problem = match topics.as_slice() {
                [topic] => help_seal::help_problem(&verified, topic, &raw),
                several => help_seal::ambiguous_problem(&raw, several),
            };
            if let Some(problem) = problem {
                problems.push(format!("{}: {problem}", args.join(" ")));
            }
        }
        let _ = fs::remove_dir_all(&work);
    }
    println!(
        "Ajuda para agents: pedidos conferidos {checked} | problemas {}",
        problems.len()
    );
    for problem in &problems {
        println!("! {problem}");
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(XtaskError::Process(format!(
            "a ajuda do binário não confere com o selo em {} caso(s); veja acima",
            problems.len()
        )))
    }
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|e| XtaskError::io(format!("lendo {}", path.display()), e))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(flags: &[&str], args: &[&str]) -> Options {
        Options::parse(args.iter().map(|a| a.to_string()), flags).expect("parse")
    }

    #[test]
    fn help_check_without_a_binary_is_a_usage_error() {
        let error = help_check(&parse(HELP_CHECK_FLAGS, &[])).expect_err("falta --binary");
        assert_eq!(error.exit_code(), 2);
    }

    #[test]
    fn help_seal_writes_the_manifest_of_the_given_texts() {
        let dir = std::env::temp_dir().join(format!("xtask-help-seal-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let texts = dir.join("texts.txt");
        let manifest = dir.join("sub").join("seals.tsv");
        fs::write(&texts, "@topic general\nhello\n").unwrap();
        help_seal(&parse(
            HELP_SEAL_FLAGS,
            &[
                "--texts",
                texts.to_str().unwrap(),
                "--manifest",
                manifest.to_str().unwrap(),
            ],
        ))
        .expect("selar");
        let written = fs::read_to_string(&manifest).unwrap();
        assert!(written.starts_with("topic\tbytes\tsha256\n*\t"));
        assert!(written.contains("\ngeneral\t6\t"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn help_seal_refuses_texts_that_are_not_plain_ascii() {
        let dir = std::env::temp_dir().join(format!("xtask-help-seal-bad-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let texts = dir.join("texts.txt");
        fs::write(&texts, "@topic general\n\u{1b}[1mhello\n").unwrap();
        let error = help_seal(&parse(
            HELP_SEAL_FLAGS,
            &[
                "--texts",
                texts.to_str().unwrap(),
                "--manifest",
                dir.join("m.tsv").to_str().unwrap(),
            ],
        ))
        .expect_err("recusar");
        assert!(error.to_string().contains("malformados"), "{error}");
        assert!(!dir.join("m.tsv").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
