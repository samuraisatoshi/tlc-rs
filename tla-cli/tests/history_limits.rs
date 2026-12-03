//! O histórico de execuções (card CD-TLARS-020) diante dos limites e das execuções vivas: o limite de disco do card 019 (a primeira parada de disco em processo), a limpeza ao lado de uma execução viva e a parada rígida que fecha a execução no histórico.

use std::fs;
use std::process::Stdio;
use std::time::{Duration, Instant};

mod common;
use common::*;

#[test]
fn the_disk_limit_stops_a_run_whose_saved_output_passes_it_and_the_meta_still_goes_in() {
    let world = World::new("disk");
    let output = world.run(&[
        "--tlcrs-history",
        "--tlcrs-max-disk",
        "2KiB",
        "EndlessPrint.tla",
    ]);
    let shown = text(&output);
    assert_eq!(code(&output), 4, "{}", stderr(&output));
    assert!(
        shown.contains("Error: tlc-rs stopped: the disk limit of 2048 bytes was reached ("),
        "o fim da saída: {}",
        shown.lines().rev().take(5).collect::<Vec<_>>().join(" | ")
    );
    assert!(!shown.contains(SUCCESS));
    let runs = world.saved_runs();
    assert_eq!(
        runs.len(),
        1,
        "a execução parada fica completa no histórico"
    );
    let run = &runs[0];
    assert_eq!(field(run, "exit"), "4");
    assert_eq!(field(run, "outcome"), "stopped");
    assert_eq!(field(run, "limit"), "disk");
    assert_eq!(field(run, "history"), "truncated: disk limit");
    let kept = fs::read_to_string(run.join("stdout.txt")).unwrap();
    assert!(
        kept.contains("the disk limit of 2048 bytes was reached"),
        "a mensagem entra mesmo passando do limite"
    );
    assert!(
        kept.lines().last().unwrap().starts_with("Finished in "),
        "{kept}"
    );
    assert!(
        kept.len() < 4096,
        "o que foi gravado ficou perto do limite: {}",
        kept.len()
    );
}

#[test]
fn a_clean_beside_a_live_run_leaves_it_alone_and_the_finished_run_then_shows_as_stopped() {
    let world = World::new("live");
    let mut child = world
        .command(&[
            "--tlcrs-history",
            "--tlcrs-max-time",
            "8s",
            "InfiniteStates.tla",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("rodar o tlc-rs");
    let incoming = world.home.join("incoming");
    let deadline = Instant::now() + Duration::from_secs(20);
    let live = loop {
        let names = world.listing(&incoming);
        if let Some(lock) = names.iter().find(|n| n.ends_with(".lock")) {
            // Espera também a pasta, que só aparece depois da trava.
            if names.iter().any(|n| !n.ends_with(".lock")) {
                break lock.trim_end_matches(".lock").to_string();
            }
        }
        assert!(
            Instant::now() < deadline,
            "a execução não apareceu em incoming"
        );
        std::thread::sleep(Duration::from_millis(20));
    };
    let listed = world.run(&["--tlcrs-runs", "list"]);
    assert!(
        text(&listed).contains(&format!("-\t{live}\t")) && text(&listed).contains("\trunning\t"),
        "{}",
        text(&listed)
    );
    let swept = world.run(&["--tlcrs-runs", "clean", "--all"]);
    assert_eq!(code(&swept), 0, "{}", text(&swept));
    assert!(
        text(&swept).contains(&format!("skipped\trunning/{live}")),
        "{}",
        text(&swept)
    );
    let named = world.run(&["--tlcrs-runs", "clean", "--run", &live]);
    assert_eq!(code(&named), 1, "{}", text(&named));
    assert!(
        text(&named).contains("refused\trunning/"),
        "{}",
        text(&named)
    );
    assert!(
        incoming.join(&live).is_dir(),
        "a execução viva ficou intacta"
    );
    let status = child.wait().expect("esperar o tlc-rs");
    assert_eq!(status.code(), Some(4), "o limite de tempo parou a execução");
    let runs = world.saved_runs();
    assert_eq!(runs.len(), 1);
    assert_eq!(field(&runs[0], "outcome"), "stopped");
    assert_eq!(field(&runs[0], "limit"), "time");
    assert!(world.listing(&incoming).is_empty());
}

#[test]
fn the_hard_stop_closes_the_run_in_the_history_even_when_nobody_reads_the_output() {
    let world = World::new("hard");
    let started = Instant::now();
    let mut child = world
        .command(&[
            "--tlcrs-history",
            "--tlcrs-max-time",
            "2s",
            "EndlessPrint.tla",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("rodar o tlc-rs");
    let deadline = Duration::from_secs(2) + Duration::from_secs(10);
    let status = loop {
        if let Some(status) = child.try_wait().expect("esperar o tlc-rs") {
            break status;
        }
        if started.elapsed() > deadline {
            let _ = child.kill();
            panic!("o tlc-rs não saiu em {deadline:?}");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    assert_eq!(status.code(), Some(4));
    let runs = world.saved_runs();
    assert_eq!(runs.len(), 1, "a execução ficou completa no histórico");
    assert_eq!(field(&runs[0], "outcome"), "stopped");
    assert_eq!(field(&runs[0], "limit"), "time");
    let kept = fs::read_to_string(runs[0].join("stdout.txt")).unwrap();
    assert!(
        kept.contains("The search did not stop by itself within 3 seconds"),
        "{}",
        &kept[kept.len().saturating_sub(300)..]
    );
    assert!(world.listing(&world.home.join("incoming")).is_empty());
}
