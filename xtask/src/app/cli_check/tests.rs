use super::*;
use crate::domain::run::Sandbox;
use crate::infra::scratch_dir;
use std::cell::RefCell;
use std::time::Duration;

struct FakeDigest;

impl TextDigest for FakeDigest {
    fn sha256_hex_of_text(&self, text: &str) -> String {
        format!("sha:{}", text.len())
    }
}

struct FakeSandboxer;

impl Sandboxer for FakeSandboxer {
    fn stage(&self, case: &SpecCase, attempt: u32) -> Result<Sandbox> {
        let dir = scratch_dir(&format!("cli-check-{}-{attempt}", case.slug()));
        Ok(Sandbox {
            metadir: dir.join("meta"),
            dir,
        })
    }
}

/// Responde com o que o teste programou para o primeiro argumento depois das opções.
struct FakeRunner {
    answers: RefCell<Vec<RawRun>>,
}

impl CommandRunner for FakeRunner {
    fn run(&self, _args: &[String], _dir: &Path) -> Result<RawRun> {
        Ok(self.answers.borrow_mut().remove(0))
    }
}

fn raw(code: i32, stdout: &str, stderr: &str) -> RawRun {
    RawRun {
        status: RunStatus::Exited(code),
        stdout: stdout.as_bytes().to_vec(),
        stderr: stderr.as_bytes().to_vec(),
        elapsed: Duration::from_millis(1),
    }
}

fn case(id: &str) -> SpecCase {
    crate::app::test_support::case(id)
}

fn ruler(census: &[(&str, &str)], manifest: &[(&str, &str)]) -> Ruler {
    Ruler {
        manifest: manifest
            .iter()
            .map(|(id, text)| {
                (
                    id.to_string(),
                    ManifestRow {
                        lines: text.lines().count() + 1,
                        sha256: format!("sha:{}", text.len() + "status exit:0\n".len()),
                    },
                )
            })
            .collect(),
        census: census
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect(),
        decisions: BTreeMap::new(),
    }
}

fn run_check(answers: Vec<RawRun>, ids: &[&str], ruler: &Ruler) -> CheckReport {
    let runner = FakeRunner {
        answers: RefCell::new(answers),
    };
    let expected = BTreeMap::new();
    let checker = CliChecker {
        sandboxer: &FakeSandboxer,
        runner: &runner,
        digest: &FakeDigest,
        expected_texts: &expected,
    };
    let cases: Vec<SpecCase> = ids.iter().map(|id| case(id)).collect();
    checker
        .check_corpus(&cases, ruler, &mut |_| {})
        .expect("conferir")
}

#[test]
fn an_equal_pair_a_different_one_and_an_excluded_one() {
    let ruler = ruler(
        &[
            ("A", "compare"),
            ("B", "compare"),
            ("C", "excluded:timeout"),
        ],
        &[("A", "ok\n"), ("B", "ok\n")],
    );
    let report = run_check(
        vec![raw(0, "ok\n", ""), raw(0, "diferente\n", "")],
        &["A", "B", "C"],
        &ruler,
    );
    assert_eq!(report.equal, ["A"]);
    assert_eq!(report.different.len(), 1);
    assert_eq!(report.different[0].0, "B");
    assert!(describe(&report).contains("iguais: 1 | diferentes: 1"));
}

#[test]
fn a_pair_where_the_jar_reports_a_fingerprint_failure_is_compared_like_any_other() {
    let ruler = ruler(&[("A", "compare")], &[("A", "ok\n")]);
    let runner = FakeRunner {
        answers: RefCell::new(vec![raw(
            75,
            "Error: The error occurred when TLC was evaluating the nested\n",
            "",
        )]),
    };
    let expected = BTreeMap::from([(
        "A".to_string(),
        "x\nError: TLC was unable to fingerprint.\n".to_string(),
    )]);
    let checker = CliChecker {
        sandboxer: &FakeSandboxer,
        runner: &runner,
        digest: &FakeDigest,
        expected_texts: &expected,
    };
    let report = checker
        .check_corpus(&[case("A")], &ruler, &mut |_| {})
        .expect("conferir");
    assert_eq!(
        report.different.len(),
        1,
        "a pilha de impressão digital já não é pendência"
    );
    assert_eq!(report.different[0].0, "A");
    assert!(report.equal.is_empty());
}

#[test]
fn the_manifest_and_label_files_are_read_by_column() {
    let manifest = parse_manifest("id\tlines\tsha256\nA\t3\tabc\n").expect("manifesto");
    assert_eq!(
        manifest["A"],
        ManifestRow {
            lines: 3,
            sha256: "abc".into()
        }
    );
    let extended = parse_manifest(
        "id\tlines\tsha256\tverdict\texit_code\tverdict_only\nA\t3\tabc\tsuccess\t0\t0\n",
    )
    .expect("colunas novas");
    assert_eq!(extended["A"], manifest["A"]);
    assert!(parse_manifest("id\tlines\tsha256\nA\tx\tabc\n").is_err());
    assert!(parse_manifest("id\tlines\tsha256\nA\t3\n").is_err());
    let labels = parse_labels("id\tclass\treason\nA\tcompare\t\nB\texcluded:timeout\tmotivo\n");
    assert_eq!(labels["B"], "excluded:timeout");
}

#[test]
fn the_first_difference_names_the_line_and_both_texts() {
    assert_eq!(
        first_difference("a\nb\nc\n", "a\nx\nc\n"),
        "linha 2: jar \"b\" contra binário \"x\""
    );
    assert_eq!(
        first_difference("a\n", "a\nb\n"),
        "linha 2: jar \"<fim>\" contra binário \"b\""
    );
}

#[test]
fn the_listing_lets_the_decision_check_see_files_left_next_to_the_spec() {
    let dir = scratch_dir("cli-check-listing");
    std::fs::write(dir.join("a"), "").expect("escrever");
    let before = listing(&dir).expect("listar");
    std::fs::write(dir.join("b"), "").expect("escrever");
    let after = listing(&dir).expect("listar");
    assert!(after.iter().any(|f| !before.contains(f)));
}

#[test]
fn incomplete_decision_runs_are_not_equal_even_with_a_matching_success_marker() {
    let cases = [
        case("Timeout"),
        case("Signal"),
        case("TimeoutOk"),
        case("SignalOk"),
    ];
    let mut ruler = ruler(
        &[
            ("Timeout", "compare"),
            ("Signal", "compare"),
            ("TimeoutOk", "compare"),
            ("SignalOk", "compare"),
        ],
        &[],
    );
    ruler.decisions = BTreeMap::from([
        ("Timeout".into(), "invalid".into()),
        ("Signal".into(), "invalid".into()),
        ("TimeoutOk".into(), "valid".into()),
        ("SignalOk".into(), "valid".into()),
    ]);
    let answers = [
        (RunStatus::TimedOut, ""),
        (RunStatus::Signaled, ""),
        (RunStatus::TimedOut, SUCCESS_PHRASE),
        (RunStatus::Signaled, SUCCESS_PHRASE),
    ]
    .into_iter()
    .map(|(status, stdout)| RawRun {
        status,
        ..raw(0, stdout, "")
    })
    .collect();
    let runner = FakeRunner {
        answers: RefCell::new(answers),
    };
    let expected = BTreeMap::new();
    let checker = CliChecker {
        sandboxer: &FakeSandboxer,
        runner: &runner,
        digest: &FakeDigest,
        expected_texts: &expected,
    };
    let mut report = CheckReport::default();
    checker
        .check_decisions(&cases, &ruler, &mut |_| {}, &mut report)
        .expect("conferir");
    assert_eq!(report.decisions_equal, 0, "timeout/sinal não é decisão");
    assert_eq!(report.incomplete.len(), 4);
    let description = describe(&report);
    assert!(description.contains("timeout"), "{description}");
    assert!(description.contains("signal"), "{description}");
}

#[test]
fn matching_incomplete_corpus_outputs_do_not_prove_parity() {
    for status in [RunStatus::TimedOut, RunStatus::Signaled] {
        let text = canonical_text(&status, "", "", "");
        let mut ruler = ruler(&[("A", "compare")], &[]);
        ruler.manifest.insert(
            "A".into(),
            ManifestRow {
                lines: text.lines().count(),
                sha256: FakeDigest.sha256_hex_of_text(&text),
            },
        );
        let report = run_check(
            vec![RawRun {
                status: status.clone(),
                ..raw(0, "", "")
            }],
            &["A"],
            &ruler,
        );
        assert!(
            report.equal.is_empty(),
            "saída incompleta idêntica não é paridade"
        );
        assert_eq!(
            report.incomplete,
            [("A".into(), format!("corpus: {}", status.label()))]
        );
        assert!(describe(&report).contains(&status.label()));
    }
}

/// Guarda os argumentos de cada execução, além de responder com o que o teste programou.
struct RecordingRunner {
    runs: RefCell<Vec<Vec<String>>>,
    answers: RefCell<Vec<RawRun>>,
}

impl CommandRunner for RecordingRunner {
    fn run(&self, args: &[String], _dir: &Path) -> Result<RawRun> {
        self.runs.borrow_mut().push(args.to_vec());
        Ok(self.answers.borrow_mut().remove(0))
    }
}

/// Os argumentos de uma execução da régua para um par de uma classe.
fn corpus_args(class: &str) -> Vec<String> {
    let ruler = ruler(&[("A", class)], &[("A", "ok\n")]);
    let runner = RecordingRunner {
        runs: RefCell::new(Vec::new()),
        answers: RefCell::new(vec![raw(0, "ok\n", "")]),
    };
    let expected = BTreeMap::new();
    let checker = CliChecker {
        sandboxer: &FakeSandboxer,
        runner: &runner,
        digest: &FakeDigest,
        expected_texts: &expected,
    };
    checker
        .check_corpus(&[case("A")], &ruler, &mut |_| {})
        .expect("conferir");
    let runs = runner.runs.borrow();
    runs[0].clone()
}

/// `compare` compara a saída inteira e fixa a checagem temporal em `final`: a periódica do
/// `default` dispara no instante em que o grafo cresce, então o número de linhas dela depende da
/// carga da máquina.
#[test]
fn the_compare_class_pins_the_temporal_check_to_the_end() {
    let args = corpus_args("compare");
    assert!(
        args.windows(2)
            .any(|pair| pair[0] == "-lncheck" && pair[1] == "final"),
        "{args:?}"
    );
}

/// `compare:verdict` compara só veredito e término: roda o `default` do jar, que é o que o
/// usuário vê, e não leva `-lncheck`.
#[test]
fn the_verdict_class_runs_in_the_jar_default_mode() {
    let args = corpus_args("compare:verdict");
    assert!(!args.iter().any(|arg| arg == "-lncheck"), "{args:?}");
    assert!(
        args.windows(2)
            .any(|pair| pair[0] == "-metadir" && pair[1].ends_with("meta")),
        "{args:?}"
    );
}

/// A classe de veredito compara veredito e término: dois contraexemplos diferentes (o jar com e
/// sem carga escolhe traços diferentes) são iguais, e um término diferente não é.
#[test]
fn the_verdict_class_compares_the_verdict_and_the_status() {
    let loaded_jar = "Checking temporal properties for the current state space with 718 total \
                      distinct states at (2026-11-25 13:47:26)\n\
                      Error: Temporal properties were violated.\n\n\
                      State 1: <Initial predicate>\n\
                      /\\ maxBal = (a1 :> -1 @@ a2 :> 4 @@ a3 :> -1)\n";
    let port = "Error: Temporal properties were violated.\n\n\
                State 1: <Initial predicate>\n\
                /\\ maxBal = (a1 :> -1 @@ a2 :> 0 @@ a3 :> 4)\n";
    let text = verdict_text(&RunStatus::Exited(13), loaded_jar);
    let mut ruler = ruler(&[("A", "compare:verdict")], &[]);
    ruler.manifest.insert(
        "A".into(),
        ManifestRow {
            lines: text.lines().count(),
            sha256: FakeDigest.sha256_hex_of_text(&text),
        },
    );
    let report = run_check(vec![raw(13, port, "")], &["A"], &ruler);
    assert_eq!(
        report.equal,
        ["A"],
        "traço diferente não derruba o veredito"
    );
    let report = run_check(vec![raw(0, port, "")], &["A"], &ruler);
    assert_eq!(report.different.len(), 1, "término diferente é diferença");
}
