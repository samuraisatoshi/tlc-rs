//! O caso de uso da régua: o sandbox de cada via, a contagem das linhas do `Print` e as marcas
//! (disco cheio, pânico) que a classificação lê.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::*;
use crate::domain::limits::{Call, Oracle, Scenario};
use crate::domain::ports::CalledRunner;
use crate::domain::run::{RawRun, RunStatus};
use crate::infra::scratch_dir;

/// Um runner falso: devolve as execuções na ordem, e guarda a pasta de cada chamada.
struct Fake {
    runs: RefCell<Vec<RawRun>>,
    dirs: RefCell<Vec<PathBuf>>,
}

impl Fake {
    fn new(runs: Vec<RawRun>) -> Fake {
        Fake {
            runs: RefCell::new(runs),
            dirs: RefCell::new(Vec::new()),
        }
    }
}

impl CalledRunner for Fake {
    fn call(&self, _call: &Call, dir: &Path, _deadline: Duration) -> Result<RawRun> {
        self.dirs.borrow_mut().push(dir.to_path_buf());
        let mut runs = self.runs.borrow_mut();
        if runs.is_empty() {
            return Err(XtaskError::Process("sem execução preparada".to_string()));
        }
        Ok(runs.remove(0))
    }
}

fn raw(status: RunStatus, stdout: &str, stderr: &str) -> RawRun {
    RawRun {
        status,
        stdout: stdout.as_bytes().to_vec(),
        stderr: stderr.as_bytes().to_vec(),
        elapsed: Duration::ZERO,
    }
}

fn fixtures(files: &[(&str, &str)]) -> PathBuf {
    let dir = scratch_dir("limits-app-fixtures");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("criar as fixtures");
    for (name, text) in files {
        fs::write(dir.join(name), text).expect("gravar a fixture");
    }
    dir
}

fn scenario(marker: Option<&'static str>, count_file: Option<&'static str>) -> Scenario {
    Scenario {
        id: "caso".to_string(),
        what: "o limite".to_string(),
        oracle: Oracle::Same,
        jar: Call::of(&["Spec.tla"]),
        port: Call::of(&["Spec.tla"]),
        marker,
        count_file,
        expect: None,
    }
}

#[test]
fn each_side_runs_in_its_own_sandbox_with_the_fixtures() {
    let jars = fixtures(&[("Spec.tla", "---- MODULE Spec ----\n====")]);
    let work = scratch_dir("limits-app-work");
    let _ = fs::remove_dir_all(&work);
    let jar = Fake::new(vec![raw(RunStatus::Exited(0), "", "")]);
    let port = Fake::new(vec![raw(RunStatus::Exited(0), "", "")]);
    let checker = LimitsChecker {
        fixtures: jars,
        work: work.clone(),
        deadline: Duration::from_secs(5),
        jar: &jar,
        port: &port,
    };
    let report = checker
        .check(&[scenario(None, None)], &mut |_| {})
        .expect("medir");
    assert_eq!(report.outcomes.len(), 1);
    let jar_dir = jar.dirs.borrow()[0].clone();
    let port_dir = port.dirs.borrow()[0].clone();
    assert_ne!(jar_dir, port_dir, "cada via tem o seu sandbox");
    assert!(
        jar_dir.join("Spec.tla").is_file(),
        "as fixtures foram copiadas"
    );
    assert!(port_dir.join("Spec.tla").is_file());
}

#[test]
fn the_print_lines_are_counted_from_the_user_file() {
    let jars = fixtures(&[("Spec.tla", "x")]);
    let work = scratch_dir("limits-app-count");
    let _ = fs::remove_dir_all(&work);
    let jar = Fake::new(vec![raw(RunStatus::Exited(0), "", "")]);
    let port = Fake::new(vec![raw(RunStatus::Exited(0), "", "")]);
    // O runner falso grava o `-userFile` na pasta da via, como o programa de verdade faria.
    struct Writer(Fake);
    impl CalledRunner for Writer {
        fn call(&self, call: &Call, dir: &Path, deadline: Duration) -> Result<RawRun> {
            fs::write(dir.join("user.txt"), "\"line\"\n\"line\"\n\"line\"\n").expect("gravar");
            self.0.call(call, dir, deadline)
        }
    }
    let jar_writer = Writer(Fake::new(vec![raw(RunStatus::Exited(0), "", "")]));
    let port_writer = Writer(Fake::new(vec![raw(RunStatus::Exited(0), "", "")]));
    let _ = (&jar, &port);
    let checker = LimitsChecker {
        fixtures: jars,
        work,
        deadline: Duration::from_secs(5),
        jar: &jar_writer,
        port: &port_writer,
    };
    let report = checker
        .check(&[scenario(Some("\"line"), Some("user.txt"))], &mut |_| {})
        .expect("medir");
    assert_eq!(report.outcomes[0].jar.lines, 3);
    assert_eq!(report.outcomes[0].class, crate::domain::limits::Class::Same);
}

#[test]
fn the_disk_error_and_the_panic_are_read_from_the_text() {
    let jars = fixtures(&[("Spec.tla", "x")]);
    let work = scratch_dir("limits-app-marks");
    let _ = fs::remove_dir_all(&work);
    let jar = Fake::new(vec![raw(
        RunStatus::Exited(255),
        "",
        "Error: merging entries into file states/x.fp  java.io.IOException: No space left on device\n",
    )]);
    let port = Fake::new(vec![raw(
        RunStatus::Exited(101),
        "",
        "thread 'main' panicked at src/x.rs:1:1: called `Option::unwrap()` on a `None` value\n",
    )]);
    let checker = LimitsChecker {
        fixtures: jars,
        work,
        deadline: Duration::from_secs(5),
        jar: &jar,
        port: &port,
    };
    let report = checker
        .check(&[scenario(None, None)], &mut |_| {})
        .expect("medir");
    assert!(
        report.outcomes[0].jar.enospc,
        "o erro de disco cheio foi lido"
    );
    assert!(report.outcomes[0].port.panic.is_some(), "o pânico foi lido");
    assert!(matches!(
        report.outcomes[0].class,
        crate::domain::limits::Class::Defect(_)
    ));
}
