//! Regressões dos achados do code review de 2026-11-17 (card CD-TLARS-009): alcançabilidade,
//! bits de estado dos sucessores, formas booleanas, tautologia e caminho de erro.

use tla_check::{check_spec, CheckRequest, CheckRun};

const TLC_LIVE_FORMULA_TAUTOLOGY: i32 = 2253;
const TLC_TEMPORAL_PROPERTY_VIOLATED: i32 = 2116;

fn run(name: &str) -> CheckRun {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    check_spec(CheckRequest {
        tla: dir.join(format!("{name}.tla")),
        cfg: dir.join(format!("{name}.cfg")),
    })
    .unwrap_or_else(|defect| panic!("{name}: {}", defect.0))
}

fn succeeded(run: &CheckRun) -> bool {
    run.output
        .iter()
        .any(|line| line.starts_with("Model checking completed."))
}

/// Só o nó inicial é alcançável: o ramo terminal do tableau não pode virar contraexemplo.
#[test]
fn a_terminal_tableau_node_out_of_reach_is_not_a_counterexample() {
    let run = run("LivenessUnreachable");
    assert_eq!(run.code, 0);
    assert!(succeeded(&run));
    assert_eq!(run.exit_status, 0);
}

/// O estado sucessor precisa dos bits de estado: sem eles a violação passa despercebida.
#[test]
fn the_successor_state_bits_are_evaluated() {
    let run = run("LivenessSuccessorBits");
    assert_eq!(run.code, TLC_TEMPORAL_PROPERTY_VIOLATED);
    assert!(!succeeded(&run));
}

/// `[]<>TRUE` e `<>[]TRUE` são verdadeiras: nenhuma delas pode virar defeito de implementação.
#[test]
fn boolean_temporals_are_evaluated_instead_of_panicking() {
    let holds = run("LivenessEventuallyTrue");
    let always = run("LivenessAlwaysTrue");
    assert_eq!(
        (holds.code, always.code),
        (0, 0),
        "códigos das temporais booleanas; eventual={:?} always={:?}",
        holds.output,
        always.output
    );
}
/// Duas ocorrências do mesmo nó sob bindings diferentes são duas checagens, não uma.
#[test]
fn different_bindings_of_the_same_node_are_distinct_checks() {
    let run = run("LivenessDistinctBindings");
    assert_eq!(run.code, TLC_TEMPORAL_PROPERTY_VIOLATED);
}
/// `AbstractChecker` avisa, antes dos ramos, que uma restrição de estado ou de ação com liveness é
/// perigosa (tlc2/tool/AbstractChecker.java:106, MP.java:827).
#[test]
fn a_state_constraint_warns_before_the_liveness_branches() {
    let run = run("LivenessConstraint");
    let warning = "Warning: Declaring state or action constraints during liveness checking is dangerous: Please read section 14.3.5 on page 247 of Specifying Systems (https://lamport.azurewebsites.net/tla/book.html) and optionally the discussion at https://discuss.tlapl.us/msg00994.html for more details.";
    let warning_at = run
        .output
        .iter()
        .position(|line| line == warning)
        .unwrap_or_else(|| panic!("sem o aviso das restrições: {:?}", run.output));
    let branches_at = run
        .output
        .iter()
        .position(|line| line.starts_with("Implied-temporal checking--"))
        .unwrap_or_else(|| panic!("sem a linha dos ramos: {:?}", run.output));
    assert!(warning_at < branches_at, "o aviso vem antes dos ramos");
    assert_eq!(run.code, 0);
}

/// O traço do contraexemplo e as três linhas que o jar emite em volta da checagem temporal.
#[test]
fn the_counterexample_trace_is_printed() {
    let run = run("LivenessFails");
    assert_eq!(run.code, TLC_TEMPORAL_PROPERTY_VIOLATED);
    let text = run.output.join("\n");
    assert!(
        text.contains("Temporal property Prop was violated."),
        "{text}"
    );
    assert!(text.contains("counter-example"), "{text}");
    assert!(text.contains("State 1: <Initial predicate>"), "{text}");
    assert!(text.contains("State 2: Stuttering"), "{text}");
    assert!(
        text.contains("Implied-temporal checking--satisfiability problem has 1 branches."),
        "{text}"
    );
    assert!(
        text.contains(
            "Checking temporal properties for the complete state space with 1 total distinct states at ("
        ),
        "{text}"
    );
    assert!(
        text.contains("Finished checking temporal properties in 00s at "),
        "{text}"
    );
    let position = |needle: &str| {
        run.output
            .iter()
            .position(|line| line.contains(needle))
            .unwrap_or_else(|| panic!("falta {needle}: {text}"))
    };
    let implied = position("Implied-temporal checking");
    let computing = position("Computing initial states");
    let checking = position("Checking temporal properties");
    let violated = position("Temporal property Prop was violated");
    let finished = position("Finished checking temporal properties");
    assert!(implied < computing, "{text}");
    assert!(computing < checking, "{text}");
    assert!(checking < violated, "{text}");
    assert!(violated < finished, "{text}");
}
/// `-lncheck`: os dois modos verificam o modelo e reportam a violação. Sem a opção vale o
/// `default` do jar, que inclui a checagem periódica.
#[test]
fn lncheck_default_and_final_both_check_temporals() {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let request = |lncheck| tla_check::ProcessRequest {
        tla: dir.join("LivenessFails.tla"),
        cfg: dir.join("LivenessFails.cfg"),
        cfg_display: "LivenessFails.cfg".to_string(),
        standard_modules: None,
        options: tla_check::ProcessOptions {
            lncheck,
            ..tla_check::ProcessOptions::default()
        },
    };
    assert_eq!(
        tla_check::process(&request(tla_check::LnCheck::Default)),
        tla_check::Outcome::Finished(TLC_TEMPORAL_PROPERTY_VIOLATED)
    );
    tla_msg::sink::take();
    assert_eq!(
        tla_check::process(&request(tla_check::LnCheck::Final)),
        tla_check::Outcome::Finished(TLC_TEMPORAL_PROPERTY_VIOLATED)
    );
    tla_msg::sink::take();
}
#[test]
fn fairness_changes_the_verdict_of_the_same_property() {
    let fair = run("LivenessFairness");
    let unfair = run("LivenessUnfair");
    assert_eq!(
        (fair.code, unfair.code),
        (0, TLC_TEMPORAL_PROPERTY_VIOLATED)
    );
    assert!(succeeded(&fair));
    assert!(!succeeded(&unfair));
}
/// A negação da propriedade é `FALSE`: o jar devolve 2253 antes de gerar estados.
#[test]
fn an_unsatisfiable_negation_is_the_tautology_error() {
    let run = run("LivenessTautology");
    assert_eq!(run.code, TLC_LIVE_FORMULA_TAUTOLOGY);
    assert!(!succeeded(&run));
}

/// O ciclo do contraexemplo é o do passeio guloso do jar (`dfsPostFix`), fechado pelo caminho mais
/// curto no espaço de estados (`bfsPostFix`): quatro estados e `Back to state 1`, não duas voltas
/// no ciclo de quatro estados. O jar (v1.7.4) imprime exatamente esta sequência.
#[test]
fn the_counterexample_cycle_is_the_jar_greedy_walk() {
    let run = run("LivenessWalk");
    assert_eq!(run.code, TLC_TEMPORAL_PROPERTY_VIOLATED);
    let states: Vec<&str> = run
        .output
        .iter()
        .map(String::as_str)
        .filter(|line| line.starts_with("State "))
        .collect();
    assert_eq!(
        states,
        vec![
            "State 1: <Initial predicate>",
            "State 2: <Next line 7, col 12 to line 7, col 39 of module LivenessWalk>",
            "State 3: <Next line 8, col 12 to line 8, col 43 of module LivenessWalk>",
            "State 4: <Next line 7, col 12 to line 7, col 39 of module LivenessWalk>",
        ],
        "{:?}",
        run.output
    );
    assert!(
        run.output.iter().any(|line| line
            == "Back to state 1: <Next line 8, col 12 to line 8, col 43 of module LivenessWalk>"),
        "{:?}",
        run.output
    );
}
