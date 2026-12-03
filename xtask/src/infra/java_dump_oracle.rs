//! O oráculo dos dumps sobre o jar pinado: roda a ferramenta de medição (`TokenDump.java` ou
//! `CfgDump.java`) com o jar no classpath, uma única JVM para todos os arquivos, confere que cada
//! entrada ganhou o seu dump e grava o manifesto dos dumps.

use std::fs;
use std::process::{Command, Stdio};
use std::time::Instant;

use super::process_runner::{collect, drain, wait_with_deadline};
use super::sha256::sha256_hex_of;
use crate::domain::dump::{dump_file_name, DumpRequest};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::DumpOracle;
use crate::domain::run::RunStatus;
use crate::domain::spec_case::slug_of;

pub struct JavaDumpOracle;

impl DumpOracle for JavaDumpOracle {
    fn dump(&self, request: &DumpRequest) -> Result<()> {
        let tool_source = request.tool_dir.join(request.kind.tool_file());
        for (what, path) in [
            ("o jar", &request.jar),
            ("a pasta de saída", &request.out_dir),
            ("a pasta das ferramentas", &request.tool_dir),
        ] {
            if !path.is_absolute() {
                return Err(XtaskError::Usage(format!(
                    "{what} ({}) precisa ter caminho absoluto",
                    path.display()
                )));
            }
        }
        fs::create_dir_all(&request.out_dir)
            .map_err(|e| XtaskError::io(format!("criando {}", request.out_dir.display()), e))?;
        let list = request.out_dir.join("list.tsv");
        let lines: String = request
            .inputs
            .iter()
            .map(|input| format!("{}\t{}\n", slug_of(&input.id), input.path.display()))
            .collect();
        fs::write(&list, lines)
            .map_err(|e| XtaskError::io(format!("gravando {}", list.display()), e))?;

        let started = Instant::now();
        let mut child = Command::new(&request.java)
            .arg("-cp")
            .arg(&request.jar)
            .arg(&tool_source)
            .arg(&request.out_dir)
            .arg(&list)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|source| XtaskError::Spawn {
                context: format!("{} para o dump de {}", request.java, request.kind.label()),
                source,
            })?;
        let id = format!("o dump de {}", request.kind.label());
        let stdout = drain(child.stdout.take());
        let stderr = drain(child.stderr.take());
        let status = wait_with_deadline(&mut child, started, request.timeout, &id)?;
        let stdout = String::from_utf8_lossy(&collect(stdout, &id)?).into_owned();
        let stderr = String::from_utf8_lossy(&collect(stderr, &id)?).into_owned();
        if status != RunStatus::Exited(0) {
            return Err(XtaskError::Process(format!(
                "a ferramenta de dump terminou com {}; stdout: {}; stderr: {}",
                status.label(),
                stdout.trim(),
                stderr.trim()
            )));
        }
        ensure_dumps(request)?;
        write_manifest(request)
    }
}

/// Um dump faltando seria lido como "sem dump" e passaria despercebido; melhor falhar aqui.
pub(super) fn ensure_dumps(request: &DumpRequest) -> Result<()> {
    for input in &request.inputs {
        let dump = request
            .out_dir
            .join(dump_file_name(request.kind, &input.id));
        if !dump.is_file() {
            return Err(XtaskError::Process(format!(
                "a ferramenta de dump não gravou {} para {}",
                dump.display(),
                input.id
            )));
        }
    }
    Ok(())
}

/// O manifesto `manifest.tsv`: `id`, número de linhas e SHA-256 de cada dump, em TSV com
/// cabeçalho. É o que se versiona; os dumps inteiros ficam só na máquina.
pub(super) fn write_manifest(request: &DumpRequest) -> Result<()> {
    let mut text = String::from("id\tlines\tsha256\n");
    for input in &request.inputs {
        let path = request
            .out_dir
            .join(dump_file_name(request.kind, &input.id));
        let bytes =
            fs::read(&path).map_err(|e| XtaskError::io(format!("lendo {}", path.display()), e))?;
        let lines = bytes.iter().filter(|&&byte| byte == b'\n').count();
        text.push_str(&format!(
            "{}\t{lines}\t{}\n",
            input.id,
            sha256_hex_of(&bytes)
        ));
    }
    let manifest = request.out_dir.join("manifest.tsv");
    fs::write(&manifest, text)
        .map_err(|e| XtaskError::io(format!("gravando {}", manifest.display()), e))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::domain::dump::{DumpInput, DumpKind};
    use crate::infra::scratch_dir;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::time::Duration;

    /// Um "java" falso: um script `sh` cujo corpo recebe os mesmos argumentos que o java real.
    fn fake_java(body: &str) -> String {
        let script = scratch_dir("fake-java-dump").join("java");
        fs::write(&script, format!("#!/bin/sh\n{body}\n")).expect("gravar o script");
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("chmod");
        script.to_string_lossy().into_owned()
    }

    fn request(kind: DumpKind, java: String, out_dir: PathBuf) -> DumpRequest {
        DumpRequest {
            kind,
            jar: PathBuf::from("/jar/tla2tools.jar"),
            java,
            tool_dir: PathBuf::from("/tools"),
            inputs: vec![DumpInput {
                id: "suite/A".to_string(),
                path: PathBuf::from("/corpus/suite/A.tla"),
                cfg: None,
            }],
            out_dir,
            timeout: Duration::from_secs(10),
            eval: Default::default(),
        }
    }

    #[test]
    fn the_tool_receives_jar_source_out_and_list_and_the_manifest_is_written() {
        let out = scratch_dir("dump-out");
        // $3 é o fonte, $4 a pasta de saída e $5 a lista (depois de -cp e do jar).
        let java = fake_java(
            "cp \"$5\" \"$4/seen-list\"; echo \"$3\" > \"$4/seen-tool\"; printf 'x\\ny\\n' > \"$4/suite__A.tokens\"",
        );
        JavaDumpOracle
            .dump(&request(DumpKind::Tokens, java, out.clone()))
            .expect("dump");
        assert_eq!(
            fs::read_to_string(out.join("seen-list")).expect("lista"),
            "suite__A\t/corpus/suite/A.tla\n"
        );
        assert_eq!(
            fs::read_to_string(out.join("seen-tool"))
                .expect("fonte")
                .trim(),
            "/tools/TokenDump.java"
        );
        let manifest = fs::read_to_string(out.join("manifest.tsv")).expect("manifesto");
        let rows: Vec<&str> = manifest.lines().collect();
        assert_eq!(rows[0], "id\tlines\tsha256");
        assert!(rows[1].starts_with("suite/A\t2\t"), "{manifest}");
        assert_eq!(rows[1].split('\t').nth(2).map(str::len), Some(64));
    }

    #[test]
    fn the_config_kind_uses_its_own_tool_and_extension() {
        let out = scratch_dir("dump-out-cfg");
        let java = fake_java("echo \"$3\" > \"$4/seen-tool\"; echo x > \"$4/suite__A.cfgdump\"");
        JavaDumpOracle
            .dump(&request(DumpKind::Config, java, out.clone()))
            .expect("dump");
        assert_eq!(
            fs::read_to_string(out.join("seen-tool"))
                .expect("fonte")
                .trim(),
            "/tools/CfgDump.java"
        );
    }

    #[test]
    fn a_failing_tool_is_an_error_with_its_output() {
        let out = scratch_dir("dump-fail");
        let java = fake_java("echo oops >&2; exit 3");
        let error = JavaDumpOracle
            .dump(&request(DumpKind::Tokens, java, out))
            .expect_err("deveria falhar");
        let message = error.to_string();
        assert!(
            message.contains("exit:3") && message.contains("oops"),
            "{message}"
        );
    }

    #[test]
    fn a_missing_dump_is_an_error_and_not_a_silent_gap() {
        let out = scratch_dir("dump-missing");
        let error = JavaDumpOracle
            .dump(&request(DumpKind::Tokens, fake_java("exit 0"), out))
            .expect_err("deveria falhar");
        assert!(error.to_string().contains("suite__A.tokens"), "{error}");
    }

    #[test]
    fn relative_paths_are_refused_before_spawning() {
        let mut bad = request(
            DumpKind::Tokens,
            "java".to_string(),
            PathBuf::from("relativo"),
        );
        assert!(JavaDumpOracle.dump(&bad).is_err());
        bad.out_dir = scratch_dir("dump-abs");
        bad.jar = PathBuf::from("jar.jar");
        assert!(JavaDumpOracle.dump(&bad).is_err());
    }
}
