//! A ajuda para agents pedida por palavras (card CD-TLARS-027) com o binário `tlc-rs` como processo: o texto é o mesmo selado do `<tópico> -h`, uma palavra que não cabe é erro de uso limpo no erro padrão, e `-h`, `-help` e `--help` seguem como estavam.

mod common;
use common::*;

fn same_as_the_topic_request(world: &World, words: &[&str], topic: &str) {
    let mut line = vec!["--help-llm"];
    line.extend(words);
    let by_words = world.run(&line);
    let by_topic = world.run(&[topic, "-h"]);
    assert_eq!(code(&by_words), 0, "{words:?}: {}", stderr(&by_words));
    assert_eq!(
        text(&by_words),
        text(&by_topic),
        "{words:?} contra {topic} -h"
    );
    assert!(stderr(&by_words).is_empty(), "{words:?}");
    let last = text(&by_words).lines().last().unwrap().to_string();
    assert!(last.starts_with("seal: sha256:"), "{words:?}: {last}");
}

#[test]
fn the_words_print_the_same_sealed_text_as_the_topic_request() {
    let world = World::new("help-llm-same");
    let general = world.run(&["-h"]);
    let none = world.run(&["--help-llm"]);
    assert_eq!(code(&none), 0);
    assert_eq!(text(&none), text(&general));
    same_as_the_topic_request(&world, &["-workers"], "-workers");
    same_as_the_topic_request(&world, &["-workers", "4"], "-workers");
    same_as_the_topic_request(&world, &["TLCRS_MAX_TIME"], "TLCRS_MAX_TIME");
    same_as_the_topic_request(&world, &["-simulate"], "-simulate");
    same_as_the_topic_request(&world, &["--tlcrs-priority", "low"], "--tlcrs-priority");
    same_as_the_topic_request(&world, &["--tlcrs-runs"], "--tlcrs-runs");
    same_as_the_topic_request(&world, &["--tlcrs-runs", "show", "--stdout"], "show");
    same_as_the_topic_request(&world, &["--tlcrs-runs", "list", "--limit", "3"], "list");
    same_as_the_topic_request(&world, &["--tlcrs-runs", "clean", "--dry-run"], "clean");
}

#[test]
fn the_request_works_without_a_module_wherever_it_is_and_beats_the_other_help_flags() {
    let world = World::new("help-llm-place");
    let workers = world.run(&["-workers", "-h"]);
    for line in [
        vec!["Nao-existe.tla", "--help-llm", "-workers"],
        vec!["-h", "--help-llm", "-workers"],
        vec!["-config", "--help-llm", "-workers"],
        vec!["--help-llm", "-workers", "4"],
    ] {
        let output = world.run(&line);
        assert_eq!(code(&output), 0, "{line:?}: {}", stderr(&output));
        assert_eq!(text(&output), text(&workers), "{line:?}");
    }
}

#[test]
fn a_word_that_names_nothing_is_a_clean_usage_error_on_the_error_stream() {
    let world = World::new("help-llm-refused");
    for line in [
        vec!["--help-llm", "-bogus"],
        vec!["--help-llm", "Spec.tla"],
        vec!["--help-llm", "-workers", "-bogus"],
        vec!["--help-llm", "--tlcrs-runs", "show", "--nothing"],
    ] {
        let output = world.run(&line);
        assert_eq!(code(&output), 1, "{line:?}");
        assert!(text(&output).is_empty(), "{line:?}: nada no padrão");
        let error = stderr(&output);
        assert!(
            error.starts_with("Error: --help-llm: "),
            "{line:?}: {error}"
        );
        assert!(!error.contains("java"), "{line:?}: {error}");
        assert!(!error.contains("TLC2 Version"), "{line:?}: {error}");
    }
    let output = world.run(&["--help-llm", "-bogus"]);
    let error = stderr(&output);
    for name in [
        "general",
        "-workers",
        "--tlcrs-runs",
        "show",
        "TLCRS_PRIORITY",
    ] {
        assert!(
            error.contains(name),
            "a lista de nomes traz {name}: {error}"
        );
    }
    let output = world.run(&["--help-llm", "-workers", "-bogus"]);
    assert!(stderr(&output).contains("not described in the topic -workers"));
}

#[test]
fn the_word_of_the_caller_is_not_repeated_raw_in_the_error() {
    let world = World::new("help-llm-hostile");
    let hostile = format!("-x\u{1b}[31m{}", "A".repeat(200));
    let output = world.run(&["--help-llm", hostile.as_str()]);
    assert_eq!(code(&output), 1);
    let error = stderr(&output);
    assert!(!error.contains('\u{1b}'));
    assert!(!error.contains(&"A".repeat(60)));
}

#[test]
fn the_other_help_requests_are_as_they_were() {
    let world = World::new("help-llm-others");
    let general = world.run(&["-h"]);
    for line in [vec!["-help"], vec!["--help"], vec!["-bogus", "-h"]] {
        let output = world.run(&line);
        assert_eq!(code(&output), 0, "{line:?}");
        assert_eq!(text(&output), text(&general), "{line:?}");
    }
    let workers = world.run(&["-workers", "-h"]);
    assert!(text(&workers).starts_with("-workers <N|auto>\n"));
}

#[test]
fn a_name_without_the_dash_or_in_another_case_asks_for_the_same_topic() {
    let world = World::new("help-llm-loose");
    for (words, topic) in [
        (vec!["Workers"], "-workers"),
        (vec!["--WORKERS"], "-workers"),
        (vec!["workers", "4"], "-workers"),
        (vec!["tlcrs-max-time"], "--tlcrs-max-time"),
        (vec!["TLCRS_MAX_TIME"], "TLCRS_MAX_TIME"),
        (vec!["maxsetsize"], "-maxSetSize"),
        (vec!["-workers", "auto"], "-workers"),
        (vec!["--tlcrs-priority", "low"], "--tlcrs-priority"),
    ] {
        same_as_the_topic_request(&world, &words, topic);
    }
}

#[test]
fn a_typo_gets_a_did_you_mean_line_and_nothing_near_gets_none() {
    let world = World::new("help-llm-typo");
    let output = world.run(&["--help-llm", "-wokers"]);
    assert_eq!(code(&output), 1);
    assert!(
        stderr(&output).contains("\nDid you mean: -workers?\n"),
        "{}",
        stderr(&output)
    );
    let output = world.run(&["--help-llm", "--tlcrs-runs", "show", "--stdot"]);
    assert_eq!(code(&output), 1);
    assert!(
        stderr(&output).contains("--help-llm show prints it. Did you mean: --stdout"),
        "{}",
        stderr(&output)
    );
    let output = world.run(&["--help-llm", "qqqqqqqq"]);
    assert_eq!(code(&output), 1);
    assert!(
        !stderr(&output).contains("Did you mean"),
        "{}",
        stderr(&output)
    );
    assert!(text(&output).is_empty());
}

#[test]
fn a_synonym_asks_for_the_topic_it_stands_for() {
    let world = World::new("help-llm-synonym");
    for (words, topic) in [
        (vec!["timeout"], "--tlcrs-max-time"),
        (vec!["--Timeout"], "--tlcrs-max-time"),
        (vec!["time", "limit"], "--tlcrs-max-time"),
        (vec!["threads"], "-workers"),
        (vec!["ram"], "--tlcrs-max-memory"),
        (vec!["disk"], "--tlcrs-max-disk"),
        (vec!["retention"], "--tlcrs-history-keep"),
        (vec!["--tlcrs-runs", "delete"], "--tlcrs-runs"),
        (vec!["--tlcrs-runs", "--delete"], "clean"),
        (vec!["unsupported"], "refused-options"),
        (vec!["liveness"], "refused-models"),
        (vec!["nice"], "--tlcrs-priority"),
        // Um valor continua valor, mesmo que seja sinônimo de outro tópico.
        (vec!["-workers", "timeout"], "-workers"),
        (vec!["--tlcrs-priority", "low"], "--tlcrs-priority"),
    ] {
        same_as_the_topic_request(&world, &words, topic);
    }
}

#[test]
fn a_term_that_fits_several_topics_is_refused_with_the_candidates() {
    let world = World::new("help-llm-ambiguous");
    for (term, listed) in [
        ("cpu", "-workers, --tlcrs-priority"),
        ("memory", "-fpmem, --tlcrs-max-memory"),
        ("hash", "trust, history, -fp"),
    ] {
        let output = world.run(&["--help-llm", term]);
        assert_eq!(code(&output), 1, "{term}");
        assert!(text(&output).is_empty(), "{term}");
        let error = stderr(&output);
        assert!(
            error.contains(&format!("fits several topics: {listed}.")),
            "{term}: {error}"
        );
        assert_eq!(error.lines().count(), 1, "{term}: {error}");
    }
}

#[test]
fn a_typo_of_a_synonym_suggests_the_topic_it_leads_to() {
    let world = World::new("help-llm-typo-synonym");
    let output = world.run(&["--help-llm", "thraeds"]);
    assert_eq!(code(&output), 1);
    assert!(
        stderr(&output).contains("Did you mean: -workers?"),
        "{}",
        stderr(&output)
    );
    let output = world.run(&["--help-llm", "timeuot"]);
    assert!(
        stderr(&output).contains("Did you mean: --tlcrs-max-time?"),
        "{}",
        stderr(&output)
    );
}
