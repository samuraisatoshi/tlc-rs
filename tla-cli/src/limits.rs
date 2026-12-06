//! A leitura dos limites de execução do card CD-TLARS-019: as opções `--tlcrs-max-*` e as variáveis `TLCRS_MAX_*`, com os formatos de duração e de tamanho. É um recurso novo do tla-rs (o `tlc2.TLC` não tem limites), opcional e desligado por padrão; a opção vale mais que a variável.
//!
//! Os erros saem no formato dos erros de uso do jar (`Error: ... required. But encountered X`).

use std::path::Path;

use tla_msg::limits::{Kind, Settings};

/// O maior tempo aceito: 365 dias, em segundos.
pub const MAX_SECONDS: u64 = 365 * 86_400;
/// O maior tamanho aceito: 1 TiB.
pub const MAX_BYTES: u64 = 1 << 40;

const KINDS: [Kind; 4] = [Kind::Time, Kind::Output, Kind::Memory, Kind::Disk];

pub fn option_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Time => "--tlcrs-max-time",
        Kind::Output => "--tlcrs-max-output",
        Kind::Memory => "--tlcrs-max-memory",
        Kind::Disk => "--tlcrs-max-disk",
        Kind::Client | Kind::Pause => "",
    }
}

pub fn variable_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Time => "TLCRS_MAX_TIME",
        Kind::Output => "TLCRS_MAX_OUTPUT",
        Kind::Memory => "TLCRS_MAX_MEMORY",
        Kind::Disk => "TLCRS_MAX_DISK",
        Kind::Client | Kind::Pause => "",
    }
}

/// O que a linha de comando e o ambiente pedem: os limites e, para o disco, o percentual do espaço
/// livre, que só vira bytes quando a pasta é conhecida (`resolve`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Requested {
    pub settings: Settings,
    pub disk_percent: Option<u8>,
}

#[cfg(test)]
impl Requested {
    /// Algum limite foi pedido? (Os testes perguntam; o programa só segue o que `resolve` devolve.)
    pub fn any(&self) -> bool {
        self.settings.any() || self.disk_percent.is_some()
    }
}

/// O limite que uma opção da linha de comando fixa (`--tlcrs-max-time`, sem o valor).
pub fn kind_of_option(option: &str) -> Option<Kind> {
    KINDS.into_iter().find(|kind| option_name(*kind) == option)
}

/// Quem pediu o limite: a opção ou a variável (a mensagem de erro cita o nome certo).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Option,
    Variable,
}

fn source_name(kind: Kind, source: Source) -> &'static str {
    match source {
        Source::Option => option_name(kind),
        Source::Variable => variable_name(kind),
    }
}

/// O erro de uso quando a opção vem sem valor.
pub fn missing_value(kind: Kind) -> String {
    if kind == Kind::Disk {
        return format!(
            "Error: expect a size such as 512MiB, 2GiB or a number of bytes, or a percentage of the free disk space such as 20%, for {} option.",
            option_name(kind)
        );
    }
    let (what, example) = describe(kind);
    format!(
        "Error: expect {what} such as {example} for {} option.",
        option_name(kind)
    )
}

/// O formato esperado de um limite, para as mensagens de erro.
fn describe(kind: Kind) -> (&'static str, &'static str) {
    match kind {
        Kind::Time => ("a duration", "90s, 10m, 2h or 1d"),
        _ => ("a size", "512MiB, 2GiB or a number of bytes"),
    }
}

/// Lê o valor de um limite e o guarda em `requested`. O último pedido do mesmo limite vale; no
/// disco, o valor em bytes e o percentual do espaço livre se substituem.
pub fn apply(
    requested: &mut Requested,
    kind: Kind,
    text: &str,
    source: Source,
) -> Result<(), String> {
    let settings = &mut requested.settings;
    let invalid = || {
        if kind == Kind::Disk {
            return format!(
                "Error: a size (from 1 byte to 1 TiB, such as 512MiB, 2GiB or a number of bytes) or a percentage of the free disk space (from 1% to 100%, such as 20%) required for {}. But encountered {text}",
                source_name(kind, source)
            );
        }
        let (what, example) = describe(kind);
        let range = match kind {
            Kind::Time => "from 1 second to 365 days",
            _ => "from 1 byte to 1 TiB",
        };
        format!(
            "Error: {what} ({range}, such as {example}) required for {}. But encountered {text}",
            source_name(kind, source)
        )
    };
    match kind {
        Kind::Time => settings.time_seconds = Some(parse_duration(text).ok_or_else(invalid)?),
        Kind::Output => settings.output_bytes = Some(parse_size(text).ok_or_else(invalid)?),
        Kind::Memory => settings.memory_bytes = Some(parse_size(text).ok_or_else(invalid)?),
        Kind::Disk => match text.strip_suffix('%') {
            Some(digits) => {
                requested.disk_percent = Some(parse_percent(digits).ok_or_else(invalid)?);
                settings.disk_bytes = None;
            }
            None => {
                settings.disk_bytes = Some(parse_size(text).ok_or_else(invalid)?);
                requested.disk_percent = None;
            }
        },
        Kind::Client | Kind::Pause => {}
    }
    Ok(())
}

/// Completa o que a linha de comando não pediu com as variáveis de ambiente. Uma variável vazia
/// conta como não definida; só se lê a variável de um limite que a opção não fixou, e uma variável
/// inválida desse limite é erro de uso.
pub fn fill_from_environment(
    requested: &mut Requested,
    lookup: &dyn Fn(&str) -> Option<String>,
) -> Result<(), String> {
    for kind in KINDS {
        if is_set(requested, kind) {
            continue;
        }
        let Some(text) = lookup(variable_name(kind)).filter(|text| !text.is_empty()) else {
            continue;
        };
        apply(requested, kind, &text, Source::Variable)?;
    }
    Ok(())
}

fn is_set(requested: &Requested, kind: Kind) -> bool {
    let settings = &requested.settings;
    match kind {
        Kind::Time => settings.time_seconds.is_some(),
        Kind::Output => settings.output_bytes.is_some(),
        Kind::Memory => settings.memory_bytes.is_some(),
        Kind::Disk => settings.disk_bytes.is_some() || requested.disk_percent.is_some(),
        Kind::Client | Kind::Pause => false,
    }
}

/// Fixa os limites: o percentual do espaço livre vira bytes agora, medindo o disco de `folder`
/// uma única vez com `measure`. Sem percentual, `measure` não é chamada. Um percentual que dá zero
/// bytes ou um disco que não se consegue medir é erro de uso: nunca se segue sem limite em silêncio.
pub fn resolve(
    requested: &Requested,
    folder: &Path,
    measure: &dyn Fn(&Path) -> Result<u64, String>,
) -> Result<Settings, String> {
    let mut settings = requested.settings;
    let Some(percent) = requested.disk_percent else {
        return Ok(settings);
    };
    let free = measure(folder).map_err(|reason| {
        format!(
            "Error: cannot read the free disk space of {} to apply {percent}% as the disk limit: {reason}",
            folder.display()
        )
    })?;
    let bytes = u64::try_from(u128::from(free) * u128::from(percent) / 100)
        .expect("uma fração do espaço livre cabe em 64 bits");
    if bytes == 0 {
        return Err(format!(
            "Error: {percent}% of the free disk space of {} ({free} bytes) is zero bytes, too little for a disk limit.",
            folder.display()
        ));
    }
    settings.disk_bytes = Some(bytes);
    Ok(settings)
}

/// Um percentual do espaço livre, sem o `%`: de 1 a 100, só algarismos.
pub fn parse_percent(digits: &str) -> Option<u8> {
    if digits.is_empty() || digits.len() > 3 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let value: u8 = digits.parse().ok()?;
    (1..=100).contains(&value).then_some(value)
}

/// Uma duração: algarismos e, depois, `s`, `m`, `h` ou `d` (sem a unidade, segundos). De 1 segundo
/// a 365 dias.
pub fn parse_duration(text: &str) -> Option<u64> {
    let (digits, unit) = split_unit(text, &[("s", 1), ("m", 60), ("h", 3600), ("d", 86_400)], 1)?;
    let seconds = digits.checked_mul(unit)?;
    (1..=MAX_SECONDS).contains(&seconds).then_some(seconds)
}

/// Um tamanho: algarismos e, depois, `B`, `KiB`, `MiB`, `GiB` ou `TiB` (sem a unidade, bytes). De
/// 1 byte a 1 TiB.
pub fn parse_size(text: &str) -> Option<u64> {
    let units = [
        ("TiB", 1 << 40),
        ("GiB", 1 << 30),
        ("MiB", 1 << 20),
        ("KiB", 1 << 10),
        ("B", 1),
    ];
    let (digits, unit) = split_unit(text, &units, 1)?;
    let bytes = digits.checked_mul(unit)?;
    (1..=MAX_BYTES).contains(&bytes).then_some(bytes)
}

/// Separa os algarismos da unidade. Sem unidade vale `default`; sinal, espaço, ponto decimal e
/// unidade desconhecida recusam.
fn split_unit(text: &str, units: &[(&str, u64)], default: u64) -> Option<(u64, u64)> {
    let digits_end = text
        .bytes()
        .position(|byte| !byte.is_ascii_digit())
        .unwrap_or(text.len());
    let (digits, suffix) = text.split_at(digits_end);
    if digits.is_empty() {
        return None;
    }
    let unit = if suffix.is_empty() {
        default
    } else {
        units.iter().find(|(name, _)| *name == suffix)?.1
    };
    Some((digits.parse().ok()?, unit))
}

#[cfg(test)]
mod tests;
