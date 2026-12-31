//! A leitura das opções `--tlcrs-*` (limites de execução, card 019; histórico de execuções e comando `--tlcrs-runs`, card 020) e das opções explícitas que entram no hash do trabalho.

use super::tests::{help_of, parse_line, run, usage_text, with_environment};
use super::*;

#[test]
fn without_a_request_there_are_no_limits() {
    assert!(!run("Ok.tla").limits.any());
}

#[test]
fn the_limit_options_take_a_separate_value_or_one_after_the_equals_sign() {
    let options = run("--tlcrs-max-time 90s --tlcrs-max-output=512KiB --tlcrs-max-memory 2GiB --tlcrs-max-disk=1048576 Ok.tla");
    assert_eq!(options.main_file, "Ok");
    assert_eq!(options.limits.settings.time_seconds, Some(90));
    assert_eq!(options.limits.settings.output_bytes, Some(512 * 1024));
    assert_eq!(options.limits.settings.memory_bytes, Some(2 << 30));
    assert_eq!(options.limits.settings.disk_bytes, Some(1 << 20));
    assert_eq!(
        run("--tlcrs-max-time 5 --tlcrs-max-time=2h Ok.tla")
            .limits
            .settings
            .time_seconds,
        Some(7200)
    );
}

#[test]
fn a_limit_option_without_a_value_or_with_a_bad_one_is_an_error_of_use() {
    assert_eq!(
        usage_text("Ok.tla --tlcrs-max-time"),
        "Error: expect a duration such as 90s, 10m, 2h or 1d for --tlcrs-max-time option."
    );
    assert_eq!(
        usage_text("--tlcrs-max-output"),
        "Error: expect a size such as 512MiB, 2GiB or a number of bytes for --tlcrs-max-output option."
    );
    assert_eq!(
        usage_text("--tlcrs-max-time 0 Ok.tla"),
        "Error: a duration (from 1 second to 365 days, such as 90s, 10m, 2h or 1d) required for --tlcrs-max-time. But encountered 0"
    );
    assert_eq!(
        usage_text("--tlcrs-max-memory=2TiB Ok.tla"),
        "Error: a size (from 1 byte to 1 TiB, such as 512MiB, 2GiB or a number of bytes) required for --tlcrs-max-memory. But encountered 2TiB"
    );
    assert_eq!(
        usage_text("--tlcrs-max-cpu 5 Ok.tla"),
        "Error: unrecognized option: --tlcrs-max-cpu"
    );
    assert_eq!(
        usage_text("--tlcrs-bogus=1 Ok.tla"),
        "Error: unrecognized option: --tlcrs-bogus=1"
    );
}

#[test]
fn the_environment_asks_for_limits_and_the_option_is_worth_more() {
    let environment = [("TLCRS_MAX_TIME", "1h"), ("TLCRS_MAX_DISK", "3GiB")];
    let Parsed::Run(options) = with_environment("Ok.tla", &environment) else {
        panic!("esperava Run");
    };
    assert_eq!(options.limits.settings.time_seconds, Some(3600));
    assert_eq!(options.limits.settings.disk_bytes, Some(3 << 30));
    let Parsed::Run(options) = with_environment("--tlcrs-max-time 30s Ok.tla", &environment) else {
        panic!("esperava Run");
    };
    assert_eq!(options.limits.settings.time_seconds, Some(30));
    assert_eq!(options.limits.settings.disk_bytes, Some(3 << 30));
}

#[test]
fn a_bad_variable_is_an_error_of_use_after_the_missing_module_check() {
    let bad = [("TLCRS_MAX_MEMORY", "lots")];
    match with_environment("Ok.tla", &bad) {
        Parsed::Usage { message, .. } => assert_eq!(
            message,
            "Error: a size (from 1 byte to 1 TiB, such as 512MiB, 2GiB or a number of bytes) required for TLCRS_MAX_MEMORY. But encountered lots"
        ),
        other => panic!("esperava Usage, veio {other:?}"),
    }
    match with_environment("", &bad) {
        Parsed::Usage { message, .. } => assert_eq!(message, "Error: Missing input TLA+ module."),
        other => panic!("esperava Usage, veio {other:?}"),
    }
    // Um erro de uso vem antes do que o binário não executa.
    match with_environment("-continue Ok.tla", &bad) {
        Parsed::Usage { .. } => {}
        other => panic!("esperava Usage, veio {other:?}"),
    }
}

#[test]
fn the_history_options_take_a_value_apart_or_after_the_equals_sign_and_history_alone_turns_it_on() {
    let options = run(
        "--tlcrs-history --tlcrs-home /h --tlcrs-history-keep 5 --tlcrs-history-max-size=1GiB Ok.tla",
    );
    assert_eq!(options.history.enabled, Some(true));
    assert_eq!(options.history.home.as_deref(), Some("/h"));
    assert_eq!(options.history.keep, Some(5));
    assert_eq!(options.history.max_bytes, Some(1 << 30));
    assert_eq!(
        run("--tlcrs-history=off Ok.tla").history.enabled,
        Some(false)
    );
    assert_eq!(run("--tlcrs-history=on Ok.tla").history.enabled, Some(true));
    assert_eq!(
        run("--tlcrs-home=/x Ok.tla").history.home.as_deref(),
        Some("/x")
    );
    assert_eq!(run("Ok.tla").history.enabled, None, "desligado por padrão");
}

#[test]
fn a_history_option_without_a_value_or_with_a_bad_one_is_an_error_of_use() {
    assert_eq!(
        usage_text("Ok.tla --tlcrs-home"),
        "Error: expect a folder for --tlcrs-home option."
    );
    assert_eq!(
        usage_text("--tlcrs-history-keep"),
        "Error: expect a number of runs for --tlcrs-history-keep option."
    );
    assert!(usage_text("--tlcrs-history-max-size").contains("a size such as 512MiB"));
    assert_eq!(
        usage_text("--tlcrs-history-keep 0 Ok.tla"),
        "Error: a number of runs (1 or more) required for --tlcrs-history-keep. But encountered 0"
    );
    assert_eq!(
        usage_text("--tlcrs-history=maybe Ok.tla"),
        "Error: on or off required for --tlcrs-history. But encountered maybe"
    );
    assert_eq!(
        usage_text("--tlcrs-history-all Ok.tla"),
        "Error: unrecognized option: --tlcrs-history-all"
    );
}

#[test]
fn the_history_variables_complete_the_line_and_the_option_wins() {
    let environment = [
        ("TLCRS_HISTORY", "1"),
        ("TLCRS_HISTORY_KEEP", "9"),
        ("TLCRS_HISTORY_MAX_SIZE", "2MiB"),
    ];
    let Parsed::Run(options) = with_environment("--tlcrs-history-keep 3 Ok.tla", &environment)
    else {
        panic!("esperava Run");
    };
    assert_eq!(options.history.enabled, Some(true));
    assert_eq!(options.history.keep, Some(3));
    assert_eq!(options.history.max_bytes, Some(2 << 20));
    let Parsed::Run(off) = with_environment("--tlcrs-history=off Ok.tla", &environment) else {
        panic!("esperava Run");
    };
    assert_eq!(off.history.enabled, Some(false));
    match with_environment("Ok.tla", &[("TLCRS_HISTORY", "yes")]) {
        Parsed::Usage { message, .. } => {
            assert_eq!(
                message,
                "Error: on or off required for TLCRS_HISTORY. But encountered yes"
            )
        }
        other => panic!("esperava Usage, veio {other:?}"),
    }
}

#[test]
fn the_explicit_options_that_change_the_output_are_what_the_user_asked_not_what_the_machine_resolved(
) {
    let options = run("-fp 03 -seed +7 -workers auto -deadlock -nowarning -maxSetSize 050 -fpmem 2 -gzip -fpbits 3 Ok.tla");
    let pairs: Vec<(&str, &str)> = options
        .hashed
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    assert_eq!(
        pairs,
        [
            ("-fp", "3"),
            ("-seed", "7"),
            ("-workers", "auto"),
            ("-deadlock", "1"),
            ("-nowarning", "1"),
            ("-maxSetSize", "50"),
            ("-fpmem", "2"),
        ]
    );
    assert!(
        run("Ok.tla").hashed.is_empty(),
        "sem opção explícita, nada entra"
    );
    assert!(
        run("-fpmem 0.5 -metadir /m Ok.tla").hashed.is_empty(),
        "sem efeito na saída"
    );
    let numeric = run("-workers 04 Ok.tla");
    assert_eq!(numeric.hashed, [("-workers".to_string(), "4".to_string())]);
}

#[test]
fn the_runs_command_is_read_apart_and_only_as_the_first_argument() {
    use crate::history::command::{Command, Selector};
    assert_eq!(
        parse_line("--tlcrs-runs list --limit 3 --tlcrs-home /h"),
        Parsed::Runs {
            home: Some("/h".to_string()),
            command: Command::List {
                hash: None,
                limit: 3
            }
        }
    );
    assert_eq!(
        parse_line("--tlcrs-runs clean --all --dry-run"),
        Parsed::Runs {
            home: None,
            command: Command::Clean {
                selector: Selector::All,
                dry_run: true
            }
        }
    );
    assert_eq!(
        usage_text("Ok.tla --tlcrs-runs list"),
        "Error: --tlcrs-runs must be the first argument on the line."
    );
    assert!(usage_text("--tlcrs-runs")
        .contains("expect list, show, summary, query, stop, pause, watch or clean"));
    assert!(usage_text("--tlcrs-runs frob").contains("unknown command frob"));
    assert_eq!(
        parse_line("--tlcrs-runs -h"),
        help_of("--tlcrs-runs"),
        "a ajuda vem antes"
    );
}

#[test]
fn without_a_request_the_priority_is_the_systems() {
    assert_eq!(run("Ok.tla").priority, None);
}

#[test]
fn the_priority_option_takes_a_separate_value_or_one_after_the_equals_sign() {
    use crate::priority::Level;
    assert_eq!(
        run("--tlcrs-priority low Ok.tla").priority,
        Some(Level::Low)
    );
    assert_eq!(
        run("--tlcrs-priority=normal Ok.tla").priority,
        Some(Level::Normal)
    );
    assert_eq!(
        run("--tlcrs-priority background Ok.tla").priority,
        Some(Level::Background)
    );
    assert_eq!(
        run("--tlcrs-priority low --tlcrs-priority=normal Ok.tla").priority,
        Some(Level::Normal),
        "a última vale"
    );
}

#[test]
fn the_priority_option_without_a_value_or_with_a_bad_one_is_an_error_of_use() {
    assert_eq!(
        usage_text("Ok.tla --tlcrs-priority"),
        "Error: --tlcrs-priority needs a value: normal, low or background."
    );
    assert_eq!(
        usage_text("--tlcrs-priority high Ok.tla"),
        "Error: --tlcrs-priority must be normal, low or background, not: high"
    );
}

#[test]
fn the_environment_asks_for_the_priority_and_the_option_is_worth_more() {
    use crate::priority::Level;
    let Parsed::Run(options) = with_environment("Ok.tla", &[("TLCRS_PRIORITY", "low")]) else {
        panic!("esperava Run");
    };
    assert_eq!(options.priority, Some(Level::Low));
    let Parsed::Run(options) = with_environment(
        "--tlcrs-priority normal Ok.tla",
        &[("TLCRS_PRIORITY", "low")],
    ) else {
        panic!("esperava Run");
    };
    assert_eq!(options.priority, Some(Level::Normal));
    let Parsed::Run(options) = with_environment("Ok.tla", &[("TLCRS_PRIORITY", "")]) else {
        panic!("esperava Run");
    };
    assert_eq!(
        options.priority, None,
        "variável vazia é variável sem valor"
    );
    assert!(matches!(
        with_environment("Ok.tla", &[("TLCRS_PRIORITY", "fast")]),
        Parsed::Usage { message, .. }
            if message == "Error: TLCRS_PRIORITY must be normal, low or background, not: fast"
    ));
}

#[test]
fn ext_flags_enter_job_hash_and_respect_env_override() {
    let default_on = run("Ok.tla");
    assert!(default_on.ext.resolve().ext);
    assert!(default_on.ext.resolve().check_machine_closure);
    assert!(!default_on.ext.resolve().check_machine_closure_explicit);
    assert!(default_on.ext.resolve().audit_warn);
    assert!(!default_on.hashed.iter().any(|(k, _)| k == "--tlcrs-ext"));
    assert!(!default_on
        .hashed
        .iter()
        .any(|(k, _)| k == "--tlcrs-check-machine-closure"));
    assert!(!default_on.hashed.iter().any(|(k, _)| k == "--tlcrs-audit"));

    let off = run("--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off Ok.tla");
    assert!(!off.ext.resolve().ext);
    assert!(!off.ext.resolve().check_machine_closure);
    assert!(!off.ext.resolve().audit_warn);
    assert!(off
        .hashed
        .contains(&("--tlcrs-ext".to_string(), "0".to_string())));
    assert!(off
        .hashed
        .contains(&("--tlcrs-check-machine-closure".to_string(), "0".to_string())));
    assert!(off
        .hashed
        .contains(&("--tlcrs-audit".to_string(), "0".to_string())));

    let Parsed::Run(env_off) = with_environment("Ok.tla", &[("TLCRS_EXT", "0")]) else {
        panic!("expected Run");
    };
    assert!(!env_off.ext.resolve().ext);
    assert!(env_off
        .hashed
        .contains(&("--tlcrs-ext".to_string(), "0".to_string())));

    let Parsed::Run(override_on) = with_environment("--tlcrs-ext=on Ok.tla", &[("TLCRS_EXT", "0")])
    else {
        panic!("expected Run");
    };
    assert!(override_on.ext.resolve().ext);
    assert!(!override_on.hashed.iter().any(|(k, _)| k == "--tlcrs-ext"));
}

#[test]
fn ontology_flags_env_outputs_and_mutual_exclusion() {
    let on = run(
        "--tlcrs-ontology --tlcrs-ontology-turtle out.ttl --tlcrs-ontology-lean out.lean Ok.tla",
    );
    assert!(on.ext.ontology_enabled());
    assert_eq!(on.ext.ontology_turtle.as_deref(), Some("out.ttl"));
    assert_eq!(on.ext.ontology_lean.as_deref(), Some("out.lean"));
    assert!(on
        .hashed
        .contains(&("--tlcrs-ontology".to_string(), "1".to_string())));

    let auto = run("--tlcrs-ontology-lean=Impl.lean Ok.tla");
    assert!(!auto.ext.ontology_enabled());
    assert!(auto.ext.has_ontology_outputs());
    assert_eq!(auto.ext.ontology_lean.as_deref(), Some("Impl.lean"));

    let warn = run("--tlcrs-audit=warn --tlcrs-ontology-turtle=out.ttl Ok.tla");
    assert!(warn.ext.audit_warn_enabled());
    assert!(!warn.ext.audit_enabled());
    assert!(warn.ext.has_ontology_outputs());
    assert!(!warn.hashed.iter().any(|(k, _)| k == "--tlcrs-audit"));

    let strict_ont = run("--tlcrs-audit-strict --tlcrs-ontology-lean Impl.lean Ok.tla");
    assert!(strict_ont.ext.audit_strict_enabled());
    assert!(strict_ont.ext.has_ontology_outputs());

    let Parsed::Run(env_on) = with_environment("Ok.tla", &[("TLCRS_ONTOLOGY", "1")]) else {
        panic!("expected Run");
    };
    assert!(env_on.ext.ontology_enabled());

    assert!(matches!(
        parse_line("--tlcrs-audit --tlcrs-ontology Ok.tla"),
        Parsed::Usage { message, .. }
            if message == "Error: --tlcrs-audit and --tlcrs-ontology cannot be combined."
    ));
    assert!(matches!(
        parse_line("--tlcrs-audit-strict --tlcrs-ontology Ok.tla"),
        Parsed::Usage { message, .. }
            if message == "Error: --tlcrs-audit and --tlcrs-ontology cannot be combined."
    ));
    assert!(matches!(
        parse_line("Ok.tla --tlcrs-ontology-turtle"),
        Parsed::Usage { message, .. }
            if message == "Error: expect a file path for --tlcrs-ontology-turtle option."
    ));
    assert!(matches!(
        parse_line("--tlcrs-ontology=off --tlcrs-ontology-lean out.lean Ok.tla"),
        Parsed::Usage { message, .. }
            if message == "Error: --tlcrs-ontology=off cannot be combined with ontology output flags."
    ));
    assert!(matches!(
        parse_line("--tlcrs-audit --tlcrs-ontology-turtle out.ttl Ok.tla"),
        Parsed::Usage { message, .. }
            if message == "Error: --tlcrs-audit and --tlcrs-ontology cannot be combined."
    ));
}

#[test]
fn inductive_and_proof_cert_flags_env_and_mutual_exclusion() {
    let on =
        run("--tlcrs-inductive --tlcrs-inductive-smt out.smt2 --tlcrs-proof-cert out.json Ok.tla");
    assert!(on.ext.inductive_enabled());
    assert_eq!(on.ext.inductive_smt.as_deref(), Some("out.smt2"));
    assert_eq!(on.ext.proof_cert.as_deref(), Some("out.json"));
    assert!(on
        .hashed
        .contains(&("--tlcrs-inductive".to_string(), "1".to_string())));

    let auto = run("--tlcrs-inductive-smt=check.smt2 Ok.tla");
    assert!(auto.ext.inductive_enabled());
    assert_eq!(auto.ext.inductive_smt.as_deref(), Some("check.smt2"));

    let bfs_cert = run("--tlcrs-proof-cert trace.lrat Ok.tla");
    assert!(!bfs_cert.ext.inductive_enabled());
    assert_eq!(bfs_cert.ext.proof_cert.as_deref(), Some("trace.lrat"));

    let Parsed::Run(env_on) = with_environment("Ok.tla", &[("TLCRS_INDUCTIVE", "1")]) else {
        panic!("expected Run");
    };
    assert!(env_on.ext.inductive_enabled());

    assert!(matches!(
        parse_line("--tlcrs-inductive=off --tlcrs-inductive-smt out.smt2 Ok.tla"),
        Parsed::Usage { message, .. }
            if message == "Error: --tlcrs-inductive=off cannot be combined with --tlcrs-inductive-smt."
    ));
    assert!(matches!(
        parse_line("--tlcrs-audit --tlcrs-inductive Ok.tla"),
        Parsed::Usage { message, .. }
            if message == "Error: --tlcrs-inductive cannot be combined with --tlcrs-audit or --tlcrs-ontology."
    ));
    assert!(matches!(
        parse_line("--tlcrs-ontology --tlcrs-inductive Ok.tla"),
        Parsed::Usage { message, .. }
            if message == "Error: --tlcrs-inductive cannot be combined with --tlcrs-audit or --tlcrs-ontology."
    ));
    assert!(matches!(
        parse_line("--tlcrs-ext=off --tlcrs-proof-cert out.lrat Ok.tla"),
        Parsed::Usage { message, .. }
            if message == "Error: --tlcrs-proof-cert requires --tlcrs-ext or --tlcrs-inductive."
    ));
}
