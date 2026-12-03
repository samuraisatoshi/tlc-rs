//! Os nomes do histórico: o hash do trabalho (64 hexadecimais minúsculos) e o identificador de uma execução (`AAAAMMDDTHHMMSSZ-<pid>`, com `-<n>` se o nome já existe). O identificador carrega o instante de início em UTC, o que dá a ordem e a idade de uma execução sem ler arquivo nenhum, e só tem caracteres que nenhum sistema de arquivos recusa.

/// É o nome de uma pasta de hash?
pub fn is_hash(name: &str) -> bool {
    name.len() == 64
        && name
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// O identificador de uma execução que começou em `unix_seconds`, com o número do processo; se
/// `taken` diz que o nome já existe, acrescenta `-1`, `-2`... até achar um livre.
pub fn new_id(unix_seconds: i64, pid: u32, taken: &dyn Fn(&str) -> bool) -> String {
    let civil = tla_msg::clock::format_civil(unix_seconds);
    let stamp: String = civil
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == ' ')
        .map(|c| if c == ' ' { 'T' } else { c })
        .collect();
    let base = format!("{stamp}Z-{pid}");
    if !taken(&base) {
        return base;
    }
    (1..)
        .map(|n| format!("{base}-{n}"))
        .find(|candidate| !taken(candidate))
        .expect("há sempre um sufixo livre")
}

/// É o identificador de uma execução (`AAAAMMDDTHHMMSSZ-<pid>` e, às vezes, `-<n>`)?
pub fn is_run_id(name: &str) -> bool {
    parse(name).is_some()
}

/// O instante de início (segundos desde 1970, UTC) que o identificador carrega.
pub fn unix_of(name: &str) -> Option<i64> {
    parse(name)
}

fn parse(name: &str) -> Option<i64> {
    let (stamp, rest) = name.split_once("Z-")?;
    let (date, time) = stamp.split_once('T')?;
    let digits = |text: &str, len: usize| {
        (text.len() == len && text.bytes().all(|b| b.is_ascii_digit()))
            .then(|| text.parse::<i64>().ok())
            .flatten()
    };
    let (year, month, day) = (
        digits(date.get(0..4)?, 4)?,
        digits(date.get(4..6)?, 2)?,
        digits(date.get(6..8)?, 2)?,
    );
    if date.len() != 8 || time.len() != 6 {
        return None;
    }
    let (hour, minute, second) = (
        digits(&time[0..2], 2)?,
        digits(&time[2..4], 2)?,
        digits(&time[4..6], 2)?,
    );
    let mut parts = rest.split('-');
    let pid = parts.next()?;
    if pid.is_empty() || !pid.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if let Some(suffix) = parts.next() {
        if suffix.is_empty()
            || !suffix.bytes().all(|b| b.is_ascii_digit())
            || parts.next().is_some()
        {
            return None;
        }
    }
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }
    Some(days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second)
}

/// Dias desde 1970-01-01 para ano, mês e dia (o inverso de `civil_from_days` de `tla-msg`).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let shifted_month = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hash_is_64_lowercase_hex_characters() {
        assert!(is_hash(&"ab01".repeat(16)));
        for bad in [
            "",
            "ab",
            &"AB01".repeat(16),
            &"g".repeat(64),
            &"a".repeat(63),
            &"a".repeat(65),
        ] {
            assert!(!is_hash(bad), "{bad:?}");
        }
    }

    #[test]
    fn an_id_carries_the_utc_start_and_the_process_number() {
        let taken = |_: &str| false;
        assert_eq!(new_id(1_792_950_146, 4242, &taken), "20261025T174226Z-4242");
        assert_eq!(new_id(0, 1, &taken), "19700101T000000Z-1");
    }

    #[test]
    fn a_name_that_exists_gets_a_numbered_suffix_until_one_is_free() {
        let base = "20261025T174226Z-4242";
        let taken = |name: &str| name == base || name == format!("{base}-1");
        assert_eq!(new_id(1_792_950_146, 4242, &taken), format!("{base}-2"));
    }

    #[test]
    fn the_time_in_the_id_reads_back_as_unix_seconds() {
        assert_eq!(unix_of("20261025T174226Z-4242"), Some(1_792_950_146));
        assert_eq!(unix_of("20261025T174226Z-4242-3"), Some(1_792_950_146));
        assert_eq!(unix_of("19700101T000000Z-1"), Some(0));
        assert_eq!(unix_of("20000229T235959Z-7"), Some(951_868_799));
        let taken = |_: &str| false;
        for seconds in [0, 86_399, 951_868_799, 1_792_950_146, 4_102_444_800] {
            assert_eq!(unix_of(&new_id(seconds, 9, &taken)), Some(seconds));
        }
    }

    #[test]
    fn what_is_not_an_id_is_refused() {
        for bad in [
            "",
            "latest",
            "20261025T174226-4242",
            "20261025T174226Z-",
            "20261025T174226Z-x",
            "20261025T174226Z-1-",
            "20261025T174226Z-1-2-3",
            "20261325T174226Z-1",
            "20261025T254226Z-1",
            "2026102T1742266Z-1",
            "../20261025T174226Z-1",
            "20261025T174226Z-1/x",
        ] {
            assert!(!is_run_id(bad), "{bad:?}");
        }
        assert!(is_run_id("20261025T174226Z-4242"));
    }
}
