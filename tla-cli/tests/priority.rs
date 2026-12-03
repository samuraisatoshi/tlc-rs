//! A prioridade de segundo plano (card CD-TLARS-026) com o binário `tlc-rs` como processo: a opção e a variável não mudam a saída, o código de saída nem o hash do trabalho, e um valor inválido é erro de uso antes da busca.

mod common;
use common::*;

const FIXED: [&str; 4] = ["-fp", "0", "-seed", "1"];

fn with(args: &[&str], spec: &str, extra: &[&str]) -> Vec<String> {
    let mut line: Vec<String> = extra.iter().map(|s| s.to_string()).collect();
    line.extend(args.iter().map(|s| s.to_string()));
    line.push(spec.to_string());
    line
}

fn run_line(world: &World, line: &[String]) -> std::process::Output {
    let refs: Vec<&str> = line.iter().map(String::as_str).collect();
    world.run(&refs)
}

#[test]
fn the_option_changes_neither_the_output_nor_the_exit_code() {
    let world = World::new("priority-same");
    for (spec, config) in [
        ("Finite.tla", "Finite.cfg"),
        ("Violation.tla", "Violation.cfg"),
    ] {
        let mut base: Vec<&str> = FIXED.to_vec();
        base.extend(["-config", config]);
        let plain = run_line(&world, &with(&base, spec, &[]));
        let low = run_line(&world, &with(&base, spec, &["--tlcrs-priority", "low"]));
        let low_equals = run_line(&world, &with(&base, spec, &["--tlcrs-priority=low"]));
        let normal = run_line(&world, &with(&base, spec, &["--tlcrs-priority", "normal"]));
        let background = run_line(
            &world,
            &with(&base, spec, &["--tlcrs-priority", "background"]),
        );
        for other in [&low, &low_equals, &normal, &background] {
            assert_eq!(code(&plain), code(other), "{spec}: {}", stderr(other));
            assert_eq!(masked(&text(&plain)), masked(&text(other)), "{spec}");
            assert_eq!(stderr(&plain), stderr(other), "{spec}");
        }
    }
}

#[test]
fn the_variable_asks_for_the_same_and_the_option_is_worth_more() {
    let world = World::new("priority-variable");
    let plain = world.run(&["-fp", "0", "-seed", "1", "Finite.tla"]);
    let mut by_variable = world.command(&["-fp", "0", "-seed", "1", "Finite.tla"]);
    by_variable.env("TLCRS_PRIORITY", "low");
    let by_variable = by_variable.output().unwrap();
    assert_eq!(code(&by_variable), 0, "{}", stderr(&by_variable));
    assert_eq!(masked(&text(&plain)), masked(&text(&by_variable)));
    // A opção vale mais que a variável: uma variável inválida não atrapalha quando a linha dá a opção.
    let mut wins = world.command(&["--tlcrs-priority", "normal", "Finite.tla"]);
    wins.env("TLCRS_PRIORITY", "bogus");
    assert_eq!(code(&wins.output().unwrap()), 0);
    // Variável vazia é variável sem valor.
    let mut empty = world.command(&["Finite.tla"]);
    empty.env("TLCRS_PRIORITY", "");
    assert_eq!(code(&empty.output().unwrap()), 0);
}

#[test]
fn a_bad_value_is_an_error_of_use_before_the_search() {
    let world = World::new("priority-bad");
    let output = world.run(&["--tlcrs-priority", "high", "Finite.tla"]);
    assert_eq!(code(&output), 1, "{}", text(&output));
    assert!(
        text(&output)
            .contains("Error: --tlcrs-priority must be normal, low or background, not: high"),
        "{}",
        text(&output)
    );
    assert!(!text(&output).contains("Running breadth-first search"));
    let output = world.run(&["Finite.tla", "--tlcrs-priority"]);
    assert_eq!(code(&output), 1);
    assert!(text(&output).contains("--tlcrs-priority needs a value"));
    let mut by_variable = world.command(&["Finite.tla"]);
    by_variable.env("TLCRS_PRIORITY", "fast");
    let output = by_variable.output().unwrap();
    assert_eq!(code(&output), 1);
    assert!(text(&output)
        .contains("Error: TLCRS_PRIORITY must be normal, low or background, not: fast"));
}

#[test]
fn the_priority_does_not_enter_the_hash_of_the_job() {
    let world = World::new("priority-hash");
    world.run_checked(&[], "Finite.tla");
    world.run_checked(&["--tlcrs-priority", "low"], "Finite.tla");
    let rows = world.list_rows();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0][0], rows[1][0], "o mesmo trabalho, o mesmo hash");
}
