//! Os textos que o TLC escreve em volta da verificação: a linha de versão, a linha de início da busca (com os parâmetros da execução e o ambiente) e a de fim, com o tempo gasto.
//!
//! Derivado de `tlc2/TLC.java` (`printWelcome`, `getModelCheckingRuntime`, `convertRuntimeToHumanReadable`, `process`) e `tlc2/output/MP.java` (`TLC_MODE_MC`, `TLC_FINISHED`) do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::time::{SystemTime, UNIX_EPOCH};

use tla_msg::{clock, ec, sink};

use crate::options::FP_POLYNOMIALS;

/// `TLCGlobals.versionOfTLC` e a revisão: o binário reimplementa o comportamento do TLC 2.19, e a
/// linha de versão sai com o mesmo texto do jar (é o formato que o ASB e as ferramentas leem).
pub const VERSION: &str = "Version 2.19 of 08 August 2024 (rev: 5a47802)";

/// `printWelcome`: a linha de versão.
pub fn print_version() {
    sink::print_message(ec::TLC_VERSION, &[VERSION.to_string()]);
}

/// A linha de início da busca em largura (`TLC_MODE_MC`). O ambiente entre parênteses diz a
/// verdade sobre este binário: o sistema (no formato de `os.name` e `os.version` do Java), o
/// próprio `tlc-rs` e as duas estruturas em memória que tomam o lugar do conjunto de impressões
/// digitais e da fila do jar. Não há JVM: a memória gerenciada e a fora do monte aparecem como
/// zero. O número de workers é o pedido na linha de comando (a busca roda com um só).
pub fn print_mode(workers: usize, fp_index: usize, seed: i64) {
    let arch = std::env::consts::ARCH;
    let pid = std::process::id();
    let (os_name, os_version) = operating_system();
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let parameters = model_checking_parameters(
        workers,
        cores,
        (&os_name, &os_version),
        arch,
        seed,
        fp_index,
        pid,
    );
    let plural = &parameters[1];
    sink::print_message_text_with(
        ec::TLC_MODE_MC,
        &format!(
            "Running breadth-first search Model-Checking with fp {fp_index} and seed {seed} with {workers} worker{plural} on {cores} cores with 0MB heap and 0MB offheap memory [pid: {pid}] ({os_name} {os_version} {arch}, tlc-rs {} {arch}, HashFPSet, FifoStateQueue).",
            env!("CARGO_PKG_VERSION"),
        ),
        &parameters,
    );
}

/// A linha de início do `-dfid` (`TLC_MODE_MC_DFS`): a busca em profundidade com aprofundamento
/// iterativo. O jar não diz o conjunto de impressões digitais nem a fila no fim (o DFID usa um
/// conjunto próprio e nenhuma fila), então o ambiente termina no sistema e no binário.
pub fn print_dfs_mode(workers: usize, fp_index: usize, seed: i64) {
    let arch = std::env::consts::ARCH;
    let pid = std::process::id();
    let (os_name, os_version) = operating_system();
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let parameters = model_checking_parameters(
        workers,
        cores,
        (&os_name, &os_version),
        arch,
        seed,
        fp_index,
        pid,
    );
    let plural = &parameters[1];
    sink::print_message_text_with(
        ec::TLC_MODE_MC_DFS,
        &format!(
            "Running depth-first search Model-Checking with fp {fp_index} and seed {seed} with {workers} worker{plural} on {cores} cores with 0MB heap and 0MB offheap memory [pid: {pid}] ({os_name} {os_version} {arch}, tlc-rs {} {arch}).",
            env!("CARGO_PKG_VERSION"),
        ),
        &parameters,
    );
}

/// Os 16 parâmetros do `getModelCheckingRuntime` do jar, na ordem: workers, plural, cores, sistema,
/// versão do sistema, arquitetura, fornecedor/versão/arquitetura da JVM, o monte e o fora do monte
/// (zero aqui), semente, fp, pid e as duas estruturas. O rastro do `-debug` os ecoa.
fn model_checking_parameters(
    workers: usize,
    cores: usize,
    system: (&str, &str),
    arch: &str,
    seed: i64,
    fp_index: usize,
    pid: u32,
) -> Vec<String> {
    let (os_name, os_version) = system;
    vec![
        workers.to_string(),
        (if workers == 1 { "" } else { "s" }).to_string(),
        cores.to_string(),
        os_name.to_string(),
        os_version.to_string(),
        arch.to_string(),
        "tlc-rs".to_string(),
        env!("CARGO_PKG_VERSION").to_string(),
        arch.to_string(),
        "0".to_string(),
        "0".to_string(),
        seed.to_string(),
        fp_index.to_string(),
        pid.to_string(),
        "HashFPSet".to_string(),
        "FifoStateQueue".to_string(),
    ]
}

/// A linha de início do simulador (`TLC_MODE_SIMU`): `Running Random Simulation with seed <n> with
/// <w> worker(s) on ...`. O jar mostra o ambiente; aqui ele diz a verdade sobre este binário, como
/// na linha da busca em largura (memória gerenciada e fora do monte zero, porque não há JVM).
pub fn print_simulation_mode(workers: usize, seed: i64) {
    let arch = std::env::consts::ARCH;
    let pid = std::process::id();
    let (os_name, os_version) = operating_system();
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let plural = if workers == 1 { "" } else { "s" };
    let parameters = vec![
        seed.to_string(),
        workers.to_string(),
        plural.to_string(),
        cores.to_string(),
        os_name.clone(),
        os_version.clone(),
        arch.to_string(),
        "tlc-rs".to_string(),
        env!("CARGO_PKG_VERSION").to_string(),
        arch.to_string(),
        "0".to_string(),
        "0".to_string(),
        pid.to_string(),
    ];
    sink::print_message_text_with(
        ec::TLC_MODE_SIMU,
        &format!(
            "Running Random Simulation with seed {seed} with {workers} worker{plural} on {cores} cores with 0MB heap and 0MB offheap memory [pid: {pid}] ({os_name} {os_version} {arch}, tlc-rs {} {arch}).",
            env!("CARGO_PKG_VERSION"),
        ),
        &parameters,
    );
}

/// `os.name` e `os.version` como o Java os escreve: `Mac OS X` e a versão do produto no macOS,
/// `Linux` e a versão do núcleo no Linux; o que não se consegue ler fica `unknown`.
fn operating_system() -> (String, String) {
    match std::env::consts::OS {
        "macos" => (
            "Mac OS X".to_string(),
            std::fs::read_to_string("/System/Library/CoreServices/SystemVersion.plist")
                .ok()
                .and_then(|text| product_version(&text))
                .unwrap_or_else(|| "unknown".to_string()),
        ),
        "linux" => (
            "Linux".to_string(),
            std::fs::read_to_string("/proc/sys/kernel/osrelease")
                .map(|text| text.trim().to_string())
                .unwrap_or_else(|_| "unknown".to_string()),
        ),
        "windows" => ("Windows".to_string(), "unknown".to_string()),
        other => (other.to_string(), "unknown".to_string()),
    }
}

/// O `ProductVersion` de um `SystemVersion.plist` (o texto do `<string>` depois da chave).
fn product_version(plist: &str) -> Option<String> {
    let after = plist.split_once("<key>ProductVersion</key>")?.1;
    let value = after.split_once("<string>")?.1.split_once("</string>")?.0;
    Some(value.trim().to_string())
}

/// `TLC_FINISHED`: `Finished in <tempo> at (<hora>)`. No modo `-tool` o tempo sai em
/// milissegundos (`TLC.java:1130`).
pub fn print_finished(elapsed_ms: u128) {
    let time = if sink::tool() {
        format!("{elapsed_ms}ms")
    } else {
        human_readable(elapsed_ms)
    };
    sink::print_message_text_with(
        ec::TLC_FINISHED,
        &format!("Finished in {time} at ({})", clock::now()),
        std::slice::from_ref(&time),
    );
}

/// `convertRuntimeToHumanReadable`: o tempo com a unidade e sem as partes que não importam, em UTC
/// (`SimpleDateFormat` com os padrões do jar).
pub fn human_readable(runtime_ms: u128) -> String {
    const SECOND: u128 = 1000;
    const MINUTE: u128 = 60 * SECOND;
    const HOUR: u128 = 60 * MINUTE;
    const DAY: u128 = 24 * HOUR;
    if runtime_ms > DAY {
        // `D'd' HH'h'` sobre `runtime - 1 dia` lido como instante desde 1970: o dia do ano é o
        // número de dias inteiros mais um.
        let shifted = runtime_ms - DAY;
        let day_of_year = day_of_year_1970(shifted / DAY);
        return format!("{day_of_year}d {:02}h", shifted % DAY / HOUR);
    }
    if runtime_ms > HOUR {
        return format!(
            "{:02}h {:02}min",
            runtime_ms / HOUR % 24,
            runtime_ms % HOUR / MINUTE
        );
    }
    if runtime_ms > MINUTE {
        return format!(
            "{:02}min {:02}s",
            runtime_ms / MINUTE % 60,
            runtime_ms % MINUTE / SECOND
        );
    }
    format!("{:02}s", runtime_ms / SECOND % 60)
}

/// O dia do ano (`D` do `SimpleDateFormat`) de `days` dias depois de 1970-01-01.
fn day_of_year_1970(days: u128) -> u128 {
    let mut remaining = days;
    let mut year = 1970;
    loop {
        let length = if is_leap(year) { 366 } else { 365 };
        if remaining < length {
            return remaining + 1;
        }
        remaining -= length;
        year += 1;
    }
}

fn is_leap(year: u128) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// Um número aleatório de 64 bits para o `-fp` e a `-seed` que a linha de comando não deu. O jar
/// os sorteia; aqui vêm do relógio e do número do processo, passados por um embaralhador
/// (SplitMix64), sem crate externa.
pub fn random_u64() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos() as u64);
    let mut state = nanos ^ u64::from(std::process::id()).rotate_left(32);
    state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut mixed = state;
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^ (mixed >> 31)
}

/// O índice de `-fp` sorteado, dentro da tabela de polinômios.
pub fn random_fp_index() -> usize {
    (random_u64() % FP_POLYNOMIALS as u64) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_runtime_is_shown_with_the_unit_and_without_the_irrelevant_parts() {
        assert_eq!(human_readable(0), "00s");
        assert_eq!(human_readable(999), "00s");
        assert_eq!(human_readable(59_000), "59s");
        assert_eq!(human_readable(61_000), "01min 01s");
        assert_eq!(human_readable(3_599_000), "59min 59s");
        assert_eq!(human_readable(3_700_000), "01h 01min");
        assert_eq!(human_readable(90_000_000), "1d 01h", "25 horas");
        // O dia é o do ano de `runtime - 1 dia` lido como instante: 48 horas dão o dia 2.
        assert_eq!(human_readable(2 * 86_400_000), "2d 00h", "48 horas");
        assert_eq!(human_readable(3 * 86_400_000 + 5 * 3_600_000), "3d 05h");
    }

    #[test]
    fn the_version_and_mode_lines_have_the_format_of_the_jar() {
        sink::reset();
        print_version();
        print_mode(1, 7, -3);
        print_mode(3, 7, -3);
        print_finished(1500);
        let lines = sink::take();
        assert_eq!(
            lines[0],
            "TLC2 Version 2.19 of 08 August 2024 (rev: 5a47802)"
        );
        assert!(lines[1].starts_with(
            "Running breadth-first search Model-Checking with fp 7 and seed -3 with 1 worker on "
        ));
        assert!(lines[1].contains(" cores with 0MB heap and 0MB offheap memory [pid: "));
        assert!(
            lines[1].ends_with(", HashFPSet, FifoStateQueue)."),
            "{}",
            lines[1]
        );
        assert!(lines[2].contains(" with 3 workers on "), "{}", lines[2]);
        assert!(lines[3].starts_with("Finished in 01s at ("), "{}", lines[3]);
    }

    #[test]
    fn the_dfs_mode_line_ends_at_the_system_and_has_no_fp_set_or_queue() {
        sink::reset();
        print_dfs_mode(1, 0, 1);
        let mut lines = sink::take();
        let line = lines.remove(0);
        assert!(
            line.starts_with(
                "Running depth-first search Model-Checking with fp 0 and seed 1 with 1 worker on "
            ),
            "{line}"
        );
        assert!(line.contains(" cores with 0MB heap and 0MB offheap memory [pid: "));
        assert!(line.contains(", tlc-rs ") && line.ends_with(")."), "{line}");
        assert!(!line.contains("HashFPSet") && !line.contains("FifoStateQueue"));
    }

    #[test]
    fn the_product_version_comes_from_the_plist_key() {
        let plist = "<dict>\n<key>ProductName</key>\n<string>macOS</string>\n<key>ProductVersion</key>\n<string>26.6.2</string>\n</dict>";
        assert_eq!(product_version(plist).as_deref(), Some("26.6.2"));
        assert_eq!(product_version("<dict></dict>"), None);
    }

    #[test]
    fn the_random_choices_stay_in_range() {
        for _ in 0..50 {
            assert!(random_fp_index() < FP_POLYNOMIALS);
        }
    }
}
