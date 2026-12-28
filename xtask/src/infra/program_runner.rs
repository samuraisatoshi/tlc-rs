//! Execução de um programa por linha de comando livre: o jar pinado (`java ... tlc2.TLC`) ou o
//! binário novo, a partir de uma pasta, com stdout e stderr capturados e prazo. A régua da linha
//! de comando (card CD-TLARS-007) a usa para medir os dois do mesmo jeito.

use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::process_runner::{collect, drain, wait_with_deadline};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::ports::CommandRunner;
use crate::domain::run::RawRun;

pub struct ProgramRunner {
    program: String,
    leading: Vec<OsString>,
    env: Vec<(String, String)>,
    timeout: Duration,
}

impl ProgramRunner {
    pub fn for_jar(java: &str, jar: &Path, timeout: Duration) -> Result<ProgramRunner> {
        ProgramRunner::for_jar_main(java, jar, "tlc2.TLC", timeout)
    }

    pub fn for_jar_main(
        java: &str,
        jar: &Path,
        main: &str,
        timeout: Duration,
    ) -> Result<ProgramRunner> {
        if !jar.is_absolute() {
            return Err(XtaskError::Usage(format!(
                "o jar {} precisa ter caminho absoluto: o processo roda com o diretório de trabalho trocado",
                jar.display()
            )));
        }
        Ok(ProgramRunner {
            program: java.to_string(),
            leading: vec![
                "-XX:+UseParallelGC".into(),
                "-cp".into(),
                jar.as_os_str().to_os_string(),
                main.into(),
            ],
            env: Vec::new(),
            timeout,
        })
    }
}

impl ProgramRunner {
    pub fn for_binary(binary: &Path, timeout: Duration) -> Result<ProgramRunner> {
        if !binary.is_absolute() {
            return Err(XtaskError::Usage(format!(
                "o binário {} precisa ter caminho absoluto: o processo roda com o diretório de trabalho trocado",
                binary.display()
            )));
        }
        Ok(ProgramRunner {
            program: binary.display().to_string(),
            leading: Vec::new(),
            env: Vec::new(),
            timeout,
        })
    }

    pub fn for_classic_binary(binary: &Path, timeout: Duration) -> Result<ProgramRunner> {
        let mut runner = Self::for_binary(binary, timeout)?;
        runner.env = vec![
            ("TLCRS_ENGINE".to_string(), "interp".to_string()),
            ("TLCRS_EXT".to_string(), "off".to_string()),
            ("TLCRS_CHECK_MACHINE_CLOSURE".to_string(), "off".to_string()),
            ("TLCRS_AUDIT".to_string(), "off".to_string()),
        ];
        Ok(runner)
    }
}

impl CommandRunner for ProgramRunner {
    fn run(&self, args: &[String], dir: &Path) -> Result<RawRun> {
        let id = format!("{} {}", self.program, args.join(" "));
        let started = Instant::now();
        let mut command = Command::new(&self.program);
        command
            .current_dir(dir)
            .args(&self.leading)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for (name, _) in std::env::vars() {
            if name.starts_with("TLCRS_") {
                command.env_remove(name);
            }
        }
        for (name, value) in &self.env {
            command.env(name, value);
        }
        let mut child = command.spawn().map_err(|source| XtaskError::Spawn {
            context: id.clone(),
            source,
        })?;
        let stdout = drain(child.stdout.take());
        let stderr = drain(child.stderr.take());
        let status = wait_with_deadline(&mut child, started, self.timeout, &id)?;
        Ok(RawRun {
            status,
            stdout: collect(stdout, &id)?,
            stderr: collect(stderr, &id)?,
            elapsed: started.elapsed(),
        })
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::domain::run::RunStatus;
    use crate::infra::scratch_dir;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    /// Um programa falso: um script `sh` que roda `body`.
    fn fake_program(body: &str) -> PathBuf {
        let dir = scratch_dir("program-runner");
        let path = dir.join("fake");
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("escrever o script");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("permissões");
        path
    }

    #[test]
    fn the_jar_call_puts_the_java_options_and_the_class_before_the_case_arguments() {
        let java = fake_program("printf '%s\\n' \"$@\"");
        let folder = scratch_dir("program-runner-jar");
        let runner = ProgramRunner::for_jar(
            java.to_str().expect("utf8"),
            Path::new("/abs/tla2tools.jar"),
            Duration::from_secs(20),
        )
        .expect("runner");
        let run = runner.run(&["-help".to_string()], &folder).expect("rodar");
        let out = String::from_utf8(run.stdout).expect("utf8");
        assert_eq!(
            out.lines().collect::<Vec<_>>(),
            [
                "-XX:+UseParallelGC",
                "-cp",
                "/abs/tla2tools.jar",
                "tlc2.TLC",
                "-help"
            ]
        );
    }

    #[test]
    fn a_binary_receives_the_case_arguments_in_the_given_folder() {
        let program = fake_program("pwd\nprintf '%s\\n' \"$@\"\necho err 1>&2\nexit 3");
        let folder = scratch_dir("program-runner-cwd");
        let runner = ProgramRunner::for_binary(&program, Duration::from_secs(20)).expect("runner");
        let run = runner
            .run(&["-config".to_string(), "A.cfg".to_string()], &folder)
            .expect("rodar");
        assert_eq!(run.status, RunStatus::Exited(3));
        let out = String::from_utf8(run.stdout).expect("utf8");
        let canonical = fs::canonicalize(&folder).expect("caminho");
        assert_eq!(
            out.lines().collect::<Vec<_>>(),
            [canonical.to_str().expect("utf8"), "-config", "A.cfg"]
        );
        assert_eq!(run.stderr, b"err\n");
        assert!(matches!(
            ProgramRunner::for_binary(Path::new("rel/tlc-rs"), Duration::from_secs(1)),
            Err(XtaskError::Usage(_))
        ));
    }

    #[test]
    fn a_relative_jar_and_a_missing_java_are_errors_not_silent_results() {
        assert!(matches!(
            ProgramRunner::for_jar("java", Path::new("rel/x.jar"), Duration::from_secs(1)),
            Err(XtaskError::Usage(_))
        ));
        let runner = ProgramRunner::for_jar(
            "/nao/existe/java",
            Path::new("/abs/tla2tools.jar"),
            Duration::from_secs(1),
        )
        .expect("runner");
        let error = runner
            .run(&[], &scratch_dir("program-runner-missing"))
            .expect_err("deveria falhar");
        assert!(matches!(error, XtaskError::Spawn { .. }));
    }

    #[test]
    fn a_process_past_the_deadline_is_reported_as_timeout() {
        let java = fake_program("exec sleep 30");
        let runner = ProgramRunner::for_jar(
            java.to_str().expect("utf8"),
            Path::new("/abs/tla2tools.jar"),
            Duration::from_millis(200),
        )
        .expect("runner");
        let run = runner
            .run(&[], &scratch_dir("program-runner-timeout"))
            .expect("rodar");
        assert_eq!(run.status, RunStatus::TimedOut);
    }
}
