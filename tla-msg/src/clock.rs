//! A hora que o TLC escreve nas mensagens (`MP.now()`): `yyyy-MM-dd HH:mm:ss` na hora local da máquina.
//!
//! Derivado de `tlc2/output/MP.java` (`now`) do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.
//!
//! Sem crate externa (decisão D9), a diferença para a hora de Greenwich vem do próprio sistema: uma
//! única chamada a `localtime_r` da libc que o Rust já liga, isolada em `local_offset_seconds`. Fora
//! dos sistemas Unix de 64 bits a hora sai em Greenwich, e isso fica registrado como limite no vault.

use std::time::{SystemTime, UNIX_EPOCH};

/// `MP.now()`: o instante de agora.
pub fn now() -> String {
    format_local(unix_seconds_now())
}

/// O instante `seconds` (segundos desde 1970 em Greenwich) na hora local, no formato do TLC.
pub fn format_local(seconds: i64) -> String {
    format_civil(seconds + local_offset_seconds(seconds))
}

fn unix_seconds_now() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_secs() as i64,
        Err(before) => -(before.duration().as_secs() as i64),
    }
}

/// `seconds` segundos desde 1970 lidos como data e hora civis, sem fuso: `yyyy-MM-dd HH:mm:ss`.
/// O calendário é o gregoriano proléptico (o `SimpleDateFormat` do jar usa o juliano antes de
/// 1582, e isso não importa para a hora de agora).
pub fn format_civil(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let second_of_day = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}",
        second_of_day / 3600,
        second_of_day % 3600 / 60,
        second_of_day % 60
    )
}

/// Dias desde 1970-01-01 para ano, mês e dia (algoritmo de Howard Hinnant, `civil_from_days`).
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// A diferença da hora local para Greenwich, em segundos, no instante dado.
#[cfg(all(unix, target_pointer_width = "64"))]
fn local_offset_seconds(seconds: i64) -> i64 {
    use std::os::raw::{c_char, c_int};

    /// `struct tm` como a libc de macOS e de Linux (glibc e musl) a declara em 64 bits.
    #[repr(C)]
    struct Tm {
        tm_sec: c_int,
        tm_min: c_int,
        tm_hour: c_int,
        tm_mday: c_int,
        tm_mon: c_int,
        tm_year: c_int,
        tm_wday: c_int,
        tm_yday: c_int,
        tm_isdst: c_int,
        /// `long`, que nos Unix de 64 bits é de 64 bits.
        tm_gmtoff: i64,
        tm_zone: *const c_char,
    }

    extern "C" {
        fn localtime_r(timep: *const i64, result: *mut Tm) -> *mut Tm;
    }

    let mut broken_down = Tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: std::ptr::null(),
    };
    // SAFETY: `localtime_r` só lê `seconds` e escreve em `broken_down`, que tem o tamanho e o
    // alinhamento do `struct tm` do sistema; os dois ponteiros valem durante a chamada, e a
    // função devolve nulo se não conseguir converter.
    let converted = unsafe { localtime_r(&seconds, &mut broken_down) };
    if converted.is_null() {
        panic!("localtime_r não conseguiu converter o instante {seconds}");
    }
    broken_down.tm_gmtoff
}

#[cfg(not(all(unix, target_pointer_width = "64")))]
fn local_offset_seconds(_seconds: i64) -> i64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_time_follows_the_gregorian_calendar() {
        assert_eq!(format_civil(0), "1970-01-01 00:00:00");
        assert_eq!(format_civil(-1), "1969-12-31 23:59:59");
        assert_eq!(format_civil(951_868_799), "2000-02-29 23:59:59");
        assert_eq!(format_civil(1_792_950_146), "2026-10-25 17:42:26");
    }

    #[test]
    fn the_local_time_has_the_format_of_the_jar_and_a_plausible_offset() {
        let text = format_local(1_792_950_146);
        let bytes = text.as_bytes();
        assert_eq!(bytes.len(), 19, "{text}");
        for (at, expected) in [(4, b'-'), (7, b'-'), (10, b' '), (13, b':'), (16, b':')] {
            assert_eq!(bytes[at], expected, "{text}");
        }
        assert!(local_offset_seconds(1_792_950_146).abs() <= 14 * 3600);
        assert_eq!(now().len(), 19);
    }
}
