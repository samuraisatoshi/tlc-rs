//! A execução de uma via com prazo e sinal: o processo de teste é um script de shell, que morre no
//! sinal e dorme até o prazo.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::*;
use crate::domain::limits::Signal;
use crate::domain::ports::CalledRunner;
use crate::infra::scratch_dir;

/// Um programa falso: um script que roda `body`.
fn fake_program(label: &str, body: &str) -> PathBuf {
    let dir = scratch_dir(label);
    let path = dir.join("fake");
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("escrever o script");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("permissões");
    path
}

fn runner(program: &Path) -> LimitRunner {
    LimitRunner::for_binary(program).expect("runner")
}

#[test]
fn the_exit_code_and_the_output_come_back() {
    let program = fake_program("limits-exit", "echo 'Error: nada'; exit 7");
    let raw = runner(&program)
        .call(
            &Call::of(&[]),
            &scratch_dir("limits-exit-work"),
            Duration::from_secs(10),
        )
        .expect("rodar");
    assert_eq!(raw.status, crate::domain::run::RunStatus::Exited(7));
    assert!(String::from_utf8_lossy(&raw.stdout).contains("Error: nada"));
}

#[test]
fn the_deadline_kills_a_program_that_does_not_stop() {
    let program = fake_program("limits-deadline", "sleep 30");
    let raw = runner(&program)
        .call(
            &Call::of(&[]),
            &scratch_dir("limits-deadline-work"),
            Duration::from_millis(300),
        )
        .expect("rodar");
    assert_eq!(raw.status, crate::domain::run::RunStatus::TimedOut);
}

/// O caso que a régua mede: o sinal chega no meio e o processo morre por ele. O `pre_exec` põe o
/// sinal no padrão, então o teste vale mesmo quando quem roda a régua ignora `SIGINT`.
///
/// O `exec` tira o `sh` do meio: sem ele o `dash` do Debian ignora `SIGINT` e o caso estoura o
/// prazo (o `bash` do macOS sai 0); com ele o `kill` acerta o `sleep` que dorme.
#[test]
fn the_signal_lands_in_the_middle_and_kills_the_program() {
    let program = fake_program("limits-signal", "exec sleep 30");
    let call = Call::of(&[]).signal(Signal::Int, Duration::from_millis(200));
    let raw = runner(&program)
        .call(
            &call,
            &scratch_dir("limits-signal-work"),
            Duration::from_secs(10),
        )
        .expect("rodar");
    assert_eq!(raw.status, crate::domain::run::RunStatus::Signaled);
    assert!(
        raw.elapsed < Duration::from_secs(5),
        "levou {:?}",
        raw.elapsed
    );
}

#[test]
fn the_leading_options_come_before_the_fixed_ones() {
    // O programa falso imprime os próprios argumentos: `-Xmx64m` tem de vir antes do `-cp`.
    let program = fake_program("limits-leading", "echo \"$@\"");
    let call = Call::of(&["Spec.tla"]).leading(&["-Xmx64m"]);
    let raw = runner(&program)
        .call(
            &call,
            &scratch_dir("limits-leading-work"),
            Duration::from_secs(10),
        )
        .expect("rodar");
    assert_eq!(
        String::from_utf8_lossy(&raw.stdout).trim(),
        "-Xmx64m Spec.tla"
    );
}

#[test]
fn a_relative_binary_is_refused() {
    assert!(LimitRunner::for_binary(Path::new("tlc-rs")).is_err());
}

#[test]
fn the_environment_limits_of_the_runner_do_not_reach_the_program() {
    let program = fake_program("limits-env", "echo \"[${TLCRS_MAX_TIME:-nada}]\"");
    std::env::set_var("TLCRS_MAX_TIME", "1s");
    let raw = runner(&program)
        .call(
            &Call::of(&[]),
            &scratch_dir("limits-env-work"),
            Duration::from_secs(10),
        )
        .expect("rodar");
    std::env::remove_var("TLCRS_MAX_TIME");
    assert_eq!(String::from_utf8_lossy(&raw.stdout).trim(), "[nada]");
}
