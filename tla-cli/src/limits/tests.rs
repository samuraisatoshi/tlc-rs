use super::*;

#[test]
fn durations_take_seconds_minutes_hours_and_days() {
    assert_eq!(parse_duration("90"), Some(90));
    assert_eq!(parse_duration("90s"), Some(90));
    assert_eq!(parse_duration("10m"), Some(600));
    assert_eq!(parse_duration("2h"), Some(7200));
    assert_eq!(parse_duration("1d"), Some(86_400));
    assert_eq!(parse_duration("365d"), Some(MAX_SECONDS));
    assert_eq!(parse_duration("1"), Some(1));
}

#[test]
fn durations_outside_the_range_or_in_another_shape_are_refused() {
    for text in [
        "",
        "0",
        "0s",
        "366d",
        "8760h1",
        "1.5h",
        "-5",
        "+5",
        " 5",
        "5 ",
        "5ms",
        "5H",
        "m",
        "abc",
        "99999999999999999999",
        "18446744073709551615d",
    ] {
        assert_eq!(parse_duration(text), None, "{text:?}");
    }
}

#[test]
fn sizes_take_bytes_and_the_binary_units() {
    assert_eq!(parse_size("1"), Some(1));
    assert_eq!(parse_size("4096"), Some(4096));
    assert_eq!(parse_size("4096B"), Some(4096));
    assert_eq!(parse_size("512KiB"), Some(512 * 1024));
    assert_eq!(parse_size("512MiB"), Some(512 << 20));
    assert_eq!(parse_size("2GiB"), Some(2 << 30));
    assert_eq!(parse_size("1TiB"), Some(MAX_BYTES));
    assert_eq!(parse_size("1099511627776"), Some(MAX_BYTES));
}

#[test]
fn sizes_outside_the_range_or_in_another_shape_are_refused() {
    for text in [
        "",
        "0",
        "0MiB",
        "2TiB",
        "1099511627777",
        "1.5GiB",
        "-1",
        "1 GiB",
        "1MB",
        "1mib",
        "1GB",
        "KiB",
        "abc",
        "99999999999999999999",
    ] {
        assert_eq!(parse_size(text), None, "{text:?}");
    }
}

#[test]
fn a_limit_is_read_for_the_option_or_the_variable_and_the_last_one_wins() {
    let mut requested = Requested::default();
    apply(&mut requested, Kind::Time, "10m", Source::Option).unwrap();
    apply(&mut requested, Kind::Time, "5s", Source::Option).unwrap();
    apply(&mut requested, Kind::Output, "1MiB", Source::Option).unwrap();
    apply(&mut requested, Kind::Memory, "2GiB", Source::Option).unwrap();
    apply(&mut requested, Kind::Disk, "3GiB", Source::Option).unwrap();
    let settings = requested.settings;
    assert_eq!(settings.time_seconds, Some(5));
    assert_eq!(settings.output_bytes, Some(1 << 20));
    assert_eq!(settings.memory_bytes, Some(2 << 30));
    assert_eq!(settings.disk_bytes, Some(3 << 30));
    assert!(requested.any());
    assert!(!Requested::default().any());
}

#[test]
fn the_errors_follow_the_form_of_the_jar_and_name_who_asked() {
    let mut requested = Requested::default();
    assert_eq!(
        apply(&mut requested, Kind::Time, "abc", Source::Option).unwrap_err(),
        "Error: a duration (from 1 second to 365 days, such as 90s, 10m, 2h or 1d) required for --tlcrs-max-time. But encountered abc"
    );
    assert_eq!(
        apply(&mut requested, Kind::Memory, "0", Source::Variable).unwrap_err(),
        "Error: a size (from 1 byte to 1 TiB, such as 512MiB, 2GiB or a number of bytes) required for TLCRS_MAX_MEMORY. But encountered 0"
    );
    assert_eq!(
        missing_value(Kind::Memory),
        "Error: expect a size such as 512MiB, 2GiB or a number of bytes for --tlcrs-max-memory option."
    );
    assert_eq!(
        missing_value(Kind::Time),
        "Error: expect a duration such as 90s, 10m, 2h or 1d for --tlcrs-max-time option."
    );
    assert_eq!(requested, Requested::default(), "um erro não guarda nada");
}

#[test]
fn the_option_is_worth_more_than_the_variable() {
    let environment = |name: &str| match name {
        "TLCRS_MAX_TIME" => Some("1h".to_string()),
        "TLCRS_MAX_OUTPUT" => Some("2MiB".to_string()),
        "TLCRS_MAX_MEMORY" => Some(String::new()),
        _ => None,
    };
    let mut requested = Requested::default();
    apply(&mut requested, Kind::Time, "30s", Source::Option).unwrap();
    fill_from_environment(&mut requested, &environment).unwrap();
    let settings = requested.settings;
    assert_eq!(settings.time_seconds, Some(30), "a opção venceu a variável");
    assert_eq!(settings.output_bytes, Some(2 << 20), "a variável completou");
    assert_eq!(settings.memory_bytes, None, "variável vazia = não definida");
    assert_eq!(settings.disk_bytes, None);
}

#[test]
fn an_invalid_variable_is_an_error_of_use_but_only_if_the_option_did_not_cover_it() {
    let bad = |name: &str| (name == "TLCRS_MAX_TIME").then(|| "soon".to_string());
    let mut requested = Requested::default();
    let error = fill_from_environment(&mut requested, &bad).unwrap_err();
    assert!(error.ends_with("required for TLCRS_MAX_TIME. But encountered soon"));
    let mut covered = Requested::default();
    apply(&mut covered, Kind::Time, "5s", Source::Option).unwrap();
    fill_from_environment(&mut covered, &bad).expect("a opção cobre a variável");
}

#[test]
fn the_options_map_to_their_limits() {
    for kind in KINDS {
        assert_eq!(kind_of_option(option_name(kind)), Some(kind));
    }
    assert_eq!(kind_of_option("--tlcrs-max-cpu"), None);
    assert_eq!(kind_of_option("-workers"), None);
}

#[test]
fn a_percentage_is_a_whole_number_from_1_to_100() {
    for (text, expected) in [("1", 1), ("20", 20), ("100", 100), ("007", 7)] {
        assert_eq!(parse_percent(text), Some(expected), "{text:?}");
    }
    for text in [
        "", "0", "000", "101", "255", "256", "1000", "-5", "+5", "12.5", " 5", "5 ", "a",
    ] {
        assert_eq!(parse_percent(text), None, "{text:?}");
    }
}

#[test]
fn the_disk_limit_takes_a_percentage_in_the_option_and_the_variable_and_the_last_form_wins() {
    let mut requested = Requested::default();
    apply(&mut requested, Kind::Disk, "20%", Source::Option).unwrap();
    assert_eq!(requested.disk_percent, Some(20));
    assert_eq!(requested.settings.disk_bytes, None);
    assert!(requested.any() && !requested.settings.any());
    apply(&mut requested, Kind::Disk, "2GiB", Source::Option).unwrap();
    assert_eq!(
        (requested.disk_percent, requested.settings.disk_bytes),
        (None, Some(2 << 30))
    );
    apply(&mut requested, Kind::Disk, "5%", Source::Option).unwrap();
    assert_eq!(
        (requested.disk_percent, requested.settings.disk_bytes),
        (Some(5), None)
    );
    // A variável não passa por cima de uma opção, nem em percentual.
    let environment = |name: &str| (name == "TLCRS_MAX_DISK").then(|| "50%".to_string());
    fill_from_environment(&mut requested, &environment).unwrap();
    assert_eq!(requested.disk_percent, Some(5));
    let mut only_variable = Requested::default();
    fill_from_environment(&mut only_variable, &environment).unwrap();
    assert_eq!(only_variable.disk_percent, Some(50));
}

#[test]
fn a_malformed_percentage_is_an_error_of_use_that_names_who_asked() {
    for text in [
        "0%", "101%", "12.5%", "%", "-5%", " 5%", "5 %", "5%%", "abc%",
    ] {
        let mut requested = Requested::default();
        let error = apply(&mut requested, Kind::Disk, text, Source::Option).unwrap_err();
        assert_eq!(
            error,
            format!("Error: a size (from 1 byte to 1 TiB, such as 512MiB, 2GiB or a number of bytes) or a percentage of the free disk space (from 1% to 100%, such as 20%) required for --tlcrs-max-disk. But encountered {text}")
        );
        assert_eq!(requested, Requested::default());
    }
    let mut requested = Requested::default();
    let error = apply(&mut requested, Kind::Disk, "0%", Source::Variable).unwrap_err();
    assert!(error.contains("required for TLCRS_MAX_DISK. But encountered 0%"));
    assert_eq!(
        missing_value(Kind::Disk),
        "Error: expect a size such as 512MiB, 2GiB or a number of bytes, or a percentage of the free disk space such as 20%, for --tlcrs-max-disk option."
    );
}

#[test]
fn the_percentage_becomes_bytes_rounded_down_from_one_measure_of_the_folder() {
    let folder = Path::new("/w");
    let measure = |path: &Path| {
        assert_eq!(path, Path::new("/w"));
        Ok(1999)
    };
    let mut requested = Requested::default();
    apply(&mut requested, Kind::Disk, "20%", Source::Option).unwrap();
    apply(&mut requested, Kind::Time, "5s", Source::Option).unwrap();
    let settings = resolve(&requested, folder, &measure).unwrap();
    assert_eq!(settings.disk_bytes, Some(399), "20% de 1999, para baixo");
    assert_eq!(settings.time_seconds, Some(5), "os outros limites passam");
    apply(&mut requested, Kind::Disk, "100%", Source::Option).unwrap();
    assert_eq!(
        resolve(&requested, folder, &measure).unwrap().disk_bytes,
        Some(1999)
    );
    // O produto não estoura 64 bits: 100% de um disco quase cheio de 64 bits.
    let huge = |_: &Path| Ok(u64::MAX);
    assert_eq!(
        resolve(&requested, folder, &huge).unwrap().disk_bytes,
        Some(u64::MAX)
    );
}

#[test]
fn the_stop_message_of_the_disk_says_the_resolved_bytes() {
    let mut requested = Requested::default();
    apply(&mut requested, Kind::Disk, "20%", Source::Option).unwrap();
    let settings = resolve(&requested, Path::new("/w"), &|_: &Path| Ok(1999)).unwrap();
    let state = tla_msg::limits::LimitState::new();
    state.configure(settings);
    assert!(state.admit_disk(399), "cabe exatamente");
    assert!(!state.admit_disk(1), "um byte a mais passa da cota");
    let hit = state.hit().expect("limite atingido");
    assert_eq!(
        hit.message(),
        "Error: tlc-rs stopped: the disk limit of 399 bytes was reached (400 bytes written to disk)."
    );
}

#[test]
fn without_a_percentage_the_disk_is_never_measured() {
    let never = |_: &Path| -> Result<u64, String> { panic!("não devia medir o disco") };
    let mut requested = Requested::default();
    apply(&mut requested, Kind::Disk, "1GiB", Source::Option).unwrap();
    let settings = resolve(&requested, Path::new("/w"), &never).unwrap();
    assert_eq!(settings.disk_bytes, Some(1 << 30));
    assert_eq!(
        resolve(&Requested::default(), Path::new("/w"), &never).unwrap(),
        Settings::default()
    );
}

#[test]
fn zero_bytes_and_an_unreadable_disk_are_errors_of_use_never_silence() {
    let mut requested = Requested::default();
    apply(&mut requested, Kind::Disk, "1%", Source::Option).unwrap();
    let tiny = |_: &Path| Ok(99);
    assert_eq!(
        resolve(&requested, Path::new("/w"), &tiny).unwrap_err(),
        "Error: 1% of the free disk space of /w (99 bytes) is zero bytes, too little for a disk limit."
    );
    let unreadable = |_: &Path| Err("No such file or directory (os error 2)".to_string());
    assert_eq!(
        resolve(&requested, Path::new("/w"), &unreadable).unwrap_err(),
        "Error: cannot read the free disk space of /w to apply 1% as the disk limit: No such file or directory (os error 2)"
    );
}
