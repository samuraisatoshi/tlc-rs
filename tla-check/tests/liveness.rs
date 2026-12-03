//! A verificação de propriedades temporais pela ponte de liveness (card CD-TLARS-009).
//!
//! As fixtures vivem em `tests/fixtures` e são pequenas de propósito: a paridade completa do
//! corpus de liveness é o L3.6.

use std::path::PathBuf;

use tla_check::{check_spec, CheckRequest, CheckRun};

fn run(name: &str) -> CheckRun {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    check_spec(CheckRequest {
        tla: dir.join(format!("{name}.tla")),
        cfg: dir.join(format!("{name}.cfg")),
    })
    .unwrap_or_else(|defect| panic!("{name}: {}", defect.0))
}

#[test]
fn a_liveness_property_that_holds_completes_with_success() {
    let run = run("LivenessHolds");
    assert_eq!(run.exit_status, 0);
    assert!(
        run.output
            .iter()
            .any(|line| line.starts_with("Model checking completed.")),
        "sem a frase de sucesso: {:#?}",
        run.output
    );
}

/// Um `INSTANCE ... WITH` no `Spec` de uma propriedade temporal: `WF_vars` resolve a
/// variável mesmo quando o `WITH` a liga a uma expressão (CD-TLARS-050).
#[test]
fn an_instance_substitution_in_a_temporal_property_resolves_the_variable() {
    let run = run("LivenessInstanceSubst");
    assert_eq!(run.code, 0, "{:#?}", run.output);
    assert_eq!(run.exit_status, 0);
    assert!(
        run.output
            .iter()
            .any(|line| line.starts_with("Model checking completed.")),
        "sem a frase de sucesso: {:#?}",
        run.output
    );
}

/// O nó `(estado, tableau)` criado **depois** de o estado já estar `done` é preenchido pelo
/// overload privado do `TableauLiveChecker`, com as auto-arestas do tableau primeiro e os
/// sucessores na ordem de geração. Sem isso o DFS escolhe outro SCC e imprime `hr = 3/3/4` em vez
/// de `hr = 2/2/3` (CD-TLARS-050-T03).
#[test]
fn a_late_tableau_node_is_filled_in_generation_order_not_bucket_order() {
    let run = run("LivenessLateTableauOrder");
    assert_eq!(run.code, 2116, "{:#?}", run.output);
    let hours: Vec<&str> = run
        .output
        .iter()
        .map(|line| line.trim())
        .filter(|line| line.starts_with("/\\ hr = "))
        .collect();
    assert_eq!(
        hours,
        vec!["/\\ hr = 2", "/\\ hr = 2", "/\\ hr = 3"],
        "{:#?}",
        run.output
    );
}

#[test]
fn a_liveness_property_that_fails_ends_with_the_temporal_code() {
    let run = run("LivenessFails");
    assert_eq!(run.code, 2116);
    assert!(
        !run.output
            .iter()
            .any(|line| line.starts_with("Model checking completed.")),
        "a frase de sucesso não podia sair: {:#?}",
        run.output
    );
}
