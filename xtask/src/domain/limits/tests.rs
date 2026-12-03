//! As regras da régua dos limites: o que conta como igual, como extensão, como disco cheio e o que
//! é sempre defeito.

use super::*;

fn side(status: RunStatus, first: Option<&str>) -> SideOutcome {
    SideOutcome {
        status,
        first: first.map(str::to_string),
        success: false,
        panic: None,
        lines: 0,
        bytes: 0,
        enospc: false,
        code: None,
        metadir_files: 0,
    }
}

fn exited(code: i32, first: Option<&str>) -> SideOutcome {
    let mut side = side(RunStatus::Exited(code), first);
    side.code = Some(code);
    side
}

fn signalled(signal: Signal) -> SideOutcome {
    let mut side = side(RunStatus::Signaled, None);
    side.code = Some(128 + signal.number());
    side
}

fn success(code: i32) -> SideOutcome {
    let mut side = exited(code, None);
    side.success = true;
    side
}

fn scenario(oracle: Oracle) -> Scenario {
    Scenario {
        id: "caso".to_string(),
        what: "o limite".to_string(),
        oracle,
        jar: Call::of(&["Spec.tla"]),
        port: Call::of(&["Spec.tla"]),
        marker: None,
        count_file: None,
        expect: None,
    }
}

fn with_expect(
    mut scenario: Scenario,
    codes: &'static [i32],
    messages: &'static [&'static str],
) -> Scenario {
    scenario.expect = Some(PortExpect { codes, messages });
    scenario
}

#[test]
fn the_same_code_and_line_is_parity() {
    let scenario = scenario(Oracle::Same);
    let jar = exited(1, Some("Error: at least one worker required."));
    let port = exited(1, Some("Error: at least one worker required."));
    assert_eq!(classify(&scenario, &jar, &port), Class::Same);
}

#[test]
fn a_different_code_names_both_sides() {
    let scenario = scenario(Oracle::Same);
    let class = classify(&scenario, &exited(1, None), &exited(4, None));
    match class {
        Class::Differs(detail) => assert!(detail.contains("Some(1)") && detail.contains("Some(4)")),
        other => panic!("esperava difere, veio {other:?}"),
    }
}

#[test]
fn a_different_first_line_names_the_two_lines() {
    let scenario = scenario(Oracle::Same);
    let class = classify(
        &scenario,
        &exited(1, Some("Error: Error: unrecognized option: -x")),
        &exited(1, Some("Error: Error: a number is required")),
    );
    match class {
        Class::Differs(detail) => {
            assert!(detail.contains("unrecognized option"));
            assert!(detail.contains("a number is required"));
        }
        other => panic!("esperava difere, veio {other:?}"),
    }
}

#[test]
fn a_port_panic_is_a_defect_even_with_the_same_code() {
    let scenario = scenario(Oracle::Same);
    let mut port = exited(1, Some("Error: Error: unrecognized option: -x"));
    port.panic = Some("thread 'main' panicked: called `Option::unwrap()`".to_string());
    match classify(&scenario, &exited(1, None), &port) {
        Class::Defect(detail) => assert!(detail.contains("panico")),
        other => panic!("esperava defeito, veio {other:?}"),
    }
}

#[test]
fn a_signal_death_and_the_jar_shutdown_code_are_the_same_code() {
    let mut scenario = scenario(Oracle::Same);
    scenario.jar = Call::of(&["Spec.tla"]).signal(Signal::Int, Duration::from_secs(1));
    scenario.port = scenario.jar.clone();
    let jar = exited(130, None);
    let port = signalled(Signal::Int);
    assert_eq!(classify(&scenario, &jar, &port), Class::Same);
    assert_eq!(
        port.message(),
        "sem mensagem de erro; morto pelo sinal (o shell reporta 130)"
    );
    assert_eq!(jar.message(), port.message());
}

#[test]
fn the_success_phrase_on_one_side_only_is_a_difference() {
    let scenario = scenario(Oracle::Same);
    let class = classify(&scenario, &exited(0, None), &success(0));
    assert!(matches!(class, Class::Differs(_)), "{class:?}");
}

#[test]
fn the_marker_counts_have_to_match_and_be_nonzero() {
    let mut scenario = scenario(Oracle::Same);
    scenario.marker = Some("line");
    let mut jar = success(0);
    jar.lines = 2000;
    let mut port = success(0);
    port.lines = 1999;
    match classify(&scenario, &jar, &port) {
        Class::Differs(detail) => assert!(detail.contains("2000") && detail.contains("1999")),
        other => panic!("esperava difere, veio {other:?}"),
    }
    port.lines = 2000;
    assert_eq!(classify(&scenario, &jar, &port), Class::Same);
    port.lines = 0;
    jar.lines = 0;
    assert!(matches!(
        classify(&scenario, &jar, &port),
        Class::Differs(_)
    ));
}

#[test]
fn the_extension_promise_is_the_code_and_the_limit_message() {
    let scenario = with_expect(
        scenario(Oracle::Extension),
        &[4],
        &["the memory limit of 67108864 bytes was reached"],
    );
    let jar = exited(75, Some("Error: Java heap space"));
    let port = exited(4, Some("Error: tlc-rs stopped: the memory limit of 67108864 bytes was reached (96334678 bytes in use)."));
    assert_eq!(classify(&scenario, &jar, &port), Class::Extension);
}

#[test]
fn the_extension_that_lies_with_the_success_phrase_is_a_defect() {
    let scenario = with_expect(scenario(Oracle::Extension), &[4], &["the memory limit"]);
    let jar = exited(75, Some("Error: Java heap space"));
    let mut port = success(4);
    port.first = Some(
        "Error: tlc-rs stopped: the memory limit of 67108864 bytes was reached (1 bytes in use)."
            .to_string(),
    );
    match classify(&scenario, &jar, &port) {
        Class::Defect(detail) => assert!(detail.contains("frase de sucesso")),
        other => panic!("esperava defeito, veio {other:?}"),
    }
}

#[test]
fn the_extension_that_hangs_is_a_defect() {
    let scenario = with_expect(scenario(Oracle::Extension), &[4], &["the memory limit"]);
    let mut port = side(RunStatus::TimedOut, None);
    port.code = None;
    match classify(&scenario, &exited(75, None), &port) {
        Class::Defect(detail) => assert!(detail.contains("nao parou")),
        other => panic!("esperava defeito, veio {other:?}"),
    }
}

#[test]
fn the_wrong_extension_code_is_a_defect() {
    let scenario = with_expect(scenario(Oracle::Extension), &[4], &["the memory limit"]);
    let port = exited(
        1,
        Some("Error: tlc-rs stopped: the memory limit of 67108864 bytes was reached"),
    );
    match classify(&scenario, &exited(75, None), &port) {
        Class::Defect(detail) => assert!(detail.contains("exit:1")),
        other => panic!("esperava defeito, veio {other:?}"),
    }
}

#[test]
fn a_jar_that_hangs_on_a_full_disk_is_the_case_the_port_must_not_repeat() {
    let scenario = with_expect(
        scenario(Oracle::DiskFull),
        &[1, 4],
        &["No space left on device"],
    );
    let mut jar = side(RunStatus::TimedOut, None);
    jar.enospc = true;
    jar.code = None;
    let port = exited(
        4,
        Some(
            "Error: tlc-rs stopped: the history of this run was not saved: No space left on device",
        ),
    );
    assert_eq!(classify(&scenario, &jar, &port), Class::JarDoesNotExit);
    let stopped = exited(255, Some("Error: TLC threw an unexpected exception."));
    let mut stopped = stopped;
    stopped.enospc = true;
    assert_eq!(classify(&scenario, &stopped, &port), Class::Extension);
}

#[test]
fn a_disk_case_without_a_full_volume_measured_nothing() {
    let scenario = with_expect(
        scenario(Oracle::DiskFull),
        &[1, 4],
        &["No space left on device"],
    );
    let class = classify(
        &scenario,
        &exited(255, Some("Error: TLC threw an unexpected exception.")),
        &exited(4, Some("the time limit")),
    );
    match class {
        Class::Differs(detail) => assert!(detail.contains("nao estava cheio")),
        other => panic!("esperava difere, veio {other:?}"),
    }
}

#[test]
fn a_port_that_repeats_the_jar_hang_on_a_full_disk_is_a_defect() {
    let scenario = with_expect(
        scenario(Oracle::DiskFull),
        &[1, 4],
        &["No space left on device"],
    );
    let mut jar = side(RunStatus::TimedOut, None);
    jar.enospc = true;
    let mut port = side(RunStatus::TimedOut, None);
    port.enospc = true;
    match classify(&scenario, &jar, &port) {
        Class::Defect(detail) => assert!(detail.contains("repetiu o travamento")),
        other => panic!("esperava defeito, veio {other:?}"),
    }
}

#[test]
fn the_disk_error_is_visible_in_the_message_even_when_the_first_line_is_another() {
    let mut port = exited(255, Some("Error: TLC threw an unexpected exception."));
    port.enospc = true;
    assert!(port.message().contains("No space left on device"));
}

#[test]
fn the_report_counts_each_class_and_prints_the_metadir_difference() {
    let scenario = scenario(Oracle::Same);
    let mut jar = exited(0, None);
    let mut port = exited(0, None);
    jar.metadir_files = 4;
    port.metadir_files = 0;
    let report = LimitsReport {
        outcomes: vec![
            Outcome {
                scenario: scenario.clone(),
                class: Class::Same,
                jar,
                port,
            },
            Outcome {
                scenario: with_expect(scenario.clone(), &[4], &["the memory limit"]),
                class: Class::Extension,
                jar: exited(75, None),
                port: exited(4, Some("the memory limit")),
            },
            Outcome {
                scenario,
                class: Class::Skipped("sem hdiutil".to_string()),
                jar: exited(0, None),
                port: exited(0, None),
            },
        ],
    };
    assert_eq!(report.count(&Class::Same), 1);
    assert_eq!(report.count(&Class::Skipped(String::new())), 1);
    assert!(report.failures().is_empty());
    let text = report.describe();
    assert!(text.contains("metadir: jar 4 arquivo(s), port 0"), "{text}");
    assert!(
        text.contains("3 cenarios; 1 iguais, 1 port-limpo"),
        "{text}"
    );
}
