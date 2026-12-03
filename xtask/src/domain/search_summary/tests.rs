use super::*;

const SPEC_DIR: &str = "/work/sandbox/Continue/attempt-1";

fn exited(code: i32) -> RunStatus {
    RunStatus::Exited(code)
}

/// Saída real do jar pinado sobre `Continue` (invariante violada, com traço).
const INVARIANT_VIOLATION: &str = "\
TLC2 Version 2.19 of 08 August 2024 (rev: 5a47802)
Running breadth-first search Model-Checking with fp 0 and seed 1 with 1 worker on 12 cores with 7282MB heap and 64MB offheap memory [pid: 1] (Mac OS X, MSBDiskFPSet, DiskStateQueue).
Parsing file /work/sandbox/Continue/attempt-1/Continue.tla
Semantic processing of module Continue
Starting... (2026-10-25 10:36:50)
Computing initial states...
Finished computing initial states: 1 distinct state generated at 2026-10-25 10:36:50.
Error: Invariant Inv1 is violated.
Error: The behavior up to this point is:
State 1: <Initial predicate>
/\\ x = 1
/\\ y = 1

State 2: <Next line 8, col 9 to line 11, col 28 of module Continue>
/\\ x = 2
/\\ y = 2

3 states generated, 2 distinct states found, 1 states left on queue.
The depth of the complete state graph search is 2.
Finished in 00s at (2026-10-25 10:36:50)
";

#[test]
fn an_invariant_violation_gives_counts_message_and_trace() {
    let summary = summarize(&exited(12), INVARIANT_VIOLATION, SPEC_DIR);
    assert_eq!(summary.initial, Some((1, 1)));
    assert_eq!(
        summary.stats,
        Some(SearchStats {
            generated: 3,
            distinct: 2,
            queue: 1
        })
    );
    assert_eq!(summary.depth, Some(2));
    assert_eq!(summary.message, ["Invariant Inv1 is violated."]);
    assert_eq!(summary.trace.len(), 2);
    assert_eq!(summary.trace[0].header, "<Initial predicate>");
    assert_eq!(summary.trace[1].lines, ["/\\ x = 2", "/\\ y = 2"]);
    assert!(!summary.temporal_checked);
    assert_eq!(
        summary.render(),
        "status exit:12\ninitial 1 1\nstats 3 2 1\ndepth 2\nmessage Invariant Inv1 is violated.\n\
         state 1 <Initial predicate>\n  /\\ x = 1\n  /\\ y = 1\n\
         state 2 <Next line 8, col 9 to line 11, col 28 of module Continue>\n  /\\ x = 2\n  /\\ y = 2\nend\n"
    );
}

/// Erro de avaliação com a pilha de expressões aninhadas, que fica fora do resumo.
const ASSERT_WITH_NESTED_STACK: &str = "\
Starting... (2026-10-25 10:36:06)
Computing initial states...
Finished computing initial states: 1 distinct state generated at 2026-10-25 10:36:06.
Error: The first argument of Assert evaluated to FALSE; the second argument was:
\"Fails after initial state\"
Error: The behavior up to this point is:
State 1: <Initial predicate>
x = 0

State 2: <Action line 6, col 21 to line 6, col 66 of module AssertExpressionStack>
x = 1

Error: The error occurred when TLC was evaluating the nested
expressions at the following positions:
0. Line 6, column 21 to line 6, column 66 in AssertExpressionStack
1. Line 6, column 21 to line 6, column 24 in AssertExpressionStack


2 states generated, 2 distinct states found, 0 states left on queue.
Finished in 00s at (2026-10-25 10:36:06)
";

#[test]
fn the_nested_expression_stack_is_left_out_and_a_missing_depth_stays_missing() {
    let summary = summarize(&exited(14), ASSERT_WITH_NESTED_STACK, SPEC_DIR);
    assert_eq!(summary.depth, None);
    assert_eq!(
        summary.message,
        [
            "The first argument of Assert evaluated to FALSE; the second argument was:",
            "\"Fails after initial state\""
        ]
    );
    assert_eq!(summary.trace.len(), 2);
    assert!(!summary.render().contains("nested"));
    assert!(!summary.render().contains("depth"));
    assert_eq!(summary.stats.map(|s| s.generated), Some(2));
}

#[test]
fn an_error_in_the_initial_state_keeps_the_state_text_of_the_message() {
    let out = "\
Computing initial states...
Computed 2 initial states...
Error: Invariant NotNine is violated by the initial state:
x = 9

Finished in 00s at (2026-10-25 10:37:00)
";
    let summary = summarize(&exited(12), out, SPEC_DIR);
    assert_eq!(
        summary.message,
        [
            "Invariant NotNine is violated by the initial state:",
            "x = 9"
        ]
    );
    assert!(summary.trace.is_empty() && summary.stats.is_none() && summary.initial.is_none());
}

#[test]
fn the_two_forms_of_the_initial_states_line_are_read() {
    let one = summarize(
        &exited(0),
        "Finished computing initial states: 5 distinct states generated at 2026-10-25 10:36:07.\n",
        "",
    );
    assert_eq!(one.initial, Some((5, 5)));
    let two = summarize(
        &exited(0),
        "Finished computing initial states: 6 states generated, with 4 of them distinct at 2026-10-25 10:36:07.\n",
        "",
    );
    assert_eq!(two.initial, Some((6, 4)));
}

#[test]
fn user_output_progress_and_temporal_lines_do_not_enter_the_summary() {
    let out = "\
\"Test 1 OK\"  TRUE
Progress(3) at 2026-10-25 10:38:47: 8.447.819 states generated (8.447.819 s/min), 8.447.759 distinct states found (8.447.759 ds/min), 999 states left on queue.
Checking temporal properties for the complete state space with 12 total distinct states at (2026-10-25 10:38:48)
Finished checking temporal properties in 00s at 2026-10-25 10:38:48
Model checking completed. No error has been found.
  Estimates of the probability that TLC did not check all reachable states
  because two distinct states had the same fingerprint:
  calculated (optimistic):  val = 1.4E-17
12 states generated, 12 distinct states found, 0 states left on queue.
The depth of the complete state graph search is 4.
The average outdegree of the complete state graph is 1 (minimum is 0, the maximum 2 and the 95th percentile is 2).
Finished in 00s at (2026-10-25 10:38:48)
";
    let summary = summarize(&exited(0), out, "");
    assert!(summary.temporal_checked);
    assert!(summary.message.is_empty() && summary.trace.is_empty());
    assert_eq!(
        summary.render(),
        "status exit:0\nstats 12 12 0\ndepth 4\nend\n"
    );
}

#[test]
fn the_sandbox_path_is_masked_and_only_the_first_error_block_is_the_message() {
    let out = "\
Error: Evaluating assumption line 16, col 8 to line 16, col 46 of module Github179a failed.
Attempted to apply the operator overridden by the Java method
Error: A second block
with a continuation line

Error: Reading /work/sandbox/Continue/attempt-1/A.cfg failed.
";
    let summary = summarize(&exited(10), out, SPEC_DIR);
    assert_eq!(summary.message.len(), 2);
    assert!(summary.message[1].starts_with("Attempted to apply"));
    let masked = summarize(
        &exited(151),
        "Error: see <x> /work/sandbox/Continue/attempt-1/A.cfg\n",
        SPEC_DIR,
    );
    assert_eq!(masked.message, ["see <x> <SPECDIR>/A.cfg"]);
}

#[test]
fn a_timeout_has_its_own_status_and_no_facts() {
    let summary = summarize(
        &RunStatus::TimedOut,
        "Starting... (2026-10-25 10:38:44)\n",
        "",
    );
    assert_eq!(summary.render(), "status timeout\nend\n");
}

#[test]
fn a_line_that_looks_like_a_state_header_but_is_not_numbered_is_state_text() {
    let out = "\
Error: The behavior up to this point is:
State 1: <Initial predicate>
State of affairs: fine

";
    let summary = summarize(&exited(12), out, "");
    assert_eq!(summary.trace.len(), 1);
    assert_eq!(summary.trace[0].lines, ["State of affairs: fine"]);
}
