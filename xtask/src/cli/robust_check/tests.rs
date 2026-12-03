use std::fs;

use super::*;
use crate::infra::scratch_dir;

fn options(args: &[&str]) -> Options {
    Options::parse(args.iter().map(|arg| arg.to_string()), ROBUST_CHECK_FLAGS).expect("opções")
}

fn classes(id: &str, class: RobustClass) -> Vec<(String, RobustClass)> {
    vec![(id.to_string(), class)]
}

fn report(same: Vec<String>) -> RobustReport {
    RobustReport {
        total: same.len(),
        same,
        ..RobustReport::default()
    }
}

#[test]
fn baseline_out_writes_the_deadline_the_seed_and_the_status_of_every_case() {
    let dir = scratch_dir("robust-baseline-out");
    let path = dir.join("baseline.tsv");
    let options = options(&["--baseline-out", path.to_str().expect("utf8")]);
    write_or_compare_baseline(
        &options,
        &report(vec!["A#x".into()]),
        &classes("A#x", RobustClass::Same),
        20,
        "binario",
        "jar",
    )
    .expect("gravar");
    let text = fs::read_to_string(&path).expect("ler");
    assert!(text.starts_with("# timeout-secs 20\n# seed "), "{text}");
    assert!(text.contains("A#x\tsame\n"), "{text}");
}

#[test]
fn the_floor_refuses_a_case_that_was_same_and_became_difere() {
    let dir = scratch_dir("robust-baseline-regressao");
    let path = dir.join("baseline.tsv");
    fs::write(
        &path,
        "# timeout-secs 20\n# seed 1\nid\tstatus\nA#x\tsame\n",
    )
    .expect("piso");
    let options = options(&["--baseline", path.to_str().expect("utf8")]);
    let error = write_or_compare_baseline(
        &options,
        &report(vec![]),
        &classes("A#x", RobustClass::Differs("linha 1".into())),
        20,
        "binario",
        "jar",
    )
    .expect_err("regressão deveria falhar");
    assert!(error.to_string().contains("1 mutação"), "{error}");
}

#[test]
fn a_case_that_was_not_same_can_change_class_without_a_regression() {
    let dir = scratch_dir("robust-baseline-difere");
    let path = dir.join("baseline.tsv");
    fs::write(
        &path,
        "# timeout-secs 20\n# seed 1\nid\tstatus\nA#x\tdifere\nA#y\ttimeout\n",
    )
    .expect("piso");
    let options = options(&["--baseline", path.to_str().expect("utf8")]);
    let mut classes = classes("A#x", RobustClass::Same);
    classes.extend(classes_of("A#y", RobustClass::Same));
    write_or_compare_baseline(
        &options,
        &report(vec!["A#x".into()]),
        &classes,
        20,
        "binario",
        "jar",
    )
    .expect("difere não é piso");
}

fn classes_of(id: &str, class: RobustClass) -> Vec<(String, RobustClass)> {
    classes(id, class)
}

#[test]
fn a_missing_floor_is_a_warning_not_a_failure() {
    let dir = scratch_dir("robust-baseline-ausente");
    let options = options(&[
        "--baseline",
        dir.join("nao-existe.tsv").to_str().expect("utf8"),
    ]);
    write_or_compare_baseline(&options, &report(vec![]), &[], 20, "binario", "jar")
        .expect("sem piso");
}

/// O piso gravado com outro binário não serve de régua: a rodada avisa e não conta regressão
/// (CD-TLARS-072 — foi a causa das 8 linhas falsas do piso de `d51b757`).
#[test]
fn a_floor_recorded_with_another_binary_does_not_judge_the_round() {
    let dir = scratch_dir("robust-baseline-outro-binario");
    let path = dir.join("baseline.tsv");
    fs::write(
        &path,
        "# timeout-secs 20\n# seed 1\n# binary-sha256 antigo\n# jar-sha256 jar\nid\tstatus\nA#x\tsame\n",
    )
    .expect("piso");
    let options = options(&["--baseline", path.to_str().expect("utf8")]);
    write_or_compare_baseline(
        &options,
        &report(vec![]),
        &classes("A#x", RobustClass::Differs("linha 1".into())),
        20,
        "novo",
        "jar",
    )
    .expect("outro binário não é regressão");
}
