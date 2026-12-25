use std::fs;
use std::process::Stdio;
use std::time::{Duration, Instant};

mod common;
use common::*;

#[test]
fn llm_stdout_mode_emits_compact_5w2h_for_valid_and_violated_models() {
    let world = World::new("llm-stdout");
    let valid = world.run(&["--tlcrs-llm", "-fp", "0", "-seed", "1", "Finite.tla"]);
    assert_eq!(code(&valid), 0, "{}", stderr(&valid));
    let out = text(&valid);
    assert!(
        out.starts_with("WHAT\tVALID_EXHAUSTIVE\texit=0\tproof=yes\t"),
        "{out}"
    );
    assert!(out.contains("\nHOW_MUCH\tgen="), "{out}");
    assert!(!out.contains("TLC2 Version 2026.12.24.010009"), "{out}");

    let viol = world.run(&[
        "--tlcrs-llm",
        "-fp",
        "0",
        "-seed",
        "1",
        "-config",
        "Violation.cfg",
        "Violation.tla",
    ]);
    assert_eq!(code(&viol), 12, "{}", stderr(&viol));
    let vout = text(&viol);
    assert!(
        vout.starts_with("WHAT\tINVARIANT_VIOLATED\texit=12\tproof=no\t"),
        "{vout}"
    );
    assert!(
        vout.contains("# STEP_DELTA\tstep\taction\tspan\tchanges\n"),
        "{vout}"
    );
    assert!(vout.contains("HOW\tInspect "), "{vout}");
}

#[test]
fn sideband_llm_file_and_html_report_preserve_standard_tlc_stdout() {
    let world = World::new("llm-sideband");
    let llm_file = world.root.join("report.tsv");
    let html_file = world.root.join("report.html");
    let llm_arg = format!("--tlcrs-llm={}", llm_file.display());
    let output = world.run(&[
        &llm_arg,
        "--tlcrs-report-html",
        &html_file.display().to_string(),
        "-fp",
        "0",
        "-seed",
        "1",
        "-config",
        "Violation.cfg",
        "Violation.tla",
    ]);
    assert_eq!(code(&output), 12);
    assert!(text(&output).contains("TLC2 Version 2026.12.24.010009"));
    let tsv = fs::read_to_string(&llm_file).unwrap();
    assert!(tsv.contains("WHAT\tINVARIANT_VIOLATED\texit=12\tproof=no\t"));
    let html = fs::read_to_string(&html_file).unwrap();
    assert!(html.contains("EXHAUSTIVE PROOF: NO"));
    assert!(html.contains("What to Adjust (Developer Guide)"));
    assert!(html.contains("Counterexample Delta Timeline"));
}

#[test]
fn explain_adapts_output_between_junior_developer_coach_and_llm_ste100() {
    let world = World::new("explain-personas");
    let human = world.run(&[
        "--tlcrs-explain=human",
        "-fp",
        "0",
        "-seed",
        "1",
        "-config",
        "Violation.cfg",
        "Violation.tla",
    ]);
    assert_eq!(code(&human), 12);
    let hout = text(&human);
    assert!(hout.contains("=== tlc-rs Developer Coach"), "{hout}");
    assert!(hout.contains("2. WHAT TO ADJUST"), "{hout}");
    assert!(hout.contains("4. EXACT .tla CODE TO INSPECT"), "{hout}");

    let agent = world.run(&[
        "--tlcrs-explain=llm",
        "-fp",
        "0",
        "-seed",
        "1",
        "-config",
        "Violation.cfg",
        "Violation.tla",
    ]);
    assert_eq!(code(&agent), 12);
    let aout = text(&agent);
    assert!(
        aout.starts_with("WHAT\tINVARIANT_VIOLATED\texit=12\tproof=no\t"),
        "{aout}"
    );

    let auto_agent = world
        .command(&[
            "--tlcrs-explain=auto",
            "-fp",
            "0",
            "-seed",
            "1",
            "-config",
            "Violation.cfg",
            "Violation.tla",
        ])
        .env("ANTIGRAVITY_AGENT", "1")
        .output()
        .expect("run auto agent");
    assert_eq!(code(&auto_agent), 12);
    assert!(
        text(&auto_agent).starts_with("WHAT\tINVARIANT_VIOLATED\texit=12\tproof=no\t"),
        "{}",
        text(&auto_agent)
    );
}

#[test]
fn live_query_watch_and_pause_save_checkpoint_and_allow_recovery() {
    let world = World::new("live-pause");
    let mut child = world
        .command(&[
            "--tlcrs-history",
            "-workers",
            "4",
            "-workers-min",
            "4",
            "-workers-max",
            "4",
            "--tlcrs-max-time",
            "30s",
            "-fp",
            "0",
            "-seed",
            "1",
            "InfiniteStates.tla",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn tlc-rs");

    let incoming = world.home.join("incoming");
    let deadline = Instant::now() + Duration::from_secs(15);
    let run_id = loop {
        let names = world.listing(&incoming);
        if let Some(dir_name) = names.iter().find(|n| !n.ends_with(".lock")) {
            if incoming.join(dir_name).join("live.tsv").exists() {
                break dir_name.clone();
            }
        }
        assert!(Instant::now() < deadline, "live.tsv did not appear");
        std::thread::sleep(Duration::from_millis(40));
    };

    let queried = world.run(&["--tlcrs-runs", "query", &run_id]);
    assert_eq!(code(&queried), 0, "{}", text(&queried));
    assert!(
        text(&queried).contains("WHAT\tRUNNING_"),
        "{}",
        text(&queried)
    );
    assert!(
        text(&queried).contains("HOW\tDECISION="),
        "{}",
        text(&queried)
    );

    let watched = world.run(&["--tlcrs-runs", "watch", &run_id, "--once"]);
    assert_eq!(code(&watched), 0, "{}", text(&watched));
    assert!(
        text(&watched).contains("tlc-rs LIVE MONITOR"),
        "{}",
        text(&watched)
    );

    let paused = world.run(&["--tlcrs-runs", "pause", &run_id]);
    assert_eq!(code(&paused), 0, "{}", text(&paused));
    assert!(
        text(&paused).contains("WHAT\tPAUSE_REQUESTED\t"),
        "{}",
        text(&paused)
    );

    let status = child.wait().expect("wait paused child");
    assert_eq!(status.code(), Some(4));

    let rows = world.list_rows();
    assert_eq!(rows.len(), 1);
    let hash = &rows[0][0];
    let summary = world.run(&["--tlcrs-runs", "summary", hash]);
    assert_eq!(code(&summary), 0, "{}", text(&summary));
    let sum_text = text(&summary);
    assert!(
        sum_text.starts_with("WHAT\tPAUSED_CHECKPOINT\texit=4\tproof=no\t"),
        "{sum_text}"
    );
    assert!(
        sum_text.contains("Resume with: tlc-rs -fp 0 -seed 1 -recover "),
        "{sum_text}"
    );

    let runs = world.saved_runs();
    let chkpt = runs[0].join("checkpoint");
    assert!(chkpt.join("vars.chkpt").is_file());
    let recovered = world.run(&[
        "-workers",
        "1",
        "-fp",
        "0",
        "-seed",
        "1",
        "--tlcrs-max-time",
        "1s",
        "-recover",
        &chkpt.display().to_string(),
        "InfiniteStates.tla",
    ]);
    assert_eq!(code(&recovered), 4, "{}", stderr(&recovered));
    assert!(
        text(&recovered).contains("Recovery completed."),
        "{} {}",
        text(&recovered),
        stderr(&recovered)
    );
}

#[test]
fn verdict_soundness_handles_chatty_output_early_tlcset_exit_io_errors_and_atomic_tmp() {
    let world = World::new("verdict-soundness");
    fs::write(
        world.work.join("Chatty.tla"),
        "---- MODULE Chatty ----\nEXTENDS Naturals, TLC\nVARIABLE x\nInit == x = 0\nNext == x < 4200 /\\ PrintT(x) /\\ x' = x + 1\n====\n",
    )
    .unwrap();
    fs::write(world.work.join("Chatty.cfg"), "INIT Init\nNEXT Next\n").unwrap();
    let precious = world.root.join("report.tmp");
    fs::write(&precious, "DO_NOT_CLOBBER").unwrap();
    let out_tsv = world.root.join("report.tsv");
    let chatty = world.run(&[
        "--tlcrs-llm",
        &out_tsv.display().to_string(),
        "-deadlock",
        "-fp",
        "0",
        "-seed",
        "1",
        "Chatty.tla",
    ]);
    assert_eq!(code(&chatty), 0, "{}", stderr(&chatty));
    assert_eq!(fs::read_to_string(&precious).unwrap(), "DO_NOT_CLOBBER");
    let tsv = fs::read_to_string(&out_tsv).unwrap();
    assert!(
        tsv.starts_with("WHAT\tVALID_EXHAUSTIVE\texit=0\tproof=yes\t"),
        "{tsv}"
    );

    fs::write(
        world.work.join("EarlyExit.tla"),
        "---- MODULE EarlyExit ----\nEXTENDS Naturals, TLC\nVARIABLE x\nInit == x = 0\nNext == x = 0 /\\ TLCSet(\"exit\", TRUE) /\\ x' = 1\n====\n",
    )
    .unwrap();
    fs::write(world.work.join("EarlyExit.cfg"), "INIT Init\nNEXT Next\n").unwrap();
    let early = world.run(&["--tlcrs-llm", "-fp", "0", "-seed", "1", "EarlyExit.tla"]);
    assert_eq!(code(&early), 0);
    assert!(
        text(&early).starts_with("WHAT\tEARLY_EXIT_INCOMPLETE\texit=0\tproof=no\t"),
        "{}",
        text(&early)
    );

    let bad_io = world.run(&[
        "--tlcrs-llm",
        "-metadir",
        "/dev/null/impossible",
        "Finite.tla",
    ]);
    assert_eq!(code(&bad_io), 1);
    assert!(
        text(&bad_io).starts_with("WHAT\tUSAGE_OR_IO_ERROR\texit=1\tproof=no\t"),
        "{}",
        text(&bad_io)
    );
}
