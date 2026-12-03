//! A integridade da ajuda (card CD-TLARS-022), provada com o binário como processo: uma cópia do
//! executável com um byte do texto da ajuda alterado não imprime o texto, avisa no erro padrão e
//! sai com 3; e o limite do selo, também medido: quem troca o texto e os hashes embutidos juntos
//! engana a conferência de dentro do binário, e só o manifesto de fora (`golden/help-seals.tsv`)
//! mostra a troca.
//!
//! No macOS o executável alterado perde a assinatura de código e o sistema o mata ao executar; o
//! teste o reassina (modo ad hoc) com `codesign`, e sem ele não há como provar nada e o teste não
//! roda. A cópia sem alteração, reassinada do mesmo jeito, é o controle: imprime a ajuda.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tla_seal::{sha256_hex, Corpus, Manifest};

const TEXTS: &str = include_str!("../src/help/agent-help.txt");
const GOLDEN: &str = include_str!("../../golden/help-seals.tsv");
/// Uma frase que só existe no texto da ajuda geral.
const NEEDLE: &[u8] = b"Reader: an LLM agent calling this program as a tool.";
const FORGED: &[u8] = b"Reader: an LLM agent calling this program as a t00l.";

struct Copy {
    dir: PathBuf,
    binary: PathBuf,
}

impl Copy {
    fn new(label: &str) -> Copy {
        let dir =
            Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("criar a pasta do teste");
        let binary = dir.join("tlc-rs");
        fs::copy(env!("CARGO_BIN_EXE_tlc-rs"), &binary).expect("copiar o binário");
        Copy { dir, binary }
    }

    /// Reassina a cópia onde o sistema exige; `false` se não deu para reassinar.
    fn resign(&self) -> bool {
        if !cfg!(target_os = "macos") {
            return true;
        }
        Command::new("codesign")
            .args(["--force", "--sign", "-"])
            .arg(&self.binary)
            .output()
            .map(|out| out.status.success())
            .unwrap_or(false)
    }

    fn run(&self, args: &[&str]) -> Output {
        let mut command = Command::new(&self.binary);
        command.args(args);
        for (name, _) in std::env::vars() {
            if name.starts_with("TLCRS_") {
                command.env_remove(name);
            }
        }
        command.output().expect("rodar a cópia do tlc-rs")
    }

    fn bytes(&self) -> Vec<u8> {
        fs::read(&self.binary).expect("ler a cópia")
    }

    fn write(&self, bytes: &[u8]) {
        fs::write(&self.binary, bytes).expect("gravar a cópia");
    }
}

impl Drop for Copy {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// Onde `needle` aparece em `haystack`: tem de ser um lugar só, senão o teste não prova nada.
fn only_place(haystack: &[u8], needle: &[u8]) -> usize {
    let places: Vec<usize> = haystack
        .windows(needle.len())
        .enumerate()
        .filter(|(_, window)| *window == needle)
        .map(|(at, _)| at)
        .collect();
    assert_eq!(
        places.len(),
        1,
        "`{}` aparece {} vezes no binário",
        String::from_utf8_lossy(needle),
        places.len()
    );
    places[0]
}

fn replace_once(bytes: &mut [u8], old: &[u8], new: &[u8]) {
    assert_eq!(
        old.len(),
        new.len(),
        "a troca não muda o tamanho do arquivo"
    );
    let at = only_place(bytes, old);
    bytes[at..at + old.len()].copy_from_slice(new);
}

fn text_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn an_untouched_resigned_copy_prints_the_help_as_the_control_of_the_other_tests() {
    let copy = Copy::new("help-control");
    if !copy.resign() {
        eprintln!("sem codesign: não há como provar a integridade neste sistema");
        return;
    }
    let output = copy.run(&["-h"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(text_of(&output).starts_with("tlc-rs agent help\n"));
}

#[test]
fn a_changed_byte_in_the_help_text_is_not_printed_and_the_program_exits_with_3() {
    let copy = Copy::new("help-tampered");
    let mut bytes = copy.bytes();
    replace_once(&mut bytes, NEEDLE, FORGED);
    copy.write(&bytes);
    if !copy.resign() {
        eprintln!("sem codesign: não há como provar a integridade neste sistema");
        return;
    }
    for args in [
        vec!["-h"],
        vec!["-workers", "-h"],
        vec!["--help"],
        vec!["limits", "-help"],
    ] {
        let output = copy.run(&args);
        let (stdout, stderr) = (
            text_of(&output),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        );
        assert_eq!(output.status.code(), Some(3), "{args:?}: {stderr}");
        assert_eq!(
            stdout, "",
            "{args:?}: nada do texto alterado vai à saída padrão"
        );
        assert!(stderr.contains("did not print its help"), "{stderr}");
        assert!(stderr.contains("do not match their seal"), "{stderr}");
        assert!(
            stderr.contains("compare the SHA-256 of the executable"),
            "{stderr}"
        );
        assert!(!stderr.contains("t00l") && !stdout.contains("t00l"));
    }
}

#[test]
fn replacing_the_embedded_hashes_together_with_the_text_fools_the_binary_but_not_the_manifest() {
    let copy = Copy::new("help-forged");
    // O atacante que sabe calcular SHA-256 troca o texto e as linhas do manifesto embutido.
    let forged_texts = TEXTS.replacen(
        std::str::from_utf8(NEEDLE).unwrap(),
        std::str::from_utf8(FORGED).unwrap(),
        1,
    );
    let honest = Manifest::seal(TEXTS, &Corpus::parse(TEXTS).unwrap());
    let forged = Manifest::seal(&forged_texts, &Corpus::parse(&forged_texts).unwrap());
    let mut bytes = copy.bytes();
    replace_once(&mut bytes, NEEDLE, FORGED);
    for row in ["*", "general"] {
        let old = honest.row(row).unwrap().sha256.as_bytes().to_vec();
        let new = forged.row(row).unwrap().sha256.as_bytes().to_vec();
        replace_once(&mut bytes, &old, &new);
    }
    copy.write(&bytes);
    if !copy.resign() {
        eprintln!("sem codesign: não há como provar o limite neste sistema");
        return;
    }
    let output = copy.run(&["-h"]);
    let printed = text_of(&output);
    // O limite: de dentro do binário a troca não se vê, e o texto alterado é impresso...
    assert_eq!(output.status.code(), Some(0));
    assert!(
        printed.contains("as a t00l."),
        "o binário forjado imprime o texto forjado"
    );
    // ... e a âncora de fora a mostra: o hash do texto impresso não é o do manifesto versionado.
    let body = printed.trim_end_matches('\n');
    let text = &body[..body.rfind('\n').expect("linha do selo") + 1];
    let anchored = GOLDEN
        .lines()
        .find_map(|line| line.strip_prefix("general\t"))
        .and_then(|rest| rest.split('\t').nth(1))
        .expect("linha do tópico geral no manifesto versionado");
    assert_ne!(sha256_hex(text.as_bytes()), anchored);
}
