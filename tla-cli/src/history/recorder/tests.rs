use std::path::Path;
use std::sync::Mutex;

use tla_msg::limits::{Kind, LimitState, Settings as LimitSettings};

use super::*;
use crate::history::job::job_hash;
use crate::history::runs::{lock_state, scan, LockState};
use crate::history::testing::Sandbox;

/// O registro dos arquivos lidos é do processo: um teste de cada vez.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn leaked(settings: LimitSettings) -> &'static LimitState {
    let state = Box::leak(Box::new(LimitState::new()));
    state.configure(settings);
    state
}

fn no_limits() -> &'static LimitState {
    leaked(LimitSettings::default())
}

fn settings(sandbox: &Sandbox, retention: Retention) -> Settings {
    Settings {
        home: sandbox.home.clone(),
        retention,
    }
}

fn request() -> Request {
    Request {
        args: vec!["-config".into(), "Ok.cfg".into(), "Ok.tla".into()],
        spec: "Ok".to_string(),
        hashed: vec![("-fp".to_string(), "0".to_string())],
        release: "tlc-rs 0.1.0".to_string(),
    }
}

fn begin(sandbox: &Sandbox) -> Recorder {
    Recorder::begin_with(
        &settings(sandbox, Retention::default()),
        request(),
        no_limits(),
    )
    .expect("começar")
}

fn read_both_files() {
    tla_msg::reads::record(Path::new("/work/Ok.tla"), b"---- MODULE Ok ----");
    tla_msg::reads::record(Path::new("/work/Ok.cfg"), b"INIT Init");
}

fn ok_finish() -> Finish {
    Finish {
        exit: 0,
        outcome: "verdict",
        limit: None,
    }
}

#[test]
fn a_run_in_progress_has_its_lock_held_before_its_folder_exists_and_is_running() {
    let _guard = serial();
    let sandbox = Sandbox::new("rec-begin");
    let recorder = begin(&sandbox);
    let found = scan(&sandbox.home).unwrap();
    assert_eq!(found.running.len(), 1);
    assert!(found.saved.is_empty() && found.incomplete.is_empty());
    let id = &found.running[0].id;
    let incoming = sandbox.home.incoming_dir();
    assert_eq!(lock_state(&incoming, id), LockState::Held);
    assert!(incoming.join(id).join("stdout.txt").is_file());
    assert!(incoming.join(id).join("stderr.txt").is_file());
    recorder.finish(ok_finish()).unwrap();
    let after = scan(&sandbox.home).unwrap();
    assert!(after.running.is_empty() && after.incomplete.is_empty());
    assert!(
        !incoming.join(id).exists() && !crate::history::runs::lock_path(&incoming, id).exists()
    );
}

#[test]
fn a_finished_run_keeps_the_exact_output_a_complete_meta_and_the_hash_of_what_was_read() {
    let _guard = serial();
    let sandbox = Sandbox::new("rec-finish");
    let recorder = begin(&sandbox);
    read_both_files();
    let mut tee = recorder.tee();
    tee.line(Stream::Out, "first");
    tee.line(Stream::Err, "to stderr");
    tee.line(Stream::Out, "");
    tee.line(Stream::Out, "last");
    let stored = recorder.finish(ok_finish()).unwrap();
    assert!(stored.warnings.is_empty(), "{:?}", stored.warnings);
    let dir = &stored.saved.dir;
    assert_eq!(
        std::fs::read_to_string(dir.join("stdout.txt")).unwrap(),
        "first\n\nlast\n"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("stderr.txt")).unwrap(),
        "to stderr\n"
    );
    let files = vec![
        tla_msg::reads::ReadFile {
            path: "/any/Ok.tla".into(),
            name: "Ok.tla".into(),
            bytes: b"---- MODULE Ok ----".to_vec(),
        },
        tla_msg::reads::ReadFile {
            path: "/any/Ok.cfg".into(),
            name: "Ok.cfg".into(),
            bytes: b"INIT Init".to_vec(),
        },
    ];
    let expected = job_hash(&files, &request().hashed, "tlc-rs 0.1.0");
    let meta = &stored.saved.meta;
    assert_eq!(meta.get("hash"), Some(expected.as_str()));
    assert_eq!(
        dir,
        &sandbox
            .home
            .runs_dir()
            .join(&expected)
            .join(&stored.saved.id)
    );
    for (key, value) in [
        ("tool", "tlc-rs 0.1.0"),
        ("run", stored.saved.id.as_str()),
        ("exit", "0"),
        ("outcome", "verdict"),
        ("limit", "-"),
        ("spec", "Ok"),
        ("args", "-config Ok.cfg Ok.tla"),
        ("hashed_options", "-fp=0"),
        ("stdout_bytes", "12"),
        ("stderr_bytes", "10"),
        ("bytes", "22"),
        ("history", "complete"),
    ] {
        assert_eq!(meta.get(key), Some(value), "{key}");
    }
    assert!(meta.get("started").is_some_and(|t| t.len() == 19));
    assert!(meta.get("duration_ms").is_some());
    let on_disk = Meta::parse(&std::fs::read_to_string(dir.join("meta.tsv")).unwrap()).unwrap();
    assert_eq!(&on_disk, meta);
    assert!(!dir.join("meta.tsv.tmp").exists());
}

#[test]
fn the_same_job_twice_has_the_same_hash_and_two_runs_in_the_same_folder() {
    let _guard = serial();
    let sandbox = Sandbox::new("rec-twice");
    let mut stored = Vec::new();
    for _ in 0..2 {
        let recorder = begin(&sandbox);
        read_both_files();
        stored.push(recorder.finish(ok_finish()).unwrap().saved);
    }
    assert_eq!(stored[0].hash, stored[1].hash);
    assert_ne!(stored[0].id, stored[1].id, "cada execução tem o seu nome");
    assert_eq!(scan(&sandbox.home).unwrap().saved.len(), 2);
}

#[test]
fn two_lock_files_never_share_a_name_even_in_the_same_second() {
    let sandbox = Sandbox::new("rec-names");
    let incoming = sandbox.home.incoming_dir();
    let (first, _held_first) = take_lock(&incoming, 1_792_950_146).unwrap();
    let (second, _held_second) = take_lock(&incoming, 1_792_950_146).unwrap();
    assert_eq!(second, format!("{first}-1"));
    assert!(crate::history::id::is_run_id(&second));
}

#[test]
fn a_history_folder_that_cannot_open_is_an_error_before_the_run_starts() {
    let _guard = serial();
    let sandbox = Sandbox::new("rec-blocked");
    let blocked = sandbox.base.join("a-file");
    std::fs::write(&blocked, "x").unwrap();
    let broken = Settings {
        home: Home::at(blocked.join("home")),
        retention: Retention::default(),
    };
    let error = Recorder::begin_with(&broken, request(), no_limits())
        .err()
        .expect("erro");
    assert!(
        error.starts_with("Error: cannot open the history in "),
        "{error}"
    );
    assert!(error.contains("cannot create"), "{error}");
}

#[test]
fn closing_a_run_twice_is_refused() {
    let _guard = serial();
    let sandbox = Sandbox::new("rec-twice-close");
    let recorder = begin(&sandbox);
    recorder.finish(ok_finish()).unwrap();
    assert!(recorder
        .finish(ok_finish())
        .unwrap_err()
        .contains("already closed"));
}

#[test]
fn the_disk_limit_cuts_the_copy_but_the_final_lines_and_the_meta_still_go_in() {
    let _guard = serial();
    let sandbox = Sandbox::new("rec-disk");
    let state = leaked(LimitSettings {
        disk_bytes: Some(12),
        ..LimitSettings::default()
    });
    let recorder =
        Recorder::begin_with(&settings(&sandbox, Retention::default()), request(), state).unwrap();
    read_both_files();
    let mut tee = recorder.tee();
    tee.line(Stream::Out, "12345"); // 6 bytes: cabe
    tee.line(Stream::Out, "6789012"); // 8 bytes: 14 > 12, passa do limite
    tee.line(Stream::Out, "x"); // depois do corte nada mais entra
    assert!(state.stopped(), "a parada limpa foi pedida");
    assert_eq!(state.hit().map(|hit| hit.kind), Some(Kind::Disk));
    limits::unmetered(|| {
        // Dentro do escopo dos finais o limite não corta.
        tee.line(Stream::Out, "Error: tlc-rs stopped: the disk limit ...");
        tee.line(Stream::Out, "Finished in 00s");
    });
    let stored = recorder
        .finish(Finish {
            exit: 4,
            outcome: "stopped",
            limit: Some("disk"),
        })
        .unwrap();
    let text = std::fs::read_to_string(stored.saved.dir.join("stdout.txt")).unwrap();
    assert_eq!(
        text,
        "12345\nError: tlc-rs stopped: the disk limit ...\nFinished in 00s\n"
    );
    let meta = &stored.saved.meta;
    assert_eq!(meta.get("history"), Some("truncated: disk limit"));
    assert_eq!(meta.get("limit"), Some("disk"));
    assert_eq!(meta.get("exit"), Some("4"));
    assert_eq!(meta.get("outcome"), Some("stopped"));
}

#[test]
fn a_write_failure_is_kept_in_the_meta_and_returned_as_a_warning_without_hiding_the_run() {
    let _guard = serial();
    let sandbox = Sandbox::new("rec-error");
    let recorder = begin(&sandbox);
    let mut tee = recorder.tee();
    tee.line(Stream::Out, "before");
    recorder.inject_error("cannot write stdout.txt: disk full");
    tee.line(Stream::Out, "after");
    let stored = recorder.finish(ok_finish()).unwrap();
    assert_eq!(stored.warnings, ["cannot write stdout.txt: disk full"]);
    assert_eq!(
        stored.saved.meta.get("history"),
        Some("error: cannot write stdout.txt: disk full")
    );
    let text = std::fs::read_to_string(stored.saved.dir.join("stdout.txt")).unwrap();
    assert_eq!(text, "before\n", "depois do erro nada mais se grava");
}

#[test]
fn the_hard_stop_writes_its_lines_and_closes_the_run_as_stopped_with_exit_4() {
    let _guard = serial();
    let sandbox = Sandbox::new("rec-hard");
    let recorder = begin(&sandbox);
    read_both_files();
    let mut tee = recorder.tee();
    tee.line(Stream::Out, "partial output");
    let lines = vec![
        "Error: tlc-rs stopped: ...".to_string(),
        "no totals".to_string(),
    ];
    let stored = recorder.finish_hard(&lines, "time").unwrap();
    let text = std::fs::read_to_string(stored.saved.dir.join("stdout.txt")).unwrap();
    assert_eq!(
        text,
        "partial output\nError: tlc-rs stopped: ...\nno totals\n"
    );
    assert_eq!(stored.saved.meta.get("exit"), Some("4"));
    assert_eq!(stored.saved.meta.get("outcome"), Some("stopped"));
    assert_eq!(stored.saved.meta.get("limit"), Some("time"));
}

#[test]
fn the_retention_runs_after_each_saved_run_and_spares_the_one_just_saved() {
    let _guard = serial();
    let sandbox = Sandbox::new("rec-retention");
    let keep_one = Retention {
        keep: Some(1),
        max_bytes: None,
    };
    let mut last = None;
    for _ in 0..3 {
        let recorder =
            Recorder::begin_with(&settings(&sandbox, keep_one), request(), no_limits()).unwrap();
        read_both_files();
        last = Some(recorder.finish(ok_finish()).unwrap());
    }
    let found = scan(&sandbox.home).unwrap();
    assert_eq!(found.saved.len(), 1);
    assert_eq!(found.saved[0].id, last.unwrap().saved.id);
}
