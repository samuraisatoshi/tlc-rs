use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use tla_check::{process, ExtOptions, Mode, Outcome, ProcessOptions, ProcessRequest};
use tla_msg::{ec, sink};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn run_case(label: &str, options: ProcessOptions) -> Outcome {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir: PathBuf = std::env::temp_dir().join(format!(
        "tlcrs-p1-mc-skip-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    let tla = "---- MODULE SkipMc ----\nEXTENDS Naturals\nVARIABLE x\nInit == x = 0\nNext == x' = 1 - x\nSpec == Init /\\ [][Next]_x /\\ WF_x(Next)\n====\n";
    let cfg = "SPECIFICATION Spec\nCHECK_DEADLOCK FALSE\n";
    let tla_path = dir.join("SkipMc.tla");
    let cfg_path = dir.join("SkipMc.cfg");
    fs::write(&tla_path, tla).expect("write tla");
    fs::write(&cfg_path, cfg).expect("write cfg");
    let req = ProcessRequest {
        tla: tla_path,
        cfg: cfg_path,
        cfg_display: "SkipMc.cfg".to_string(),
        standard_modules: None,
        options,
    };
    let outcome = std::thread::Builder::new()
        .name(format!("mc-skip-{label}"))
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            sink::reset();
            let res = process(&req);
            sink::take();
            res
        })
        .expect("spawn")
        .join()
        .expect("join");
    let _ = fs::remove_dir_all(&dir);
    outcome
}

#[test]
fn default_on_mc_auto_skips_dfid() {
    let options = ProcessOptions {
        dfid: Some(4),
        ext: ExtOptions {
            ext: false,
            check_machine_closure: true,
            check_machine_closure_explicit: false,
            ..ExtOptions::default()
        },
        ..Default::default()
    };
    let outcome = run_case("dfid-default", options);
    assert_eq!(outcome, Outcome::Finished(ec::GENERAL));
}

#[test]
fn explicit_mc_refuses_dfid() {
    let options = ProcessOptions {
        dfid: Some(4),
        ext: ExtOptions {
            ext: false,
            check_machine_closure: true,
            check_machine_closure_explicit: true,
            ..ExtOptions::default()
        },
        ..Default::default()
    };
    let outcome = run_case("dfid-explicit", options);
    assert!(matches!(outcome, Outcome::Refused(_)), "{outcome:?}");
}

#[test]
fn default_on_mc_auto_skips_simulate() {
    let options = ProcessOptions {
        mode: Mode::Simulate {
            trace_num: Some(2),
            trace_file: None,
        },
        ext: ExtOptions {
            ext: false,
            check_machine_closure: true,
            check_machine_closure_explicit: false,
            ..ExtOptions::default()
        },
        ..Default::default()
    };
    let outcome = run_case("sim-default", options);
    assert_eq!(outcome, Outcome::Finished(ec::NO_ERROR));
}

#[test]
fn explicit_mc_refuses_simulate() {
    let options = ProcessOptions {
        mode: Mode::Simulate {
            trace_num: Some(2),
            trace_file: None,
        },
        ext: ExtOptions {
            ext: false,
            check_machine_closure: true,
            check_machine_closure_explicit: true,
            ..ExtOptions::default()
        },
        ..Default::default()
    };
    let outcome = run_case("sim-explicit", options);
    assert!(matches!(outcome, Outcome::Refused(_)), "{outcome:?}");
}
