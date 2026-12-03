use super::*;

#[test]
fn the_first_diagnostic_is_the_first_error_or_utility_marker() {
    let text = "TLC2 Version 2.19\nParsing file <SPECDIR>/Foo.tla\n***Parse Error***\n\
        Was expecting \"====\"\nError: Parsing or semantic analysis failed.\n";
    assert_eq!(first_diagnostic(text).as_deref(), Some("***Parse Error***"));
    assert_eq!(
        first_diagnostic("banner\n\njava.lang.NullPointerException\n").as_deref(),
        Some("java.lang.NullPointerException")
    );
    assert_eq!(
        first_diagnostic("banner\nError: boom\n").as_deref(),
        Some("Error: boom")
    );
    assert_eq!(
        first_diagnostic("banner\nModel checking completed.\n"),
        None
    );
}

#[test]
fn a_panic_is_found_in_the_structured_defect_or_in_the_raw_line() {
    assert_eq!(
        panic_of("", "Error: tlc-rs internal error: índice fora da faixa\n"),
        Some("Error: tlc-rs internal error: índice fora da faixa".to_string())
    );
    let raw =
        "thread 'tlc-rs' panicked at src/x.rs:1:2:\nindex out of bounds\nnote: run with ...\n";
    let message = panic_of("", raw).expect("pânico");
    assert!(message.contains("panicked at src/x.rs"), "{message}");
    assert!(message.contains("index out of bounds"), "{message}");
    assert_eq!(panic_of("Model checking completed.\n", ""), None);
    assert_eq!(panic_of("", ""), None);
}

fn observation(
    status: RunStatus,
    diagnostic: Option<&str>,
    text: &str,
    panic: Option<&str>,
    jar_failure: Option<&str>,
) -> Observation {
    Observation {
        status,
        diagnostic: diagnostic.map(str::to_string),
        text: text.to_string(),
        panic: panic.map(str::to_string),
        jar_failure: jar_failure.map(str::to_string),
    }
}

#[test]
fn the_port_panic_wins_even_when_the_jar_timed_out() {
    let class = classify(
        &observation(RunStatus::TimedOut, None, "", None, None),
        &observation(
            RunStatus::Exited(3),
            Some("Error: tlc-rs internal error: x"),
            "",
            Some("Error: tlc-rs internal error: x"),
            None,
        ),
    );
    assert_eq!(class.status(), "panic");
    assert!(matches!(class, RobustClass::Panic(_)));
}

#[test]
fn the_port_panic_wins_over_the_jar_failure() {
    let class = classify(
        &observation(
            RunStatus::Exited(255),
            Some("Error: This was a Java StackOverflowError."),
            "",
            None,
            Some("jar exit:255: StackOverflowError"),
        ),
        &observation(
            RunStatus::Exited(3),
            None,
            "",
            Some("thread 'tlc-rs' panicked at x"),
            None,
        ),
    );
    assert_eq!(class.status(), "panic");
}

#[test]
fn a_jar_failure_in_255_is_its_own_class() {
    let class = classify(
        &observation(
            RunStatus::Exited(255),
            Some("Error: This was a Java StackOverflowError."),
            "",
            None,
            Some("jar exit:255: Error: This was a Java StackOverflowError."),
        ),
        &observation(RunStatus::Exited(0), None, "ok\n", None, None),
    );
    assert_eq!(class.status(), "jar-falha");
    assert!(
        matches!(class, RobustClass::JarFailure(ref message) if message.contains("StackOverflowError"))
    );
}

#[test]
fn same_needs_the_same_code_and_the_same_diagnostic_line() {
    let same = classify(
        &observation(
            RunStatus::Exited(150),
            Some("***Parse Error***"),
            "a\n",
            None,
            None,
        ),
        &observation(
            RunStatus::Exited(150),
            Some("***Parse Error***"),
            "b\n",
            None,
            None,
        ),
    );
    assert_eq!(
        same,
        RobustClass::Same,
        "com o jar falhando estruturado, só a primeira linha decide"
    );
    let code = classify(
        &observation(
            RunStatus::Exited(150),
            Some("***Parse Error***"),
            "",
            None,
            None,
        ),
        &observation(
            RunStatus::Exited(151),
            Some("***Parse Error***"),
            "",
            None,
            None,
        ),
    );
    assert!(
        matches!(code, RobustClass::Differs(ref detail) if detail.contains("exit:150") && detail.contains("exit:151"))
    );
    let line = classify(
        &observation(
            RunStatus::Exited(150),
            Some("***Parse Error***"),
            "",
            None,
            None,
        ),
        &observation(
            RunStatus::Exited(150),
            Some("Error: outra coisa"),
            "",
            None,
            None,
        ),
    );
    assert!(
        matches!(line, RobustClass::Differs(ref detail) if detail.contains("***Parse Error***"))
    );
}

#[test]
fn with_the_jar_alive_the_whole_text_decides() {
    let class = classify(
        &observation(
            RunStatus::Exited(0),
            None,
            "Model checking completed.\n5 states generated.\n",
            None,
            None,
        ),
        &observation(
            RunStatus::Exited(0),
            None,
            "Model checking completed.\n7 states generated.\n",
            None,
            None,
        ),
    );
    assert!(matches!(class, RobustClass::Differs(ref detail) if detail.contains("linha 2")));
    let same = classify(
        &observation(RunStatus::Exited(0), None, "x\n", None, None),
        &observation(RunStatus::Exited(0), None, "x\n", None, None),
    );
    assert_eq!(same, RobustClass::Same);
}

#[test]
fn a_verdict_compares_the_whole_text_even_with_an_error_line() {
    let jar = "Error: Deadlock reached.\n6 states generated, 5 distinct states found, 0 states left on queue.\n";
    let port = "Error: Deadlock reached.\n6 states generated, 5 distinct states found, 3 states left on queue.\n";
    let class = classify(
        &observation(
            RunStatus::Exited(11),
            Some("Error: Deadlock reached."),
            jar,
            None,
            None,
        ),
        &observation(
            RunStatus::Exited(11),
            Some("Error: Deadlock reached."),
            port,
            None,
            None,
        ),
    );
    assert!(
        matches!(class, RobustClass::Differs(ref detail) if detail.contains("linha 2") && detail.contains("3 states left")),
        "{class:?}"
    );
}

#[test]
fn only_a_jar_that_exited_255_with_a_jvm_marker_is_a_failure() {
    let overflow = "Error: This was a Java StackOverflowError.\n";
    assert!(jvm_failure(&RunStatus::Exited(255), overflow, "").is_some());
    assert!(
        jvm_failure(&RunStatus::Exited(150), overflow, "").is_none(),
        "falha estruturada da spec não é falha interna"
    );
    assert!(
        jvm_failure(&RunStatus::Exited(255), "***Parse Error***\n", "").is_none(),
        "erro de parsing com 255 não é falha da JVM"
    );
    let npe = "Error: TLC threw an unexpected exception.\nThe exception was a java.lang.NullPointerException\n";
    assert!(
        jvm_failure(&RunStatus::Exited(255), npe, "").is_none(),
        "exceção que o TLC usa para recusar configuração é caminho de erro, não falha da JVM"
    );
    let config = "Error: TLC threw an unexpected exception.\nThe exception was a tlc2.tool.ConfigFileException\n";
    assert!(jvm_failure(&RunStatus::Exited(255), config, "").is_none());
    let oom = "Error: java.lang.OutOfMemoryError: Java heap space\n";
    assert!(jvm_failure(&RunStatus::Exited(255), oom, "").is_some());
}

#[test]
fn the_concurrent_text_keeps_the_verdict_and_the_totals() {
    let text = "Running breadth-first search Model-Checking with fp 0 and seed 1 with 4 workers on 12 cores with 7282MB heap and 64MB offheap memory [pid: 1] (x).\nParsing file <SPECDIR>/Foo.tla\nState 1: <Init line 1>\nx = 1\n5 states generated, 3 distinct states found, 0 states left on queue.\nThe depth of the complete state graph search is 2.\nstatus exit:0\n";
    let reduced = concurrent_text(text);
    assert!(!reduced.contains("Running breadth-first"), "{reduced}");
    assert!(!reduced.contains("State 1"), "o traço não entra");
    assert!(!reduced.contains("Parsing file"), "{reduced}");
    assert!(
        reduced.contains("5 states generated, 3 distinct states found"),
        "{reduced}"
    );
    assert!(
        !reduced.contains("The depth of the complete state graph search"),
        "a profundidade é artefato de escalonamento: {reduced}"
    );
    assert!(reduced.ends_with("status exit:0\n"), "{reduced}");
}

#[test]
fn a_timeout_and_a_signal_are_classes_of_their_own_and_never_same() {
    let timed = observation(RunStatus::TimedOut, None, "", None, None);
    let timeout = classify(&timed, &timed);
    assert!(matches!(timeout, RobustClass::Timeout(ref detail) if detail.contains("jar")));
    let port_timeout = classify(
        &observation(RunStatus::Exited(150), Some("x"), "", None, None),
        &observation(RunStatus::TimedOut, None, "", None, None),
    );
    assert!(matches!(port_timeout, RobustClass::Timeout(ref detail) if detail.contains("port")));
    let signal = observation(RunStatus::Signaled, None, "", None, None);
    assert!(matches!(
        classify(&signal, &signal),
        RobustClass::Incomplete(_)
    ));
}

#[test]
fn the_baseline_round_trips_the_deadline_and_the_statuses() {
    let classes = vec![
        ("b#unicode".to_string(), RobustClass::Same),
        (
            "a#truncate-50".to_string(),
            RobustClass::Differs("linha jar x contra port y".to_string()),
        ),
    ];
    let report = RobustReport {
        total: 2,
        same: vec!["b#unicode".to_string()],
        ..RobustReport::default()
    };
    let text = report.baseline_text(&classes, 20, "aaa", "bbb");
    assert!(
        text.starts_with(
            "# timeout-secs 20\n# seed 20261129\n# binary-sha256 aaa\n# jar-sha256 bbb\n"
        ),
        "{text}"
    );
    assert_eq!(
        baseline_hashes(&text),
        (Some("aaa".to_string()), Some("bbb".to_string()))
    );
    let (deadline, rows) = parse_baseline(&text);
    assert_eq!(deadline, Some(20));
    assert_eq!(
        rows.get("a#truncate-50").map(String::as_str),
        Some("difere")
    );
    assert_eq!(rows.get("b#unicode").map(String::as_str), Some("same"));
}

#[test]
fn only_a_case_that_was_same_can_regress() {
    let mut floor = BTreeMap::new();
    floor.insert("A#x".to_string(), "same".to_string());
    floor.insert("B#y".to_string(), "difere".to_string());
    let classes = vec![
        ("A#x".to_string(), RobustClass::Differs("agora".to_string())),
        ("B#y".to_string(), RobustClass::Panic("pânico".to_string())),
    ];
    let regressions = regressions(&classes, &floor);
    assert_eq!(regressions.len(), 1, "{regressions:?}");
    assert!(regressions[0].contains("A#x"), "{regressions:?}");
}

#[test]
fn the_summary_prints_every_class_and_every_panic() {
    let report = RobustReport {
        total: 4,
        same: vec!["A#x".to_string()],
        same_error: 1,
        different: vec![("A#y".to_string(), "linha 1: x contra y".to_string())],
        jar_failure: vec![(
            "A#j".to_string(),
            "jar exit:255: Error: This was a Java StackOverflowError.".to_string(),
        )],
        panic: vec![(
            "A#z".to_string(),
            "thread 'tlc-rs' panicked at x".to_string(),
        )],
        ..RobustReport::default()
    };
    let text = describe(&report);
    assert!(
        text.starts_with(
            "Robustez: 4 casos | iguais 1 | diferentes 1 | jar-falha 1 | instaveis 0 | incompletos 0 | timeout 0 | panics do port 1"
        ),
        "{text}"
    );
    assert!(
        text.contains("J A#j: jar exit:255: Error: This was a Java StackOverflowError."),
        "{text}"
    );
    assert!(
        text.contains("P A#z: thread 'tlc-rs' panicked at x"),
        "{text}"
    );
}
