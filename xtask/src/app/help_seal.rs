//! Caso de uso do selo da ajuda para agents (card CD-TLARS-022): gerar o manifesto de hashes a partir dos textos e conferir que o binário imprime, para cada tópico e apelido, exatamente o texto selado, com a linha do selo certa, código 0, erro padrão vazio e só ASCII imprimível. É a âncora de fora do binário: o manifesto fica versionado em `golden/`.

use tla_seal::{sha256_hex, Corpus, Manifest, Verified};

use crate::domain::errors::{Result, XtaskError};
use crate::domain::run::{RawRun, RunStatus};

/// O arquivo de textos e o manifesto, como estão em disco.
pub struct HelpGround {
    pub source: String,
    pub manifest: String,
}

/// O manifesto dos textos de `source`: o conteúdo de `golden/help-seals.tsv`.
pub fn seal(source: &str) -> Result<String> {
    let corpus = Corpus::parse(source)
        .map_err(|e| XtaskError::Corpus(format!("os textos da ajuda estão malformados: {e}")))?;
    Ok(Manifest::seal(source, &corpus).render())
}

/// O conjunto conferido contra o manifesto, ou o que não bate.
pub fn verified(ground: &HelpGround) -> std::result::Result<Verified, String> {
    tla_seal::verify(&ground.source, &ground.manifest).map_err(|e| e.to_string())
}

/// O que o manifesto em disco tem de errado em relação aos textos: o que o binário recusaria.
pub fn manifest_problems(ground: &HelpGround) -> Vec<String> {
    let verified = match verified(ground) {
        Ok(verified) => verified,
        Err(problem) => return vec![problem],
    };
    let mut problems = Vec::new();
    for topic in verified.corpus().topics() {
        if let Err(problem) = verified.seal(&topic.name) {
            problems.push(problem.to_string());
        }
    }
    problems
}

/// Todo nome que pede um tópico: os tópicos e os apelidos, na ordem do arquivo.
pub fn requests(verified: &Verified) -> Vec<String> {
    let corpus = verified.corpus();
    let mut names: Vec<String> = corpus.topics().iter().map(|t| t.name.clone()).collect();
    names.extend(corpus.aliases().iter().map(|(alias, _)| alias.clone()));
    names
}

/// A linha de comando que pede a ajuda de um nome com `<nome> -h`. O tópico `--help-llm` é a
/// exceção: depois de `--help-llm` tudo é palavra do pedido, e `--help-llm -h` pediria o tópico
/// `-h`, então o tópico se pede com a opção repetida.
pub fn request_args(name: &str) -> Vec<String> {
    match name {
        "general" => vec!["-h".to_string()],
        "--help-llm" => llm_request_args(name),
        _ => vec![name.to_string(), "-h".to_string()],
    }
}

/// Os sinônimos do texto agrupados por termo, na ordem do arquivo: o termo e os tópicos a que ele
/// leva, na ordem das linhas (card 028). Um termo com um tópico só pede o texto dele; com vários,
/// é ambíguo e o programa recusa o pedido listando os tópicos nessa mesma ordem.
pub fn synonym_groups(verified: &Verified) -> Vec<(String, Vec<String>)> {
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for (term, topic) in verified.corpus().synonyms() {
        match groups.iter_mut().find(|(known, _)| known == term) {
            Some((_, topics)) => topics.push(topic.clone()),
            None => groups.push((term.clone(), vec![topic.clone()])),
        }
    }
    groups
}

/// O que há de errado na execução de um `--help-llm <termo ambíguo>`; `None` se a recusa vale: a
/// de qualquer palavra que não cabe, e uma mensagem que lista os `topics` do termo, em ordem.
pub fn ambiguous_problem(raw: &RawRun, topics: &[String]) -> Option<String> {
    if let Some(problem) = help_refusal_problem(raw) {
        return Some(problem);
    }
    let listed = format!("fits several topics: {}.", topics.join(", "));
    if !String::from_utf8_lossy(&raw.stderr).contains(&listed) {
        return Some(format!("o erro padrão não traz {listed:?}"));
    }
    None
}

/// A linha de comando que pede a ajuda de um nome por palavras (card 027): `--help-llm <nome>`.
pub fn llm_request_args(name: &str) -> Vec<String> {
    vec!["--help-llm".to_string(), name.to_string()]
}

/// O tópico que uma linha de comando de ajuda pede: o argumento antes do pedido de ajuda, se for
/// um tópico ou apelido; senão, o geral. Com `--help-llm` (card 027) o pedido são as palavras que
/// vêm depois dele, e vale a última que for tópico ou apelido (as outras só dão contexto).
pub fn topic_of_args(verified: &Verified, args: &[String]) -> String {
    if let Some(at) = args.iter().position(|arg| arg == "--help-llm") {
        return args[at + 1..]
            .iter()
            .rfind(|word| verified.corpus().topic(word).is_some())
            .map_or("general", String::as_str)
            .to_string();
    }
    args.iter()
        .rposition(|arg| matches!(arg.as_str(), "-h" | "-help" | "--help"))
        .and_then(|at| at.checked_sub(1))
        .map(|before| args[before].as_str())
        .filter(|name| verified.corpus().topic(name).is_some())
        .unwrap_or("general")
        .to_string()
}

/// O que há de errado na execução de um `--help-llm` que devia ser recusado; `None` se a recusa
/// vale: código 1, nada no padrão e, no erro padrão, só ASCII imprimível que começa com a
/// mensagem da opção (sem a linha de versão nem a lista de uso do jar).
pub fn help_refusal_problem(raw: &RawRun) -> Option<String> {
    if raw.status != RunStatus::Exited(1) {
        return Some(format!("término {} em vez de exit:1", raw.status.label()));
    }
    if !raw.stdout.is_empty() {
        return Some("o padrão não está vazio".to_string());
    }
    if let Some(bad) = raw
        .stderr
        .iter()
        .find(|byte| **byte != b'\n' && !(0x20..=0x7e).contains(*byte))
    {
        return Some(format!(
            "byte 0x{bad:02x} fora do ASCII imprimível no erro padrão"
        ));
    }
    let error = String::from_utf8_lossy(&raw.stderr);
    if !error.starts_with("Error: --help-llm: ") {
        return Some(format!(
            "o erro padrão não começa com a mensagem da opção: {}",
            error.lines().next().unwrap_or("")
        ));
    }
    None
}

/// O que há de errado na execução que devia imprimir a ajuda de `name`; `None` se está certa.
pub fn help_problem(verified: &Verified, name: &str, raw: &RawRun) -> Option<String> {
    if raw.status != RunStatus::Exited(0) {
        return Some(format!("término {} em vez de exit:0", raw.status.label()));
    }
    if !raw.stderr.is_empty() {
        return Some("o erro padrão não está vazio".to_string());
    }
    if let Some(bad) = raw
        .stdout
        .iter()
        .find(|byte| **byte != b'\n' && !(0x20..=0x7e).contains(*byte))
    {
        return Some(format!("byte 0x{bad:02x} fora do ASCII imprimível"));
    }
    let sealed = match verified.seal(name) {
        Ok(Some(sealed)) => sealed,
        Ok(None) => return Some(format!("o tópico {name} não existe nos textos")),
        Err(problem) => return Some(problem.to_string()),
    };
    let stdout = raw.stdout_text();
    let Some(split) = stdout.trim_end_matches('\n').rfind('\n').map(|at| at + 1) else {
        return Some("a saída não tem texto e linha de selo".to_string());
    };
    let (text, line) = stdout.split_at(split);
    if text != sealed.text {
        return Some("o texto impresso difere do texto selado".to_string());
    }
    let prefix = format!(
        "seal: sha256:{} topic:{} corpus:sha256:{} release:",
        sealed.digest, sealed.topic, sealed.corpus_digest
    );
    match line
        .strip_suffix('\n')
        .and_then(|l| l.strip_prefix(&prefix))
    {
        Some(release) if !release.is_empty() => {}
        _ => {
            return Some(format!(
                "a linha do selo não é a esperada: {}",
                line.trim_end()
            ))
        }
    }
    if sha256_hex(text.as_bytes()) != sealed.digest {
        return Some("o hash do texto impresso não é o do selo".to_string());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    const SOURCE: &str = "@topic general\nhello\n@topic -x\nx text\n@alias --xx -x\n";

    fn ground() -> HelpGround {
        HelpGround {
            source: SOURCE.to_string(),
            manifest: seal(SOURCE).unwrap(),
        }
    }

    fn raw(stdout: &str, status: RunStatus, stderr: &str) -> RawRun {
        RawRun {
            status,
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
            elapsed: Duration::ZERO,
        }
    }

    fn printed(verified: &Verified, name: &str) -> String {
        verified.seal(name).unwrap().unwrap().output("tlc-rs 0.1.0")
    }

    #[test]
    fn a_manifest_made_from_the_texts_has_no_problems_and_an_edited_text_has_one() {
        assert!(manifest_problems(&ground()).is_empty());
        let edited = HelpGround {
            source: SOURCE.replace("hello", "hellp"),
            manifest: seal(SOURCE).unwrap(),
        };
        assert_eq!(manifest_problems(&edited).len(), 1);
    }

    #[test]
    fn every_topic_and_alias_is_requested_by_its_own_command_line() {
        let ground = ground();
        let verified = verified(&ground).unwrap();
        assert_eq!(requests(&verified), ["general", "-x", "--xx"]);
        assert_eq!(request_args("general"), ["-h"]);
        assert_eq!(request_args("-x"), ["-x", "-h"]);
        // Depois de `--help-llm` tudo é palavra: o tópico dele se pede com a opção repetida.
        assert_eq!(request_args("--help-llm"), ["--help-llm", "--help-llm"]);
        assert_eq!(llm_request_args("-x"), ["--help-llm", "-x"]);
        assert_eq!(llm_request_args("general"), ["--help-llm", "general"]);
    }

    #[test]
    fn the_topic_of_a_help_line_is_the_known_argument_before_the_help_flag() {
        let ground = ground();
        let verified = verified(&ground).unwrap();
        let args = |line: &str| line.split(' ').map(String::from).collect::<Vec<_>>();
        assert_eq!(topic_of_args(&verified, &args("-h")), "general");
        assert_eq!(topic_of_args(&verified, &args("-help")), "general");
        assert_eq!(topic_of_args(&verified, &args("--xx --help")), "--xx");
        assert_eq!(topic_of_args(&verified, &args("-x -h")), "-x");
        assert_eq!(topic_of_args(&verified, &args("Spec.tla -h")), "general");
        assert_eq!(topic_of_args(&verified, &args("-bogus -h")), "general");
    }

    #[test]
    fn the_topic_of_a_help_llm_line_is_the_last_word_that_names_a_topic() {
        let ground = ground();
        let verified = verified(&ground).unwrap();
        let args = |line: &str| line.split(' ').map(String::from).collect::<Vec<_>>();
        assert_eq!(topic_of_args(&verified, &args("--help-llm")), "general");
        assert_eq!(topic_of_args(&verified, &args("--help-llm -x")), "-x");
        assert_eq!(topic_of_args(&verified, &args("--help-llm -x 4")), "-x");
        assert_eq!(topic_of_args(&verified, &args("--help-llm --xx")), "--xx");
        assert_eq!(
            topic_of_args(&verified, &args("Spec.tla --help-llm -x")),
            "-x"
        );
        assert_eq!(topic_of_args(&verified, &args("-h --help-llm -x")), "-x");
    }

    #[test]
    fn the_synonyms_are_grouped_by_term_in_the_order_of_the_file() {
        let source = format!("{SOURCE}@synonym both general\n@synonym one -x\n@synonym both -x\n");
        let plain = ground();
        assert!(synonym_groups(&verified(&plain).unwrap()).is_empty());
        let ground = HelpGround {
            manifest: seal(&source).unwrap(),
            source,
        };
        let verified = verified(&ground).unwrap();
        assert_eq!(
            synonym_groups(&verified),
            [
                (
                    "both".to_string(),
                    vec!["general".to_string(), "-x".to_string()]
                ),
                ("one".to_string(), vec!["-x".to_string()])
            ]
        );
    }

    #[test]
    fn an_ambiguous_synonym_is_refused_and_the_message_lists_its_topics_in_order() {
        let topics = vec!["general".to_string(), "-x".to_string()];
        let listed =
            "Error: --help-llm: 'both' fits several topics: general, -x. Ask for one of them.\n";
        assert_eq!(
            ambiguous_problem(&raw("", RunStatus::Exited(1), listed), &topics),
            None
        );
        let reversed =
            "Error: --help-llm: 'both' fits several topics: -x, general. Ask for one of them.\n";
        assert!(
            ambiguous_problem(&raw("", RunStatus::Exited(1), reversed), &topics)
                .unwrap()
                .contains("fits several topics: general, -x.")
        );
        assert!(
            ambiguous_problem(&raw("", RunStatus::Exited(0), listed), &topics)
                .unwrap()
                .contains("em vez de exit:1")
        );
    }

    #[test]
    fn a_refused_help_llm_is_exit_one_with_nothing_on_stdout_and_a_clean_error() {
        let clean = "Error: --help-llm: no topic is named '-x'. Topics: general.\n";
        assert_eq!(
            help_refusal_problem(&raw("", RunStatus::Exited(1), clean)),
            None
        );
        let problem = |stdout: &str, status, stderr: &str| {
            help_refusal_problem(&raw(stdout, status, stderr)).expect("problema")
        };
        assert!(problem("", RunStatus::Exited(0), clean).contains("em vez de exit:1"));
        assert!(problem("texto\n", RunStatus::Exited(1), clean).contains("padrão não está vazio"));
        assert!(problem("", RunStatus::Exited(1), "TLC2 Version 2.19\n").contains("não começa"));
        assert!(
            problem("", RunStatus::Exited(1), "Error: --help-llm: \u{1b}[0m\n")
                .contains("fora do ASCII")
        );
    }

    #[test]
    fn the_exact_sealed_output_has_no_problem() {
        let ground = ground();
        let verified = verified(&ground).unwrap();
        for name in ["general", "-x", "--xx"] {
            let output = printed(&verified, name);
            assert_eq!(
                help_problem(&verified, name, &raw(&output, RunStatus::Exited(0), "")),
                None
            );
        }
    }

    #[test]
    fn what_differs_from_the_sealed_output_is_a_problem() {
        let ground = ground();
        let verified = verified(&ground).unwrap();
        let output = printed(&verified, "general");
        let problem = |run: RawRun| help_problem(&verified, "general", &run).expect("problema");
        assert!(problem(raw(&output, RunStatus::Exited(1), "")).contains("exit:1"));
        assert!(problem(raw(&output, RunStatus::Exited(0), "x")).contains("erro padrão"));
        assert!(problem(raw(
            &output.replace("hello", "hellp"),
            RunStatus::Exited(0),
            ""
        ))
        .contains("difere"));
        assert!(
            problem(raw(&format!("\u{1b}[1m{output}"), RunStatus::Exited(0), "")).contains("0x1b")
        );
        assert!(problem(raw("hello\n", RunStatus::Exited(0), "")).contains("selo"));
        let wrong_line = output.replace("topic:general", "topic:other");
        assert!(problem(raw(&wrong_line, RunStatus::Exited(0), "")).contains("não é a esperada"));
        assert!(help_problem(
            &verified,
            "missing",
            &raw(&output, RunStatus::Exited(0), "")
        )
        .unwrap()
        .contains("não existe"));
    }
}
