//! O comando `--tlcrs-runs` (card CD-TLARS-020): listar o histórico, mostrar uma execução e limpar por hash, por execução, por idade ou tudo. A saída é texto para agents: tabelas em TSV com cabeçalho, uma linha por execução, e linhas de resumo que começam com `#`.
//!
//! `list [<hash>] [--limit N]`; `show <hash> [<execução>] [--stdout | --stderr]`; `clean (--hash <hash> | --run <execução> | --older-than <duração> | --all) [--dry-run]`; e `--tlcrs-home <pasta>` em qualquer lugar. Um hash se dá inteiro ou por um prefixo único de pelo menos 4 caracteres.

use super::home::Home;
use super::id::{is_run_id, unix_of};
use super::runs::{remove_incomplete, remove_saved, scan, InProgress, Saved, Scan};

/// Quantas execuções `list` mostra se `--limit` não diz.
const DEFAULT_LIMIT: usize = 50;
/// O menor prefixo de hash aceito.
const MIN_PREFIX: usize = 4;
/// Quantos caracteres do hash a tabela mostra.
pub(super) const SHOWN_HASH: usize = 12;

/// O que `clean` apaga.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selector {
    Hash(String),
    Run(String),
    /// Mais velhas que tantos segundos (contados do início da execução).
    OlderThan(u64),
    All,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    List {
        hash: Option<String>,
        limit: usize,
    },
    Show {
        hash: String,
        run: Option<String>,
        stream: Option<Stream>,
    },
    Clean {
        selector: Selector,
        dry_run: bool,
    },
    Live(super::live_cmd::LiveCommand),
}

/// Qual arquivo guardado `show` imprime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Stdout,
    Stderr,
}

/// O comando lido e a pasta pedida na linha (se foi).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed {
    pub command: Command,
    pub home: Option<String>,
}

/// O que o comando devolve: as linhas a imprimir e se tudo o que foi pedido foi feito.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub lines: Vec<String>,
    /// `false` se algo pedido foi recusado (uma execução em andamento nomeada, uma ligação).
    pub complete: bool,
}

fn usage(message: impl Into<String>) -> String {
    format!("Error: {}", message.into())
}

/// Lê o que vem depois de `--tlcrs-runs`.
pub fn parse(args: &[String]) -> Result<Parsed, String> {
    let Some((name, rest)) = args.split_first() else {
        return Err(usage(
            "expect list, show, summary, query, stop, pause, watch or clean after --tlcrs-runs (see: tlc-rs --tlcrs-runs -h)",
        ));
    };
    let mut home = None;
    let mut words: Vec<&str> = Vec::new();
    let mut flags: Vec<(&str, Option<&str>)> = Vec::new();
    let mut iter = rest.iter().map(String::as_str);
    while let Some(arg) = iter.next() {
        match arg {
            "--tlcrs-home" => {
                home = Some(
                    iter.next()
                        .ok_or_else(|| usage("expect a folder for the --tlcrs-home option."))?
                        .to_string(),
                );
            }
            "--limit" | "--hash" | "--run" | "--older-than" => {
                let value = iter
                    .next()
                    .ok_or_else(|| usage(format!("expect a value for the {arg} option.")))?;
                flags.push((arg, Some(value)));
            }
            "--stdout" | "--stderr" | "--dry-run" | "--all" | "--once" => flags.push((arg, None)),
            other if other.starts_with("--") => {
                return Err(usage(format!(
                    "unrecognized option for --tlcrs-runs {name}: {other}"
                )));
            }
            other => words.push(other),
        }
    }
    let command = match name.as_str() {
        "list" => list_command(&words, &flags)?,
        "show" => show_command(&words, &flags)?,
        "clean" => clean_command(&words, &flags)?,
        other => match super::live_cmd::parse_subcommand(other, &words, &flags)? {
            Some(cmd) => Command::Live(cmd),
            None => {
                return Err(usage(format!(
                    "unknown command {other} for --tlcrs-runs: use list, show, clean, query, summary, stop, pause or watch"
                )))
            }
        },
    };
    Ok(Parsed { command, home })
}

fn only_flags(name: &str, flags: &[(&str, Option<&str>)], allowed: &[&str]) -> Result<(), String> {
    match flags.iter().find(|(flag, _)| !allowed.contains(flag)) {
        Some((flag, _)) => Err(usage(format!(
            "{flag} does not apply to --tlcrs-runs {name}"
        ))),
        None => Ok(()),
    }
}

fn list_command(words: &[&str], flags: &[(&str, Option<&str>)]) -> Result<Command, String> {
    only_flags("list", flags, &["--limit"])?;
    if words.len() > 1 {
        return Err(usage("--tlcrs-runs list takes at most one hash"));
    }
    let limit = match flags.iter().rev().find(|(flag, _)| *flag == "--limit") {
        None => DEFAULT_LIMIT,
        Some((_, value)) => {
            let text = value.unwrap_or_default();
            match text.parse::<usize>() {
                Ok(limit) if limit >= 1 => limit,
                _ => {
                    return Err(usage(format!(
                        "a number of runs (1 or more) required for --limit. But encountered {text}"
                    )))
                }
            }
        }
    };
    Ok(Command::List {
        hash: words.first().map(|word| word.to_string()),
        limit,
    })
}

fn show_command(words: &[&str], flags: &[(&str, Option<&str>)]) -> Result<Command, String> {
    only_flags("show", flags, &["--stdout", "--stderr"])?;
    let (hash, run) = match words {
        [hash] => (hash.to_string(), None),
        [hash, run] => (hash.to_string(), Some(run.to_string())),
        _ => {
            return Err(usage(
                "--tlcrs-runs show takes a hash and, optionally, a run",
            ))
        }
    };
    let wants = |name: &str| flags.iter().any(|(flag, _)| *flag == name);
    let stream = match (wants("--stdout"), wants("--stderr")) {
        (true, true) => return Err(usage("--stdout and --stderr cannot be asked together")),
        (true, false) => Some(Stream::Stdout),
        (false, true) => Some(Stream::Stderr),
        (false, false) => None,
    };
    Ok(Command::Show { hash, run, stream })
}

fn clean_command(words: &[&str], flags: &[(&str, Option<&str>)]) -> Result<Command, String> {
    only_flags(
        "clean",
        flags,
        &["--hash", "--run", "--older-than", "--all", "--dry-run"],
    )?;
    if !words.is_empty() {
        return Err(usage(format!(
            "--tlcrs-runs clean takes no bare argument ({}); name what to remove with --hash, --run, --older-than or --all",
            words[0]
        )));
    }
    let mut selectors: Vec<Selector> = Vec::new();
    for (flag, value) in flags {
        let value = value.unwrap_or_default();
        match *flag {
            "--hash" => selectors.push(Selector::Hash(value.to_string())),
            "--run" => selectors.push(Selector::Run(value.to_string())),
            "--older-than" => {
                let seconds = crate::limits::parse_duration(value).ok_or_else(|| {
                    usage(format!(
                        "a duration (from 1 second to 365 days, such as 90s, 10m, 2h or 1d) required for --older-than. But encountered {value}"
                    ))
                })?;
                selectors.push(Selector::OlderThan(seconds));
            }
            "--all" => selectors.push(Selector::All),
            _ => {}
        }
    }
    let [selector] = &selectors[..] else {
        return Err(usage(
            "--tlcrs-runs clean needs exactly one of --hash, --run, --older-than or --all",
        ));
    };
    let dry_run = flags.iter().any(|(flag, _)| *flag == "--dry-run");
    Ok(Command::Clean {
        selector: selector.clone(),
        dry_run,
    })
}

/// Roda o comando sobre a pasta gerenciada. `now_unix` é o instante de agora (para a idade).
pub fn execute(home: &Home, command: &Command, now_unix: i64) -> Result<Report, String> {
    let found = scan(home).map_err(usage)?;
    match command {
        Command::List { hash, limit } => list(&found, hash.as_deref(), *limit),
        Command::Show { hash, run, stream } => show(&found, hash, run.as_deref(), *stream),
        Command::Clean { selector, dry_run } => clean(home, &found, selector, *dry_run, now_unix),
        Command::Live(cmd) => super::live_cmd::execute(home, &found, cmd),
    }
}

pub(super) fn resolve_hash(prefix: &str, found: &Scan) -> Result<String, String> {
    if prefix.len() < MIN_PREFIX
        || prefix.len() > 64
        || !prefix
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(usage(format!(
            "a hash or a prefix of at least {MIN_PREFIX} lowercase hexadecimal characters required. But encountered {prefix}"
        )));
    }
    let mut hashes: Vec<&str> = found.saved.iter().map(|run| run.hash.as_str()).collect();
    hashes.sort_unstable();
    hashes.dedup();
    let matching: Vec<&str> = hashes
        .into_iter()
        .filter(|hash| hash.starts_with(prefix))
        .collect();
    match matching[..] {
        [one] => Ok(one.to_string()),
        [] => Err(usage(format!(
            "no saved run has a hash that starts with {prefix}"
        ))),
        _ => Err(usage(format!(
            "the hash prefix {prefix} is ambiguous; it matches: {}",
            matching
                .iter()
                .map(|h| &h[..SHOWN_HASH])
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}

fn started_of(id: &str) -> String {
    unix_of(id).map_or_else(|| "-".to_string(), tla_msg::clock::format_civil)
}

const LIST_HEADER: &str = "hash\trun\tstarted\texit\toutcome\tduration_ms\tbytes\tspec";

fn list(found: &Scan, hash: Option<&str>, limit: usize) -> Result<Report, String> {
    let filter = hash.map(|prefix| resolve_hash(prefix, found)).transpose()?;
    let mut lines = vec![LIST_HEADER.to_string()];
    if filter.is_none() {
        for run in &found.running {
            lines.push(format!(
                "-\t{}\t{}\t-\trunning\t-\t-\t-",
                run.id,
                started_of(&run.id)
            ));
        }
        for run in &found.incomplete {
            lines.push(format!(
                "-\t{}\t{}\t-\tincomplete\t-\t-\t-",
                run.id,
                started_of(&run.id)
            ));
        }
    }
    let chosen: Vec<&Saved> = found
        .saved
        .iter()
        .rev()
        .filter(|run| filter.as_ref().is_none_or(|hash| &run.hash == hash))
        .collect();
    for run in chosen.iter().take(limit) {
        let meta = &run.meta;
        let field = |key: &str| meta.get(key).unwrap_or("-").to_string();
        lines.push(format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            &run.hash[..SHOWN_HASH],
            run.id,
            field("started"),
            field("exit"),
            field("outcome"),
            field("duration_ms"),
            field("bytes"),
            field("spec"),
        ));
    }
    if chosen.len() > limit {
        lines.push(format!(
            "# {} more runs not shown; use --limit to see them",
            chosen.len() - limit
        ));
    }
    for problem in &found.problems {
        lines.push(format!("# problem: {problem}"));
    }
    Ok(Report {
        lines,
        complete: true,
    })
}

fn show(
    found: &Scan,
    prefix: &str,
    run: Option<&str>,
    stream: Option<Stream>,
) -> Result<Report, String> {
    let hash = resolve_hash(prefix, found)?;
    let of_hash: Vec<&Saved> = found.saved.iter().filter(|r| r.hash == hash).collect();
    let chosen = match run {
        None => of_hash.last().copied(),
        Some(id) => of_hash.iter().copied().find(|r| r.id == id),
    };
    let Some(chosen) = chosen else {
        return Err(usage(format!(
            "no run {} in hash {}",
            run.unwrap_or("(latest)"),
            &hash[..SHOWN_HASH]
        )));
    };
    let lines = match stream {
        None => {
            let mut lines = vec![format!("dir\t{}", chosen.dir.display())];
            lines.extend(chosen.meta.render().lines().map(str::to_string));
            lines
        }
        Some(which) => {
            let name = match which {
                Stream::Stdout => "stdout.txt",
                Stream::Stderr => "stderr.txt",
            };
            let text = std::fs::read_to_string(chosen.dir.join(name))
                .map_err(|e| usage(format!("cannot read {name} of {}: {e}", chosen.id)))?;
            text.lines().map(str::to_string).collect()
        }
    };
    Ok(Report {
        lines,
        complete: true,
    })
}

fn clean(
    home: &Home,
    found: &Scan,
    selector: &Selector,
    dry_run: bool,
    now_unix: i64,
) -> Result<Report, String> {
    let older =
        |id: &str, seconds: u64| unix_of(id).is_some_and(|t| now_unix - t >= seconds as i64);
    let (saved, incomplete, running): (Vec<&Saved>, Vec<&InProgress>, Vec<&InProgress>) =
        match selector {
            Selector::Hash(prefix) => {
                let hash = resolve_hash(prefix, found)?;
                let saved = found.saved.iter().filter(|run| run.hash == hash).collect();
                (saved, Vec::new(), Vec::new())
            }
            Selector::Run(id) => {
                if !is_run_id(id) {
                    return Err(usage(format!(
                        "a run identifier required for --run. But encountered {id}"
                    )));
                }
                let saved: Vec<&Saved> = found.saved.iter().filter(|run| &run.id == id).collect();
                let incomplete: Vec<&InProgress> = found
                    .incomplete
                    .iter()
                    .filter(|run| &run.id == id)
                    .collect();
                let running: Vec<&InProgress> =
                    found.running.iter().filter(|run| &run.id == id).collect();
                if saved.is_empty() && incomplete.is_empty() && running.is_empty() {
                    return Err(usage(format!("no run {id} in the history")));
                }
                (saved, incomplete, running)
            }
            Selector::OlderThan(seconds) => (
                found
                    .saved
                    .iter()
                    .filter(|run| older(&run.id, *seconds))
                    .collect(),
                found
                    .incomplete
                    .iter()
                    .filter(|run| older(&run.id, *seconds))
                    .collect(),
                Vec::new(),
            ),
            Selector::All => (
                found.saved.iter().collect(),
                found.incomplete.iter().collect(),
                Vec::new(),
            ),
        };
    let skipped_running: Vec<&InProgress> = match selector {
        Selector::All => found.running.iter().collect(),
        Selector::OlderThan(seconds) => found
            .running
            .iter()
            .filter(|run| older(&run.id, *seconds))
            .collect(),
        _ => Vec::new(),
    };
    let verb = if dry_run { "would remove" } else { "removed" };
    let mut lines = Vec::new();
    let (mut count, mut bytes, mut complete) = (0usize, 0u64, true);
    for run in saved {
        let label = format!("{}/{}", &run.hash[..SHOWN_HASH], run.id);
        let outcome = if dry_run {
            super::runs::checked_size(&run.dir)
        } else {
            remove_saved(home, run)
        };
        match outcome {
            Ok(size) => {
                lines.push(format!("{verb}\t{label}\t{size}"));
                count += 1;
                bytes += size;
            }
            Err(problem) => {
                lines.push(format!("refused\t{label}\t{problem}"));
                complete = false;
            }
        }
    }
    for run in incomplete {
        let outcome = if dry_run {
            super::runs::checked_size(&run.dir)
        } else {
            remove_incomplete(home, run)
        };
        match outcome {
            Ok(size) => {
                lines.push(format!("{verb}\tincomplete/{}\t{size}", run.id));
                count += 1;
                bytes += size;
            }
            Err(problem) => {
                lines.push(format!("refused\tincomplete/{}\t{problem}", run.id));
                complete = false;
            }
        }
    }
    for run in running {
        lines.push(format!(
            "refused\trunning/{}\tis running now and is not removed",
            run.id
        ));
        complete = false;
    }
    for run in skipped_running {
        lines.push(format!("skipped\trunning/{}\tis running now", run.id));
    }
    lines.push(format!("# {verb} {count} runs, {bytes} bytes"));
    Ok(Report { lines, complete })
}

#[cfg(test)]
mod tests;
