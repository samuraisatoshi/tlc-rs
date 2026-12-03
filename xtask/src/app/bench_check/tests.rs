use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::*;
use crate::domain::run::{RawRun, Sandbox};

struct FakeSandboxer;

impl Sandboxer for FakeSandboxer {
    fn stage(&self, case: &SpecCase, attempt: u32) -> Result<Sandbox> {
        let leaf = format!("{}/attempt-{attempt}", case.slug());
        Ok(Sandbox {
            dir: PathBuf::from(format!("/sb/sandbox/{leaf}")),
            metadir: PathBuf::from(format!("/sb/metadir/{leaf}")),
        })
    }
}

/// Devolve as respostas na ordem em que a régua chama: jar, e o binário só quando o jar executou.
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

fn measure(answers: Vec<RawRun>, ids: &[&str]) -> (BenchReport, Vec<(String, BenchClass)>) {
    let runner = FakeRunner {
        answers: RefCell::new(answers),
    };
    let checker = BenchChecker {
        sandboxer: &FakeSandboxer,
        jar: &runner,
        binary: &runner,
        deadline: Duration::from_secs(120),
    };
    let cases: Vec<SpecCase> = ids.iter().map(|id| case(id)).collect();
    checker.check(&cases, &mut |_| {}).expect("medir a régua")
}

const OK: &str = "Model checking completed. No error has been found.\n6 states generated, 4 distinct states found, 0 states left on queue.\n";
const TLAPS: &str = "File does not exist: /tmp/run/TLAPS.tla while looking in these directories: jar:x\n\nFatal errors while parsing TLA+ spec in file MC_sums_even\n\nCannot find source file for module TLAPS imported in module sums_even.\n\nError: Parsing or semantic analysis failed.\n";

fn class_of<'a>(classes: &'a [(String, BenchClass)], id: &str) -> &'a BenchClass {
    &classes
        .iter()
        .find(|(current, _)| current == id)
        .expect("cada spec tem classe")
        .1
}

#[test]
fn identical_outputs_are_same_and_every_case_has_exactly_one_class() {
    let (report, classes) = measure(
        vec![raw(RunStatus::Exited(0), OK), raw(RunStatus::Exited(0), OK)],
        &["A"],
    );
    assert_eq!(report.total, 1);
    assert_eq!(report.same, ["A"]);
    assert_eq!(report.jar_ran(), 1);
    assert_eq!(report.compared(), 1);
    assert!(matches!(class_of(&classes, "A"), BenchClass::Same));
    assert_eq!(
        report.same.len() + report.different.len() + report.incomplete.len() + report.timeout.len(),
        report.total,
        "nenhuma spec pode ficar sem classificação"
    );
}

#[test]
fn a_different_sentence_is_a_difference_with_the_first_line() {
    let violation = "Error: Invariant Inv is violated.\n\n";
    let (report, classes) = measure(
        vec![
            raw(RunStatus::Exited(0), OK),
            raw(RunStatus::Exited(12), violation),
        ],
        &["A"],
    );
    assert_eq!(report.different.len(), 1);
    assert_eq!(report.different[0].0, "A");
    assert!(
        report.different[0].1.contains("linha 1")
            && report.different[0].1.contains("jar")
            && report.different[0].1.contains("binário"),
        "{:?}",
        report.different
    );
    assert!(matches!(class_of(&classes, "A"), BenchClass::Differs(_)));
    assert!(describe(&report).contains("diferentes 1"));
}

#[test]
fn the_jar_not_loading_the_spec_is_incomplete_with_the_module_and_the_binary_is_not_run() {
    let (report, classes) = measure(vec![raw(RunStatus::Exited(150), TLAPS)], &["A"]);
    assert!(report.same.is_empty() && report.different.is_empty());
    assert_eq!(report.incomplete.len(), 1);
    let reason = &report.incomplete[0].1;
    assert!(reason.contains("TLAPS"), "{reason}");
    assert!(reason.contains("error-spec-parse"), "{reason}");
    assert_eq!(report.jar_ran(), 0);
    assert!(matches!(class_of(&classes, "A"), BenchClass::Incomplete(_)));
    let text = describe(&report);
    assert!(text.contains("incompletas"), "{text}");
    assert!(text.contains("0 de 1"), "{text}");
}

#[test]
fn a_state_space_too_large_and_an_unknown_exit_are_incomplete_too() {
    for code in [152, 255] {
        let (report, _) = measure(vec![raw(RunStatus::Exited(code), "Error: algo\n")], &["A"]);
        assert_eq!(report.incomplete.len(), 1, "exit {code}");
    }
}

#[test]
fn a_timeout_has_the_deadline_and_never_counts_as_parity() {
    let (report, classes) = measure(vec![raw(RunStatus::TimedOut, OK)], &["A"]);
    assert_eq!(report.timeout.len(), 1);
    assert!(
        report.timeout[0].1.contains("120 s"),
        "{:?}",
        report.timeout
    );
    assert_eq!(report.jar_ran(), 0);
    assert!(matches!(class_of(&classes, "A"), BenchClass::Timeout(_)));
    assert!(describe(&report).contains("timeout"));
}

#[test]
fn the_metadir_of_each_sandbox_is_masked_so_the_two_sides_compare() {
    let jar = text_of(
        &RunStatus::Exited(0),
        "Checkpointing of run /sb/metadir/A/attempt-1\nok\n",
        "",
        Path::new("/sb/sandbox/A/attempt-1"),
        Path::new("/sb/metadir/A/attempt-1"),
    );
    let binary = text_of(
        &RunStatus::Exited(0),
        "Checkpointing of run /sb/metadir/A/attempt-2\nok\n",
        "",
        Path::new("/sb/sandbox/A/attempt-2"),
        Path::new("/sb/metadir/A/attempt-2"),
    );
    assert_eq!(jar, binary);
    assert!(jar.contains("<METADIR>"), "{jar}");
}

#[test]
fn the_call_is_deterministic_and_passes_the_config_outside_the_metadir() {
    let case = case("suite/Foo");
    let args = run_args(&case, Path::new("/sandbox"), Path::new("/meta")).expect("chamada");
    assert!(args.windows(2).any(|w| w == ["-workers", "1"]));
    assert!(args.windows(2).any(|w| w == ["-fp", "0"]));
    assert!(args.windows(2).any(|w| w == ["-seed", "1"]));
    assert!(args.windows(2).any(|w| w == ["-lncheck", "final"]));
    assert!(args.windows(2).any(|w| w == ["-metadir", "/meta"]));
    assert!(args.iter().any(|arg| arg == "/sandbox/Foo.cfg"));
    assert_eq!(args.last().map(String::as_str), Some(case.tla.as_str()));
}

#[test]
fn a_case_without_a_config_is_refused() {
    let mut case = case("suite/Foo");
    case.cfg = String::new();
    assert!(run_args(&case, Path::new("/sandbox"), Path::new("/meta")).is_err());
}

#[test]
fn the_baseline_lists_every_class_in_id_order() {
    let report = BenchReport {
        total: 4,
        same: vec!["B".into()],
        different: vec![("D".into(), "linha 1".into())],
        incomplete: vec![("A".into(), "falta TLAPS".into())],
        timeout: vec![("C".into(), "prazo".into())],
        deadline_dependent: vec!["C".into()],
    };
    let classes = vec![
        ("B".to_string(), BenchClass::Same),
        ("D".to_string(), BenchClass::Differs("linha 1".into())),
        (
            "A".to_string(),
            BenchClass::Incomplete("falta TLAPS".into()),
        ),
        ("C".to_string(), BenchClass::Timeout("prazo".into())),
    ];
    assert_eq!(
        report.baseline_text(&classes, 600),
        "# timeout-secs 600\nid\tstatus\nA\tincompleto\nB\tsame\nC\ttimeout\nD\tdifere\n"
    );
}

#[test]
fn a_port_timeout_is_a_deadline_dependent_difference() {
    let (report, classes) = measure(
        vec![raw(RunStatus::Exited(0), OK), raw(RunStatus::TimedOut, OK)],
        &["A"],
    );
    assert!(matches!(class_of(&classes, "A"), BenchClass::Differs(_)));
    assert_eq!(report.deadline_dependent, ["A"]);
}

#[test]
fn a_jar_timeout_is_deadline_dependent_too() {
    let (report, _) = measure(vec![raw(RunStatus::TimedOut, OK)], &["A"]);
    assert_eq!(report.timeout.len(), 1);
    assert_eq!(report.deadline_dependent, ["A"]);
}
