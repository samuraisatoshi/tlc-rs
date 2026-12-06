use super::*;
use crate::history::meta::Meta;
use crate::history::runs::checked_size;
use crate::history::testing::Sandbox;

const HASH_A: &str = "aaaa1111aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const HASH_B: &str = "aaaa2222bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const HASH_C: &str = "cccc3333cccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
/// 2026-10-26 06:00:00 UTC.
const NOW: i64 = 1_792_994_400;

fn words(line: &str) -> Vec<String> {
    line.split_whitespace().map(String::from).collect()
}

fn parsed(line: &str) -> Parsed {
    parse(&words(line)).unwrap_or_else(|e| panic!("{line}: {e}"))
}

fn refused(line: &str) -> String {
    parse(&words(line)).expect_err(line)
}

fn saved(sandbox: &Sandbox, hash: &str, id: &str, exit: &str, spec: &str) {
    let dir = sandbox.saved(hash, id, 10);
    let mut meta = Meta::new();
    meta.set("hash", hash);
    meta.set("run", id);
    meta.set("started", "2026-10-26 04:00:00");
    meta.set("exit", exit);
    meta.set("outcome", "verdict");
    meta.set("duration_ms", "1500");
    meta.set("bytes", "10");
    meta.set("spec", spec);
    std::fs::write(dir.join("meta.tsv"), meta.render()).unwrap();
    std::fs::write(dir.join("stderr.txt"), "err line\n").unwrap();
}

fn run(sandbox: &Sandbox, line: &str) -> Result<Report, String> {
    let command = parsed(line).command;
    execute(&sandbox.home, &command, NOW)
}

#[test]
fn the_three_commands_and_their_options_are_read() {
    assert_eq!(
        parsed("list"),
        Parsed {
            command: Command::List {
                hash: None,
                limit: 50
            },
            home: None
        }
    );
    assert_eq!(
        parsed("list aaaa --limit 7 --tlcrs-home /h").command,
        Command::List {
            hash: Some("aaaa".into()),
            limit: 7
        }
    );
    assert_eq!(parsed("list --tlcrs-home /h").home.as_deref(), Some("/h"));
    assert_eq!(
        parsed("show aaaa").command,
        Command::Show {
            hash: "aaaa".into(),
            run: None,
            stream: None
        }
    );
    assert_eq!(
        parsed("show aaaa 20261026T040000Z-1 --stderr").command,
        Command::Show {
            hash: "aaaa".into(),
            run: Some("20261026T040000Z-1".into()),
            stream: Some(Stream::Stderr)
        }
    );
    assert_eq!(
        parsed("clean --hash aaaa --dry-run").command,
        Command::Clean {
            selector: Selector::Hash("aaaa".into()),
            dry_run: true
        }
    );
    assert_eq!(
        parsed("clean --older-than 2h").command,
        Command::Clean {
            selector: Selector::OlderThan(7200),
            dry_run: false
        }
    );
    assert_eq!(
        parsed("clean --all").command,
        Command::Clean {
            selector: Selector::All,
            dry_run: false
        }
    );
    assert_eq!(
        parsed("clean --run 20261026T040000Z-1").command,
        Command::Clean {
            selector: Selector::Run("20261026T040000Z-1".into()),
            dry_run: false
        }
    );
}

#[test]
fn what_is_missing_or_wrong_is_an_error_of_use_in_the_format_of_the_jar() {
    for (line, part) in [
        (
            "",
            "expect list, show, summary, query, stop, pause, watch or clean",
        ),
        ("frobnicate", "unknown command frobnicate"),
        (
            "list --bogus",
            "unrecognized option for --tlcrs-runs list: --bogus",
        ),
        ("list a b", "at most one hash"),
        ("list --limit 0", "required for --limit. But encountered 0"),
        ("list --limit x", "But encountered x"),
        ("list --limit", "expect a value for the --limit option."),
        (
            "list --tlcrs-home",
            "expect a folder for the --tlcrs-home option.",
        ),
        (
            "list --dry-run",
            "--dry-run does not apply to --tlcrs-runs list",
        ),
        ("show", "takes a hash"),
        ("show a b c", "takes a hash"),
        ("show aaaa --stdout --stderr", "cannot be asked together"),
        (
            "show aaaa --all",
            "--all does not apply to --tlcrs-runs show",
        ),
        (
            "clean",
            "exactly one of --hash, --run, --older-than or --all",
        ),
        ("clean --all --hash aaaa", "exactly one"),
        ("clean aaaa", "takes no bare argument"),
        (
            "clean --older-than soon",
            "required for --older-than. But encountered soon",
        ),
        (
            "clean --limit 3 --all",
            "--limit does not apply to --tlcrs-runs clean",
        ),
    ] {
        let error = refused(line);
        assert!(error.starts_with("Error: "), "{line}: {error}");
        assert!(error.contains(part), "{line}: {error}");
    }
}

#[test]
fn list_shows_the_newest_first_with_running_and_incomplete_runs_on_top() {
    let sandbox = Sandbox::new("cmd-list");
    saved(&sandbox, HASH_A, "20261026T010000Z-1", "0", "Ok");
    saved(&sandbox, HASH_B, "20261026T020000Z-2", "12", "Bad");
    let _held = sandbox.incoming("20261026T050000Z-3", true);
    sandbox.incoming("20261026T030000Z-4", false);
    let report = run(&sandbox, "list").unwrap();
    assert!(report.complete);
    assert_eq!(report.lines[0], LIST_HEADER);
    assert_eq!(
        report.lines[1],
        "-\t20261026T050000Z-3\t2026-10-26 05:00:00\t-\trunning\t-\t-\t-"
    );
    assert_eq!(
        report.lines[2],
        "-\t20261026T030000Z-4\t2026-10-26 03:00:00\t-\tincomplete\t-\t-\t-"
    );
    assert_eq!(
        report.lines[3],
        "aaaa2222bbbb\t20261026T020000Z-2\t2026-10-26 04:00:00\t12\tverdict\t1500\t10\tBad"
    );
    assert_eq!(
        report.lines[4],
        "aaaa1111aaaa\t20261026T010000Z-1\t2026-10-26 04:00:00\t0\tverdict\t1500\t10\tOk"
    );
    assert_eq!(report.lines.len(), 5);
}

#[test]
fn list_of_a_hash_shows_only_its_runs_and_the_limit_says_how_many_were_left_out() {
    let sandbox = Sandbox::new("cmd-list-hash");
    for n in 1..=4 {
        saved(
            &sandbox,
            HASH_A,
            &format!("20261026T0{n}0000Z-{n}"),
            "0",
            "Ok",
        );
    }
    saved(&sandbox, HASH_C, "20261026T050000Z-9", "0", "Other");
    let report = run(&sandbox, "list aaaa1 --limit 2").unwrap();
    let rows: Vec<&String> = report
        .lines
        .iter()
        .filter(|l| !l.starts_with('#'))
        .collect();
    assert_eq!(
        rows.len(),
        3,
        "cabeçalho e duas execuções: {:?}",
        report.lines
    );
    assert!(rows[1].contains("20261026T040000Z-4") && rows[2].contains("20261026T030000Z-3"));
    assert_eq!(
        report.lines.last().unwrap(),
        "# 2 more runs not shown; use --limit to see them"
    );
    assert!(!report.lines.iter().any(|l| l.contains("Other")));
}

#[test]
fn a_hash_prefix_must_be_long_enough_known_and_unique() {
    let sandbox = Sandbox::new("cmd-prefix");
    saved(&sandbox, HASH_A, "20261026T010000Z-1", "0", "Ok");
    saved(&sandbox, HASH_B, "20261026T020000Z-2", "0", "Ok");
    for (line, part) in [
        ("list aaa", "at least 4"),
        ("list AAAA1", "lowercase hexadecimal"),
        ("list zzzz", "lowercase hexadecimal"),
        ("list ffff", "no saved run has a hash that starts with ffff"),
        (
            "list aaaa",
            "ambiguous; it matches: aaaa1111aaaa, aaaa2222bbbb",
        ),
    ] {
        let error = run(&sandbox, line).expect_err(line);
        assert!(
            error.starts_with("Error: ") && error.contains(part),
            "{line}: {error}"
        );
    }
    assert!(run(&sandbox, "list aaaa1").is_ok());
    assert!(
        run(&sandbox, &format!("list {HASH_B}")).is_ok(),
        "o hash inteiro vale"
    );
}

#[test]
fn show_prints_the_meta_of_the_latest_run_or_of_a_named_one_and_the_saved_streams() {
    let sandbox = Sandbox::new("cmd-show");
    saved(&sandbox, HASH_A, "20261026T010000Z-1", "0", "First");
    saved(&sandbox, HASH_A, "20261026T020000Z-2", "12", "Second");
    let latest = run(&sandbox, "show aaaa1").unwrap();
    assert!(
        latest.lines[0].starts_with("dir\t") && latest.lines[0].ends_with("20261026T020000Z-2")
    );
    assert!(latest.lines.contains(&"spec\tSecond".to_string()));
    assert!(latest.lines.contains(&"exit\t12".to_string()));
    let named = run(&sandbox, "show aaaa1 20261026T010000Z-1").unwrap();
    assert!(named.lines.contains(&"spec\tFirst".to_string()));
    let err = run(&sandbox, "show aaaa1 --stderr").unwrap();
    assert_eq!(err.lines, ["err line"]);
    assert_eq!(
        run(&sandbox, "show aaaa1 --stdout").unwrap().lines,
        ["x".repeat(10)]
    );
    let missing = run(&sandbox, "show aaaa1 20261026T090000Z-7").unwrap_err();
    assert!(
        missing.contains("no run 20261026T090000Z-7 in hash aaaa1111aaaa"),
        "{missing}"
    );
}

#[test]
fn clean_by_hash_removes_only_that_hash_and_a_dry_run_changes_nothing() {
    let sandbox = Sandbox::new("cmd-clean-hash");
    saved(&sandbox, HASH_A, "20261026T010000Z-1", "0", "Ok");
    saved(&sandbox, HASH_A, "20261026T020000Z-2", "0", "Ok");
    saved(&sandbox, HASH_C, "20261026T030000Z-3", "0", "Other");
    let size = |id: &str| checked_size(&sandbox.home.runs_dir().join(HASH_A).join(id)).unwrap();
    let total = size("20261026T010000Z-1") + size("20261026T020000Z-2");
    let dry = run(&sandbox, "clean --hash aaaa1 --dry-run").unwrap();
    assert!(dry.complete);
    assert_eq!(
        dry.lines
            .iter()
            .filter(|l| l.starts_with("would remove\t"))
            .count(),
        2
    );
    assert_eq!(
        dry.lines.last().unwrap(),
        &format!("# would remove 2 runs, {total} bytes")
    );
    assert_eq!(
        scan(&sandbox.home).unwrap().saved.len(),
        3,
        "nada foi apagado"
    );
    let real = run(&sandbox, "clean --hash aaaa1").unwrap();
    assert_eq!(
        real.lines.last().unwrap(),
        &format!("# removed 2 runs, {total} bytes")
    );
    let left = scan(&sandbox.home).unwrap();
    assert_eq!(left.saved.len(), 1);
    assert_eq!(left.saved[0].hash, HASH_C);
    assert!(!sandbox.home.runs_dir().join(HASH_A).exists());
}

#[test]
fn clean_by_run_removes_the_named_run_and_refuses_one_that_is_running() {
    let sandbox = Sandbox::new("cmd-clean-run");
    saved(&sandbox, HASH_A, "20261026T010000Z-1", "0", "Ok");
    saved(&sandbox, HASH_A, "20261026T020000Z-2", "0", "Ok");
    let held = sandbox.incoming("20261026T050000Z-3", true);
    let done = run(&sandbox, "clean --run 20261026T010000Z-1").unwrap();
    assert!(done.complete);
    assert_eq!(scan(&sandbox.home).unwrap().saved.len(), 1);
    let alive = run(&sandbox, "clean --run 20261026T050000Z-3").unwrap();
    assert!(
        !alive.complete,
        "uma execução em andamento nomeada é recusada"
    );
    assert!(alive
        .lines
        .iter()
        .any(|l| l.starts_with("refused\trunning/20261026T050000Z-3")));
    assert!(sandbox
        .home
        .incoming_dir()
        .join("20261026T050000Z-3")
        .exists());
    drop(held);
    let unknown = run(&sandbox, "clean --run 20200101T000000Z-1").unwrap_err();
    assert!(
        unknown.contains("no run 20200101T000000Z-1 in the history"),
        "{unknown}"
    );
    let bad = run(&sandbox, "clean --run ../x").unwrap_err();
    assert!(bad.contains("a run identifier required for --run"), "{bad}");
}

#[test]
fn clean_by_age_counts_from_the_start_and_never_touches_a_running_execution() {
    let sandbox = Sandbox::new("cmd-clean-age");
    saved(&sandbox, HASH_A, "20261020T010000Z-1", "0", "Old");
    saved(&sandbox, HASH_B, "20261026T050000Z-2", "0", "Recent");
    sandbox.incoming("20261019T000000Z-3", false);
    let _held = sandbox.incoming("20261001T000000Z-4", true);
    let report = run(&sandbox, "clean --older-than 3d").unwrap();
    assert!(report.complete);
    assert!(report
        .lines
        .iter()
        .any(|l| l.starts_with("removed\taaaa1111aaaa/20261020T010000Z-1")));
    assert!(report
        .lines
        .iter()
        .any(|l| l.starts_with("removed\tincomplete/20261019T000000Z-3")));
    assert!(report
        .lines
        .iter()
        .any(|l| l.starts_with("skipped\trunning/20261001T000000Z-4")));
    let left = scan(&sandbox.home).unwrap();
    assert_eq!(left.saved.len(), 1);
    assert_eq!(left.running.len(), 1);
    assert!(left.incomplete.is_empty());
}

#[test]
fn clean_all_removes_saved_and_incomplete_runs_and_skips_the_running_one() {
    let sandbox = Sandbox::new("cmd-clean-all");
    saved(&sandbox, HASH_A, "20261026T010000Z-1", "0", "Ok");
    saved(&sandbox, HASH_C, "20261026T020000Z-2", "0", "Other");
    sandbox.incoming("20261026T030000Z-3", false);
    let _held = sandbox.incoming("20261026T050000Z-4", true);
    let saved_size =
        |hash: &str, id: &str| checked_size(&sandbox.home.runs_dir().join(hash).join(id)).unwrap();
    let total = saved_size(HASH_A, "20261026T010000Z-1")
        + saved_size(HASH_C, "20261026T020000Z-2")
        + checked_size(&sandbox.home.incoming_dir().join("20261026T030000Z-3")).unwrap();
    let report = run(&sandbox, "clean --all").unwrap();
    assert!(report.complete);
    assert_eq!(
        report.lines.last().unwrap(),
        &format!("# removed 3 runs, {total} bytes")
    );
    let left = scan(&sandbox.home).unwrap();
    assert!(left.saved.is_empty() && left.incomplete.is_empty());
    assert_eq!(left.running.len(), 1, "a que está rodando fica");
}

#[cfg(unix)]
#[test]
fn a_link_inside_one_run_refuses_that_run_only_and_the_target_outside_survives() {
    let sandbox = Sandbox::new("cmd-clean-link");
    saved(&sandbox, HASH_A, "20261026T010000Z-1", "0", "Ok");
    saved(&sandbox, HASH_C, "20261026T020000Z-2", "0", "Other");
    let outside = sandbox.base.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("precious.txt"), "keep").unwrap();
    let dir = sandbox
        .home
        .runs_dir()
        .join(HASH_A)
        .join("20261026T010000Z-1");
    std::os::unix::fs::symlink(&outside, dir.join("escape")).unwrap();
    let report = run(&sandbox, "clean --all").unwrap();
    assert!(!report.complete, "a recusa torna a limpeza incompleta");
    assert!(report
        .lines
        .iter()
        .any(|l| l.starts_with("refused\taaaa1111aaaa/20261026T010000Z-1\t")));
    assert!(report
        .lines
        .iter()
        .any(|l| l.starts_with("removed\tcccc3333cccc/")));
    assert!(
        dir.join("meta.tsv").exists(),
        "a execução com a ligação ficou inteira"
    );
    assert_eq!(
        std::fs::read_to_string(outside.join("precious.txt")).unwrap(),
        "keep"
    );
}

#[test]
fn an_empty_or_missing_history_lists_only_the_header_and_cleans_nothing() {
    let sandbox = Sandbox::new("cmd-empty");
    assert_eq!(run(&sandbox, "list").unwrap().lines, [LIST_HEADER]);
    let report = run(&sandbox, "clean --all").unwrap();
    assert_eq!(report.lines, ["# removed 0 runs, 0 bytes"]);
    assert!(run(&sandbox, "show aaaa")
        .unwrap_err()
        .contains("no saved run"));
}
