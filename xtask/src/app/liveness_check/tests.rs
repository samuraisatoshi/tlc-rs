use std::cell::RefCell;
use std::collections::BTreeMap;
use std::time::Duration;

use super::*;
use crate::domain::run::{RawRun, Sandbox};

struct FakeSandboxer;

impl Sandboxer for FakeSandboxer {
    fn stage(&self, case: &SpecCase, attempt: u32) -> Result<Sandbox> {
        let dir = crate::infra::scratch_dir(&format!("liveness-{}-{attempt}", case.slug()));
        Ok(Sandbox {
            metadir: dir.join("meta"),
            dir,
        })
    }
}

/// Devolve as respostas na ordem em que a régua chama as duas vias: jar, depois binário.
struct FakeRunner {
    answers: RefCell<Vec<RawRun>>,
}

impl CommandRunner for FakeRunner {
    fn run(&self, _args: &[String], _dir: &Path) -> Result<RawRun> {
        Ok(self.answers.borrow_mut().remove(0))
    }
}

fn raw(status: RunStatus, stdout: &str) -> RawRun {
    RawRun {
        status,
        stdout: stdout.as_bytes().to_vec(),
        stderr: Vec::new(),
        elapsed: Duration::from_millis(1),
    }
}

fn case(id: &str) -> SpecCase {
    crate::app::test_support::case(id)
}

fn census(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
    entries
        .iter()
        .map(|(id, class)| (id.to_string(), class.to_string()))
        .collect()
}

fn check(answers: Vec<RawRun>, ids: &[&str], classes: &[(&str, &str)]) -> LivenessReport {
    check_with_exclusions(answers, ids, classes, &[])
}

fn check_with_exclusions(
    answers: Vec<RawRun>,
    ids: &[&str],
    classes: &[(&str, &str)],
    excluded: &[(&str, &str)],
) -> LivenessReport {
    let runner = FakeRunner {
        answers: RefCell::new(answers),
    };
    let checker = LivenessChecker {
        sandboxer: &FakeSandboxer,
        jar: &runner,
        binary: &runner,
        lncheck: Some("final"),
    };
    let cases: Vec<SpecCase> = ids.iter().map(|id| case(id)).collect();
    checker
        .check(
            &cases,
            &census(classes),
            &excluded
                .iter()
                .map(|(id, reason)| (id.to_string(), reason.to_string()))
                .collect(),
            &mut |_| {},
        )
        .expect("medir")
}

const VIOLATED: &str = "Error: Temporal properties were violated.\n\n";

#[test]
fn identical_outputs_on_both_sides_are_equal() {
    let report = check(
        vec![
            raw(RunStatus::Exited(13), VIOLATED),
            raw(RunStatus::Exited(13), VIOLATED),
        ],
        &["A"],
        &[("A", LIVENESS_CLASS)],
    );
    assert_eq!(report.equal, ["A"]);
    assert!(report.different.is_empty() && report.incomplete.is_empty());
}

#[test]
fn a_different_verdict_is_reported_with_the_first_differing_line() {
    let report = check(
        vec![
            raw(RunStatus::Exited(13), VIOLATED),
            raw(
                RunStatus::Exited(0),
                "Model checking completed. No error has been found.\n",
            ),
        ],
        &["A"],
        &[("A", LIVENESS_CLASS)],
    );
    assert_eq!(report.different.len(), 1);
    assert_eq!(report.different[0].0, "A");
    assert!(
        report.different[0].1.contains("linha 1"),
        "{:?}",
        report.different
    );
    assert!(describe(&report).contains("diferentes 1"));
}

#[test]
fn a_timeout_on_either_side_is_incomplete_even_with_the_same_text() {
    for answers in [
        vec![
            raw(RunStatus::TimedOut, VIOLATED),
            raw(RunStatus::Exited(13), VIOLATED),
        ],
        vec![
            raw(RunStatus::Exited(13), VIOLATED),
            raw(RunStatus::Signaled, VIOLATED),
        ],
    ] {
        let report = check(answers, &["A"], &[("A", LIVENESS_CLASS)]);
        assert!(report.equal.is_empty(), "incompleto não é paridade");
        assert_eq!(report.incomplete.len(), 1);
        assert!(describe(&report).contains("incompletos 1"));
    }
}

#[test]
fn pairs_outside_the_liveness_class_are_skipped() {
    let report = check(
        vec![
            raw(RunStatus::Exited(13), VIOLATED),
            raw(RunStatus::Exited(13), VIOLATED),
        ],
        &["A", "B"],
        &[("A", "compare"), ("B", LIVENESS_CLASS)],
    );
    assert_eq!(report.skipped, 1);
    assert_eq!(report.equal.len(), 1);
    assert!(report.different.is_empty() && report.incomplete.is_empty());
}

#[test]
fn a_declared_exclusion_is_listed_with_its_reason_and_not_measured() {
    let report = check_with_exclusions(
        vec![],
        &["A"],
        &[("A", LIVENESS_CLASS)],
        &[(
            "A",
            "prazo: os dois lados passam do orçamento (ver CD-TLARS-043)",
        )],
    );
    assert!(report.equal.is_empty() && report.incomplete.is_empty());
    assert_eq!(report.excluded.len(), 1);
    let text = describe(&report);
    assert!(text.contains("excluídos 1"), "{text}");
    assert!(text.contains("CD-TLARS-043"), "{text}");
}

#[test]
fn the_call_is_deterministic_and_passes_the_config_and_the_spec() {
    let case = case("suite/Foo");
    let args = run_args(
        &case,
        Path::new("/sandbox"),
        Path::new("/meta"),
        Some("final"),
    )
    .expect("chamada");
    assert!(args.windows(2).any(|w| w == ["-lncheck", "final"]));
    assert!(args.windows(2).any(|w| w == ["-workers", "1"]));
    assert!(args.windows(2).any(|w| w == ["-fp", "0"]));
    assert!(args.windows(2).any(|w| w == ["-seed", "1"]));
    assert!(args.iter().any(|a| a == "/sandbox/Foo.cfg"));
    assert_eq!(args.last().map(String::as_str), Some(case.tla.as_str()));
}

#[test]
fn without_lncheck_the_call_is_the_one_the_asb_makes() {
    let case = case("suite/Foo");
    let args = run_args(&case, Path::new("/sandbox"), Path::new("/meta"), None).expect("chamada");
    assert!(!args.iter().any(|arg| arg == "-lncheck"));
    assert!(args.windows(2).any(|w| w == ["-workers", "1"]));
}

#[test]
fn a_case_without_a_config_is_an_error() {
    let mut case = case("suite/Foo");
    case.cfg = String::new();
    assert!(run_args(&case, Path::new("/sandbox"), Path::new("/meta"), None).is_err());
}
