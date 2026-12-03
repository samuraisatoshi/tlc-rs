//! A execução de uma via da régua dos limites (card CD-TLARS-073): um programa com prazo, sinal
//! opcional no meio da busca e, quando o cenário pede, o stdout desviado para um arquivo do
//! sandbox (o `-userFile` do jar e o caso do disco cheio na própria saída).
//!
//! O sinal sai de uma thread à parte, no instante que o cenário fixa. Como o shell de quem roda a
//! régua pode entregar `SIGINT` ignorado, o filho começa com os dois sinais no padrão: o mesmo que
//! ele veria num terminal.

use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::process_runner::{collect, drain, wait_with_deadline};
use crate::domain::errors::{Result, XtaskError};
use crate::domain::limits::Call;
use crate::domain::ports::CalledRunner;
use crate::domain::run::RawRun;

/// A via medida: o prazo e o sinal vêm da chamada, porque cada cenário tem os seus.
pub struct LimitRunner {
    program: String,
    /// Os argumentos fixos da via: a classe do jar e o `-cp`, por exemplo.
    leading: Vec<OsString>,
}

impl LimitRunner {
    /// `java <opções do cenário> -XX:+UseParallelGC -cp <jar> tlc2.TLC <args>`.
    pub fn for_jar(java: &str, jar: &Path) -> Result<LimitRunner> {
        if !jar.is_absolute() {
            return Err(XtaskError::Usage(format!(
                "o jar {} precisa ter caminho absoluto: o processo roda com o diretório de trabalho trocado",
                jar.display()
            )));
        }
        Ok(LimitRunner {
            program: java.to_string(),
            leading: vec![
                "-XX:+UseParallelGC".into(),
                "-cp".into(),
                jar.as_os_str().to_os_string(),
                "tlc2.TLC".into(),
            ],
        })
    }

    /// O binário novo, que recebe os argumentos do cenário direto.
    pub fn for_binary(binary: &Path) -> Result<LimitRunner> {
        if !binary.is_absolute() {
            return Err(XtaskError::Usage(format!(
                "o binário {} precisa ter caminho absoluto: o processo roda com o diretório de trabalho trocado",
                binary.display()
            )));
        }
        Ok(LimitRunner {
            program: binary.display().to_string(),
            leading: Vec::new(),
        })
    }
}

impl CalledRunner for LimitRunner {
    fn call(&self, call: &Call, dir: &Path, deadline: Duration) -> Result<RawRun> {
        let id = format!("{} {}", self.program, call.args.join(" "));
        let started = Instant::now();
        let mut command = Command::new(&self.program);
        command
            .current_dir(dir)
            .args(&call.leading)
            .args(&self.leading)
            .args(&call.args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // As variáveis `TLCRS_*` de quem roda a régua não chegam ao programa medido: o limite do
        // histórico de execuções não é o limite que o cenário pede.
        for (name, _) in std::env::vars() {
            if name.starts_with("TLCRS_") {
                command.env_remove(name);
            }
        }
        default_signals(&mut command);
        let mut child = command.spawn().map_err(|source| XtaskError::Spawn {
            context: id.clone(),
            source,
        })?;
        let stdout = drain(child.stdout.take());
        let stderr = drain(child.stderr.take());
        if let Some((signal, after)) = call.signal {
            let pid = child.id() as i32;
            let started = Instant::now();
            thread::spawn(move || {
                let left = after.saturating_sub(started.elapsed());
                thread::sleep(left);
                send_signal(pid, signal.number());
            });
        }
        let status = wait_with_deadline(&mut child, started, deadline, &id)?;
        Ok(RawRun {
            status,
            stdout: collect(stdout, &id)?,
            stderr: collect(stderr, &id)?,
            elapsed: started.elapsed(),
        })
    }
}

/// Os sinais do filho no padrão. Sem isto, um `SIGINT` herdado ignorado do shell de quem roda a
/// régua nunca chegaria ao programa, e o caso de sinal mediria o contrário do que diz medir.
#[cfg(unix)]
fn default_signals(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    // SAFETY: `signal` é async-signal-safe e é a única chamada entre `fork` e `exec`; o handler é
    // `SIG_DFL` (0), então nada do processo pai roda no filho.
    unsafe {
        command.pre_exec(|| {
            signal(2, 0);
            signal(15, 0);
            Ok(())
        });
    }
}

#[cfg(not(unix))]
fn default_signals(_command: &mut Command) {}

/// `kill(2)`: o sinal que o cenário manda no meio da busca.
#[cfg(unix)]
fn send_signal(pid: i32, signal: i32) {
    // SAFETY: `kill` só escreve no processo indicado; um pid que já saiu devolve erro e é ignorado.
    unsafe {
        libc_kill(pid, signal);
    }
}

#[cfg(not(unix))]
fn send_signal(_pid: i32, _signal: i32) {}

#[cfg(unix)]
extern "C" {
    #[link_name = "signal"]
    fn signal(signum: i32, handler: usize) -> usize;
    #[link_name = "kill"]
    fn libc_kill(pid: i32, signal: i32) -> i32;
}

#[cfg(test)]
mod tests;
