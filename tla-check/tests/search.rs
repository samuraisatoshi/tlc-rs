//! A busca sobre as fixtures versionadas do `xtask` (`xtask/check-fixtures`), com o que o jar pinado
//! deu para cada uma (código de saída e as linhas que a paridade compara). A comparação completa,
//! por SHA-256 do resumo, é o teste `the_committed_search_fixtures_match_the_jar_manifest` do
//! `xtask`; estes testes seguram os comportamentos principais sem passar por ele.

use std::path::PathBuf;

use tla_check::{check_spec, CheckRequest, CheckRun};

fn run(name: &str) -> CheckRun {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../xtask/check-fixtures");
    check_spec(CheckRequest {
        tla: dir.join(format!("{name}.tla")),
        cfg: dir.join(format!("{name}.cfg")),
    })
    .unwrap_or_else(|defect| panic!("{name}: {}", defect.0))
}

fn has(run: &CheckRun, line: &str) -> bool {
    run.output.iter().any(|candidate| candidate == line)
}

#[test]
fn a_model_that_completes_reports_the_totals_and_the_depth() {
    let run = run("Diamond");
    assert_eq!(run.exit_status, 0);
    assert!(has(
        &run,
        "6 states generated, 4 distinct states found, 0 states left on queue."
    ));
    assert!(has(
        &run,
        "The depth of the complete state graph search is 3."
    ));
}

/// A busca com N threads (CD-TLARS-091) chega aos mesmos totais que a de um thread: a ordem dos
/// estados muda, o modelo não. A profundidade não entra porque é artefato de escalonamento.
#[test]
fn a_parallel_search_reaches_the_same_totals_as_one_thread() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../xtask/check-fixtures");
    let totals = |pool: usize| {
        let outcome = tla_check::process(&tla_check::ProcessRequest {
            tla: dir.join("Diamond.tla"),
            cfg: dir.join("Diamond.cfg"),
            cfg_display: "Diamond.cfg".to_string(),
            standard_modules: None,
            options: tla_check::ProcessOptions {
                pool,
                workers: pool,
                ..tla_check::ProcessOptions::default()
            },
        });
        assert_eq!(outcome, tla_check::Outcome::Finished(0), "pool {pool}");
        let output: Vec<String> = tla_msg::sink::take()
            .iter()
            .flat_map(|text| text.lines().map(str::to_string))
            .collect();
        output
            .into_iter()
            .find(|line| line.contains(" states generated, "))
            .expect("a linha dos totais")
    };
    let single = totals(1);
    for pool in [2, 4] {
        assert_eq!(totals(pool), single, "pool {pool}");
    }
    assert_eq!(
        single,
        "6 states generated, 4 distinct states found, 0 states left on queue."
    );
}

/// O `-dfid` repete a busca em profundidade para cada nível e conta o que o jar conta (o jar
/// pinado deu estas linhas para `Diamond` com `-dfid 10`).
#[test]
fn the_dfid_search_repeats_the_depth_first_search_for_each_level() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../xtask/check-fixtures");
    let outcome = tla_check::process(&tla_check::ProcessRequest {
        tla: dir.join("Diamond.tla"),
        cfg: dir.join("Diamond.cfg"),
        cfg_display: "Diamond.cfg".to_string(),
        standard_modules: None,
        options: tla_check::ProcessOptions {
            dfid: Some(10),
            ..tla_check::ProcessOptions::default()
        },
    });
    assert_eq!(outcome, tla_check::Outcome::Finished(0));
    let output: Vec<String> = tla_msg::sink::take()
        .iter()
        .flat_map(|text| text.lines().map(str::to_string))
        .collect();
    for line in [
        "Finished computing initial states: 1 states generated, with 1 of them distinct.",
        "Starting level 2: 1 states generated, 1 distinct states found.",
        "Starting level 3: 3 states generated, 3 distinct states found.",
        "Starting level 4: 7 states generated, 4 distinct states found.",
        "  calculated (optimistic):  val = 1.7E-18",
        "  based on the actual fingerprints:  val = 7.9E-10",
        "12 states generated, 4 distinct states found.",
    ] {
        assert!(output.iter().any(|candidate| candidate == line), "{line}");
    }
    assert!(!output
        .iter()
        .any(|line| line.starts_with("The depth of the complete state graph search")));
}

#[test]
fn a_deadlock_stops_with_the_trace_up_to_the_last_state() {
    let run = run("Deadlock");
    assert_eq!(run.exit_status, 11);
    assert!(has(&run, "Error: Deadlock reached."));
    assert!(has(
        &run,
        "State 4: <Next line 5, col 9 to line 5, col 27 of module Deadlock>"
    ));
    assert!(has(
        &run,
        "4 states generated, 4 distinct states found, 0 states left on queue."
    ));
}

#[test]
fn turning_deadlock_checking_off_in_the_cfg_lets_the_search_finish() {
    let run = run("DeadlockOff");
    assert_eq!(run.exit_status, 0);
    assert!(has(
        &run,
        "4 states generated, 4 distinct states found, 0 states left on queue."
    ));
}

#[test]
fn an_invariant_violated_by_the_initial_state_stops_before_the_search() {
    let run = run("InvariantInit");
    assert_eq!(run.exit_status, 12);
    assert!(has(
        &run,
        "Error: Invariant Inv is violated by the initial state:"
    ));
    assert!(!run
        .output
        .iter()
        .any(|line| line.contains("states generated, ")));
}

#[test]
fn symmetry_folds_the_states_that_differ_only_by_a_permutation() {
    let run = run("Symmetry");
    assert_eq!(run.exit_status, 0);
    assert!(has(
        &run,
        "15 states generated, 2 distinct states found, 0 states left on queue."
    ));
}

/// `ModelChecker.printSummary` lê `theStateQueue.size()` depois de `doNextSetErr` ter chamado
/// `theStateQueue.finishAll()`: com N workers, os outros N-1 já tiraram um estado cada da fila no
/// instante em que um deles acha o erro. Medido no jar pinado (fixture `WorkersQueue`, que espelha
/// o `AssignmentInit` do corpus): 3, 2 e 0 estados na fila para 1, 2 e 4 workers (CD-TLARS-064).
#[test]
fn more_than_one_worker_reports_the_states_the_others_already_took_from_the_queue() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for (workers, queue) in [(1_u32, 3_u32), (2, 2), (4, 0)] {
        let outcome = tla_check::process(&tla_check::ProcessRequest {
            tla: dir.join("WorkersQueue.tla"),
            cfg: dir.join("WorkersQueue.cfg"),
            cfg_display: "WorkersQueue.cfg".to_string(),
            standard_modules: None,
            options: tla_check::ProcessOptions {
                workers: workers as usize,
                ..tla_check::ProcessOptions::default()
            },
        });
        assert_eq!(
            outcome,
            tla_check::Outcome::Finished(tla_msg::ec::TLC_DEADLOCK_REACHED),
            "{workers} workers"
        );
        let output: Vec<String> = tla_msg::sink::take()
            .iter()
            .flat_map(|text| text.lines().map(str::to_string))
            .collect();
        let line =
            format!("6 states generated, 5 distinct states found, {queue} states left on queue.");
        assert!(
            output.iter().any(|candidate| candidate == &line),
            "{workers} workers: faltou {line:?} em {output:#?}"
        );
    }
}

#[test]
fn tlcset_exit_stops_the_search_and_tlcget_sees_the_totals() {
    let run = run("TlcGetCounts");
    assert_eq!(run.exit_status, 0);
    assert!(has(
        &run,
        "7 states generated, 7 distinct states found, 1 states left on queue."
    ));
}

#[test]
fn an_evaluation_error_in_the_next_state_relation_ends_with_the_generic_error_status() {
    let run = run("DivisionInNext");
    assert_eq!(run.exit_status, 255);
    assert!(has(&run, "Error: The second argument of \\div is 0."));
}

#[test]
fn an_evaluation_error_in_the_initial_states_prints_the_nested_expression_stack() {
    let run = run("DivisionInInit");
    assert_eq!(run.exit_status, 75);
    assert!(run.output.iter().any(
        |line| line.starts_with("Error: The error occurred when TLC was evaluating the nested")
    ));
}
