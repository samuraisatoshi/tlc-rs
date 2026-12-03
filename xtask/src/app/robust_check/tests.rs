use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::*;
use crate::domain::ports::Sandboxer;
use crate::domain::robust::describe;
use crate::domain::run::{RawRun, Sandbox};
use crate::domain::spec_case::Pairing;

struct FakeSandboxer;

impl Sandboxer for FakeSandboxer {
    fn stage(&self, case: &SpecCase, attempt: u32) -> Result<Sandbox> {
        Ok(Sandbox {
            dir: PathBuf::from(format!("/sb/sandbox/{}-{attempt}", case.slug())),
            metadir: PathBuf::from(format!("/sb/metadir/{}-{attempt}", case.slug())),
        })
    }
}

struct ScriptedRunner {
    answers: RefCell<VecDeque<RawRun>>,
}

impl CommandRunner for ScriptedRunner {
    fn run(&self, _args: &[String], _dir: &Path) -> Result<RawRun> {
        Ok(self.answers.borrow_mut().pop_front().expect(" resposta"))
    }
}

fn raw(status: RunStatus, stdout: &str, stderr: &str) -> RawRun {
    RawRun {
        status,
        stdout: stdout.as_bytes().to_vec(),
        stderr: stderr.as_bytes().to_vec(),
        elapsed: Duration::from_millis(1),
    }
}

fn case(id: &str, kind: CaseKind) -> RobustCase {
    RobustCase {
        id: id.to_string(),
        case: SpecCase {
            id: id.to_string(),
            dir: PathBuf::from("/fixtures"),
            tla: "Foo.tla".to_string(),
            cfg: "Foo.cfg".to_string(),
            pairing: Pairing::SameName,
        },
        kind,
    }
}

fn check(answers: Vec<RawRun>, ids: &[&str]) -> (RobustReport, Vec<(String, RobustClass)>) {
    check_cases(
        answers,
        &ids.iter()
            .map(|id| case(id, CaseKind::Mutation))
            .collect::<Vec<_>>(),
    )
}

fn check_cases(
    answers: Vec<RawRun>,
    cases: &[RobustCase],
) -> (RobustReport, Vec<(String, RobustClass)>) {
    let runner = ScriptedRunner {
        answers: RefCell::new(answers.into()),
    };
    let checker = RobustChecker {
        sandboxer: &FakeSandboxer,
        jar: &runner,
        binary: &runner,
    };
    checker.check(cases, &mut |_| {}).expect("medir")
}

const PARSE: &str = "Parsing file <SPECDIR>/Foo.tla\n***Parse Error***\nWas expecting \"====\"\n";
const OK: &str = "Model checking completed. No error has been found.\n5 states generated, 3 distinct states found, 0 states left on queue.\n";

#[test]
fn the_same_text_on_both_sides_is_same() {
    let (report, _) = check(
        vec![
            raw(RunStatus::Exited(0), OK, ""),
            raw(RunStatus::Exited(0), OK, ""),
        ],
        &["A#truncate-50"],
    );
    assert_eq!(report.same, ["A#truncate-50"]);
    assert_eq!(report.same_error, 0, "o jar terminou sem erro");
    assert!(report.panic.is_empty() && report.different.is_empty());
    assert!(
        describe(&report).starts_with("Robustez: 1 casos | iguais 1 | diferentes 0 | jar-falha 0"),
        "{:?}",
        describe(&report)
    );
}

#[test]
fn a_structured_error_is_compared_by_the_first_line_and_counted() {
    let (report, _) = check(
        vec![
            raw(RunStatus::Exited(150), PARSE, ""),
            raw(RunStatus::Exited(150), PARSE, ""),
        ],
        &["A#truncate-50"],
    );
    assert_eq!(report.same, ["A#truncate-50"]);
    assert_eq!(
        report.same_error, 1,
        "a linha de erro conta como estruturada"
    );
}

#[test]
fn a_later_difference_with_the_jar_alive_is_reported() {
    let other = "Model checking completed. No error has been found.\n7 states generated, 4 distinct states found, 0 states left on queue.\n";
    let (report, _) = check(
        vec![
            raw(RunStatus::Exited(0), OK, ""),
            raw(RunStatus::Exited(0), other, ""),
        ],
        &["A#delete-line"],
    );
    assert_eq!(report.different.len(), 1, "{:?}", report.different);
    assert!(
        report.different[0].1.contains("linha 2"),
        "{:?}",
        report.different
    );
}

#[test]
fn a_port_panic_is_its_own_class_with_the_message() {
    let (report, classes) = check(
        vec![
            raw(RunStatus::Exited(150), PARSE, ""),
            raw(
                RunStatus::Exited(3),
                "",
                "thread 'tlc-rs' panicked at src/x.rs:1:2:\nindex fora da faixa\n",
            ),
        ],
        &["A#non-utf8"],
    );
    assert_eq!(report.panic.len(), 1);
    assert_eq!(report.panic[0].0, "A#non-utf8");
    assert!(
        report.panic[0].1.contains("panicked at src/x.rs"),
        "{:?}",
        report.panic
    );
    assert_eq!(classes[0].1.status(), "panic");
    assert!(
        describe(&report).contains("panics do port 1"),
        "{:?}",
        describe(&report)
    );
}

#[test]
fn a_structured_internal_error_of_the_port_counts_as_a_panic() {
    let (report, _) = check(
        vec![
            raw(RunStatus::Exited(150), PARSE, ""),
            raw(
                RunStatus::Exited(3),
                "",
                "Error: tlc-rs internal error: índice fora da faixa\n",
            ),
        ],
        &["A#deep-nesting"],
    );
    assert_eq!(report.panic.len(), 1);
    assert!(
        report.panic[0].1.contains("internal error"),
        "{:?}",
        report.panic
    );
}

#[test]
fn a_jar_internal_failure_is_jar_failure_with_the_jar_message() {
    let crash = "Error: This was a Java StackOverflowError. It was probably the result\nof an incorrect recursive function definition.\n";
    let (report, classes) = check(
        vec![
            raw(RunStatus::Exited(255), crash, ""),
            raw(RunStatus::Exited(0), OK, ""),
        ],
        &["A#deep-nesting"],
    );
    assert_eq!(report.jar_failure.len(), 1, "{:?}", report.jar_failure);
    assert!(
        report.jar_failure[0].1.contains("StackOverflowError"),
        "{:?}",
        report.jar_failure
    );
    assert_eq!(report.different.len(), 0, "falha do jar não é diferença");
    assert_eq!(classes[0].1.status(), "jar-falha");
    assert!(
        describe(&report).contains("jar-falha 1"),
        "{:?}",
        describe(&report)
    );
}

#[test]
fn a_port_panic_wins_over_the_jar_failure() {
    let crash = "Error: This was a Java StackOverflowError.\n";
    let (report, classes) = check(
        vec![
            raw(RunStatus::Exited(255), crash, ""),
            raw(
                RunStatus::Exited(3),
                "",
                "thread 'tlc-rs' panicked at src/y.rs:1:1:\nboom\n",
            ),
        ],
        &["A#deep-nesting"],
    );
    assert_eq!(report.panic.len(), 1);
    assert!(report.jar_failure.is_empty());
    assert_eq!(classes[0].1.status(), "panic");
}

#[test]
fn an_unstable_jar_in_the_concurrent_family_is_its_own_class() {
    let totals_a = "Model checking completed. No error has been found.\n5 states generated, 3 distinct states found, 0 states left on queue.\n";
    let totals_b = "Model checking completed. No error has been found.\n9 states generated, 7 distinct states found, 0 states left on queue.\n";
    let cases = [case("A#workers-4", CaseKind::Concurrent { workers: 4 })];
    let (report, classes) = check_cases(
        vec![
            raw(RunStatus::Exited(0), totals_a, ""),
            raw(RunStatus::Exited(0), totals_b, ""),
        ],
        &cases,
    );
    assert_eq!(report.unstable.len(), 1, "{:?}", report.unstable);
    assert!(
        report.unstable[0].1.contains("-workers 4"),
        "{:?}",
        report.unstable
    );
    assert_eq!(classes[0].1.status(), "instavel");
    assert!(
        describe(&report).contains("instaveis 1"),
        "{:?}",
        describe(&report)
    );
}

#[test]
fn a_stable_concurrent_jar_is_compared_by_verdict_and_totals() {
    let cases = [case("A#workers-4", CaseKind::Concurrent { workers: 4 })];
    let (report, _) = check_cases(
        vec![
            raw(RunStatus::Exited(0), OK, ""),
            raw(RunStatus::Exited(0), OK, ""),
            raw(RunStatus::Exited(0), OK, ""),
        ],
        &cases,
    );
    assert_eq!(report.same, ["A#workers-4"]);
    assert!(report.unstable.is_empty() && report.different.is_empty());
}

/// CD-TLARS-084: numa busca que falha com mais de um worker, o gerado, o distinto e o que sobra
/// na fila do jar dependem de qual worker achou o erro primeiro. Medido no jar pinado com o
/// DieHard: `-workers 2` deu 396, 402 e 408 estados gerados em três execuções, e `-workers 3` deu
/// 510, 510 e 456. O veredito é o que se compara.
#[test]
fn a_failing_concurrent_search_is_compared_by_the_verdict_only() {
    let jar_text = "Error: Invariant Inv is violated.\nError: The behavior up to this point is:\nState 1: <Initial predicate>\nb = 0\n510 states generated, 87 distinct states found, 0 states left on queue.\n";
    let port_text = "Error: Invariant Inv is violated.\nError: The behavior up to this point is:\nState 1: <Initial predicate>\nb = 0\n252 states generated, 54 distinct states found, 8 states left on queue.\n";
    let cases = [case(
        "DieHard#workers-4",
        CaseKind::Concurrent { workers: 4 },
    )];
    let (report, classes) = check_cases(
        vec![
            raw(RunStatus::Exited(12), jar_text, ""),
            raw(RunStatus::Exited(12), jar_text, ""),
            raw(RunStatus::Exited(12), port_text, ""),
        ],
        &cases,
    );
    assert_eq!(report.same, ["DieHard#workers-4"], "{:?}", report.different);
    assert_eq!(classes[0].1.status(), "same");
}

/// A busca que termina continua comparando os totais: sem erro, os três números são do modelo.
#[test]
fn a_completed_concurrent_search_still_compares_the_totals() {
    let jar_text = "Model checking completed. No error has been found.\n607 states generated, 101 distinct states found, 0 states left on queue.\n";
    let port_text = "Model checking completed. No error has been found.\n252 states generated, 54 distinct states found, 0 states left on queue.\n";
    let cases = [case("A#workers-4", CaseKind::Concurrent { workers: 4 })];
    let (report, classes) = check_cases(
        vec![
            raw(RunStatus::Exited(0), jar_text, ""),
            raw(RunStatus::Exited(0), jar_text, ""),
            raw(RunStatus::Exited(0), port_text, ""),
        ],
        &cases,
    );
    assert_eq!(report.different.len(), 1, "{:?}", report.same);
    assert_eq!(classes[0].1.status(), "difere");
}

#[test]
fn the_call_is_deterministic_and_passes_the_workers_config_and_spec() {
    let case = case("A#x", CaseKind::Mutation).case;
    let args = run_args(&case, Path::new("/sandbox"), Path::new("/meta"), 4).expect("chamada");
    assert!(args.windows(2).any(|w| w == ["-workers", "4"]));
    assert!(args.windows(2).any(|w| w == ["-fp", "0"]));
    assert!(args.windows(2).any(|w| w == ["-seed", "1"]));
    assert!(args.windows(2).any(|w| w == ["-lncheck", "final"]));
    assert!(args.windows(2).any(|w| w == ["-metadir", "/meta"]));
    assert!(args
        .windows(2)
        .any(|w| w == ["-config", "/sandbox/Foo.cfg"]));
    assert_eq!(args.last().map(String::as_str), Some("Foo.tla"));
}

#[test]
fn a_case_without_a_config_is_an_error() {
    let mut case = case("A#x", CaseKind::Mutation).case;
    case.cfg = String::new();
    assert!(run_args(&case, Path::new("/sandbox"), Path::new("/meta"), 1).is_err());
}
