//! O hash do trabalho (card CD-TLARS-020): o SHA-256 do que o programa leu (o texto da spec, dos módulos do usuário que ela carrega e do `.cfg`), das opções explícitas que mudam a saída e da versão do `tlc-rs`.
//!
//! Não entram os limites `--tlcrs-*`, os caminhos, o ambiente, o diretório de trabalho, as opções sem efeito nem o que o programa sorteia (o `-fp` e a semente só entram se o usuário os deu). As opções entram com o texto que o usuário escreveu (`-workers auto` é `auto`, não o número de núcleos da máquina): o mesmo trabalho tem o mesmo hash em qualquer máquina. O nome do `.cfg` também não entra, só o conteúdo. O hash cobre o que foi lido: uma spec que falha na leitura tem o hash do que chegou a ser lido.

use tla_msg::reads::ReadFile;
use tla_seal::{to_hex, Sha256};

/// A marca de domínio e de formato: mudar a codificação muda este texto.
const DOMAIN: &str = "tlc-rs job v1\n";

/// O hash do trabalho em hexadecimal minúsculo (64 caracteres). `options` são as opções explícitas
/// (nome e texto dado); se o mesmo nome aparece duas vezes, o último vale.
pub fn job_hash(files: &[ReadFile], options: &[(String, String)], release: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(DOMAIN.as_bytes());
    field(&mut hasher, "release", release.as_bytes());
    let mut sorted: Vec<&ReadFile> = files.iter().collect();
    sorted.sort_by(|a, b| (&a.name, &a.path).cmp(&(&b.name, &b.path)));
    for file in sorted {
        // O nome do `.cfg` não faz parte do trabalho: só o conteúdo.
        let name = if file.name.ends_with(".cfg") {
            "cfg"
        } else {
            file.name.as_str()
        };
        field(&mut hasher, "file", name.as_bytes());
        field(&mut hasher, "bytes", &file.bytes);
    }
    let mut last: Vec<(&str, &str)> = Vec::new();
    for (name, value) in options {
        match last.iter_mut().find(|(known, _)| known == name) {
            Some(entry) => entry.1 = value,
            None => last.push((name, value)),
        }
    }
    last.sort();
    for (name, value) in last {
        field(&mut hasher, "option", name.as_bytes());
        field(&mut hasher, "value", value.as_bytes());
    }
    to_hex(&hasher.finish())
}

/// Um campo com marca e tamanho, para que nenhuma concatenação seja ambígua.
fn field(hasher: &mut Sha256, label: &str, bytes: &[u8]) {
    hasher.update(format!("{label}:{}:", bytes.len()).as_bytes());
    hasher.update(bytes);
    hasher.update(b"\n");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, bytes: &str) -> ReadFile {
        ReadFile {
            path: format!("/somewhere/{name}"),
            name: name.to_string(),
            bytes: bytes.as_bytes().to_vec(),
        }
    }

    fn options(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect()
    }

    fn base() -> Vec<ReadFile> {
        vec![
            file("Main.tla", "---- MODULE Main ----"),
            file("Mod.tla", "---- MODULE Mod ----"),
            file("Main.cfg", "INIT Init"),
        ]
    }

    fn hash(files: &[ReadFile], opts: &[(&str, &str)]) -> String {
        job_hash(files, &options(opts), "tlc-rs 0.1.0")
    }

    #[test]
    fn the_same_job_has_the_same_64_hex_hash_whatever_the_order_of_reading() {
        let a = hash(&base(), &[("-fp", "3")]);
        assert_eq!(a.len(), 64);
        assert!(a
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
        let mut reordered = base();
        reordered.reverse();
        assert_eq!(hash(&reordered, &[("-fp", "3")]), a);
    }

    #[test]
    fn the_hash_is_stable_across_machines_for_a_fixed_input() {
        // Um valor fixo, calculado à parte (em Python, com `hashlib`) sobre a codificação
        // `tlc-rs job v1\n`, `release:12:tlc-rs 0.1.0\n`, os arquivos em ordem de nome (o `.cfg`
        // como `cfg`) e as opções em ordem de nome, cada campo como `rótulo:tamanho:bytes\n`. Se a
        // codificação mudar, este teste obriga a trocar a marca de domínio.
        let files = vec![file("A.tla", "x"), file("A.cfg", "y")];
        let value = job_hash(&files, &options(&[("-deadlock", "1")]), "tlc-rs 0.1.0");
        assert_eq!(
            value, "3ef4da60565273ba06e66ae56aec15f4d5ce149e0b3c641c0213ebddef289b39",
            "mude a marca de domínio ao mudar a codificação (valor atual: {value})"
        );
    }

    #[test]
    fn a_change_in_the_spec_a_module_or_the_config_changes_the_hash() {
        let original = hash(&base(), &[]);
        for position in 0..3 {
            let mut changed = base();
            changed[position].bytes.push(b' ');
            assert_ne!(hash(&changed, &[]), original, "arquivo {position}");
        }
        let mut renamed = base();
        renamed[1].name = "Other.tla".to_string();
        assert_ne!(hash(&renamed, &[]), original, "o nome de um módulo importa");
        let mut extra = base();
        extra.push(file("More.tla", ""));
        assert_ne!(hash(&extra, &[]), original);
    }

    #[test]
    fn the_name_and_the_folder_of_the_config_do_not_matter_only_its_content() {
        let original = hash(&base(), &[]);
        let mut moved = base();
        moved[2].name = "Elsewhere.cfg".to_string();
        moved[2].path = "/other/Elsewhere.cfg".to_string();
        assert_eq!(hash(&moved, &[]), original);
        let mut folders = base();
        for f in &mut folders {
            f.path = format!("/a/different/folder/{}", f.name);
        }
        assert_eq!(hash(&folders, &[]), original, "os caminhos não entram");
    }

    #[test]
    fn explicit_options_change_the_hash_in_any_order_and_the_last_value_wins() {
        let plain = hash(&base(), &[]);
        let with = hash(&base(), &[("-fp", "3"), ("-seed", "7")]);
        assert_ne!(with, plain);
        assert_eq!(hash(&base(), &[("-seed", "7"), ("-fp", "3")]), with);
        assert_ne!(hash(&base(), &[("-fp", "4"), ("-seed", "7")]), with);
        assert_eq!(
            hash(&base(), &[("-fp", "1"), ("-seed", "7"), ("-fp", "3")]),
            with
        );
    }

    #[test]
    fn what_the_user_wrote_is_hashed_not_what_the_machine_resolved() {
        // `-workers auto` é `auto` em toda máquina.
        let auto = hash(&base(), &[("-workers", "auto")]);
        assert_ne!(auto, hash(&base(), &[("-workers", "8")]));
        assert_eq!(auto, hash(&base(), &[("-workers", "auto")]));
    }

    #[test]
    fn the_version_of_the_program_is_part_of_the_job() {
        let a = job_hash(&base(), &[], "tlc-rs 0.1.0");
        assert_ne!(a, job_hash(&base(), &[], "tlc-rs 0.1.1"));
    }

    #[test]
    fn fields_cannot_be_confused_by_moving_bytes_between_them() {
        let one = vec![file("a", "bc")];
        let other = vec![file("ab", "c")];
        assert_ne!(hash(&one, &[]), hash(&other, &[]));
        assert_ne!(
            hash(&base(), &[("-fp", "1"), ("-seed", "23")]),
            hash(&base(), &[("-fp", "12"), ("-seed", "3")])
        );
    }
}
