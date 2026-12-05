use std::fs;
use std::io::Write as _;
use std::path::PathBuf;
use std::time::Duration;

use super::command::{resolve_hash, Report, SHOWN_HASH};
use super::home::Home;
use super::id::is_run_id;
use super::runs::{lock_state, scan, InProgress, LockState, Saved, Scan};
use crate::live::{self, hud, ControlAction, CHECKPOINT_DIR, LIVE_FILE};
use crate::llm::parse::{build, RunContext};
use crate::llm::render::render_5w2h;
use crate::llm::Captured;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveCommand {
    Query { run: Option<String> },
    Summary { hash: String, run: Option<String> },
    Stop { run: Option<String> },
    Pause { run: Option<String> },
    Watch { run: Option<String>, once: bool },
}

fn usage(message: impl Into<String>) -> String {
    format!("Error: {}", message.into())
}

pub fn parse_subcommand(
    name: &str,
    words: &[&str],
    flags: &[(&str, Option<&str>)],
) -> Result<Option<LiveCommand>, String> {
    match name {
        "query" => {
            reject_flags(name, flags, &[])?;
            if words.len() > 1 {
                return Err(usage("--tlcrs-runs query takes at most one run identifier"));
            }
            Ok(Some(LiveCommand::Query {
                run: words.first().map(|s| (*s).to_string()),
            }))
        }
        "summary" => {
            reject_flags(name, flags, &[])?;
            match words {
                [hash] => Ok(Some(LiveCommand::Summary {
                    hash: (*hash).to_string(),
                    run: None,
                })),
                [hash, run] => Ok(Some(LiveCommand::Summary {
                    hash: (*hash).to_string(),
                    run: Some((*run).to_string()),
                })),
                _ => Err(usage(
                    "--tlcrs-runs summary takes a hash and, optionally, a run",
                )),
            }
        }
        "stop" => {
            reject_flags(name, flags, &[])?;
            if words.len() > 1 {
                return Err(usage("--tlcrs-runs stop takes at most one run identifier"));
            }
            Ok(Some(LiveCommand::Stop {
                run: words.first().map(|s| (*s).to_string()),
            }))
        }
        "pause" => {
            reject_flags(name, flags, &[])?;
            if words.len() > 1 {
                return Err(usage("--tlcrs-runs pause takes at most one run identifier"));
            }
            Ok(Some(LiveCommand::Pause {
                run: words.first().map(|s| (*s).to_string()),
            }))
        }
        "watch" => {
            reject_flags(name, flags, &["--once"])?;
            if words.len() > 1 {
                return Err(usage("--tlcrs-runs watch takes at most one run identifier"));
            }
            let once = flags.iter().any(|(f, _)| *f == "--once");
            Ok(Some(LiveCommand::Watch {
                run: words.first().map(|s| (*s).to_string()),
                once,
            }))
        }
        _ => Ok(None),
    }
}

fn reject_flags(
    name: &str,
    flags: &[(&str, Option<&str>)],
    allowed: &[&str],
) -> Result<(), String> {
    if let Some((flag, _)) = flags.iter().find(|(f, _)| !allowed.contains(f)) {
        return Err(usage(format!(
            "{flag} does not apply to --tlcrs-runs {name}"
        )));
    }
    Ok(())
}

pub fn execute(home: &Home, found: &Scan, cmd: &LiveCommand) -> Result<Report, String> {
    match cmd {
        LiveCommand::Query { run } => query(found, run.as_deref()),
        LiveCommand::Summary { hash, run } => summary(found, hash, run.as_deref()),
        LiveCommand::Stop { run } => control(home, found, run.as_deref(), ControlAction::Stop),
        LiveCommand::Pause { run } => control(home, found, run.as_deref(), ControlAction::Pause),
        LiveCommand::Watch { run, once } => watch(home, found, run.as_deref(), *once),
    }
}

fn query(found: &Scan, run_id: Option<&str>) -> Result<Report, String> {
    if let Some(id) = run_id {
        if !is_run_id(id) {
            return Err(usage(format!(
                "a run identifier required. But encountered {id}"
            )));
        }
        if let Some(active) = found.running.iter().find(|r| r.id == id) {
            return Ok(Report {
                lines: read_live_lines(active),
                complete: true,
            });
        }
        if let Some(saved) = found.saved.iter().rev().find(|r| r.id == id) {
            return Ok(Report {
                lines: summary_lines_of_saved(saved)?,
                complete: true,
            });
        }
        return Err(usage(format!("no running or saved execution has id {id}")));
    }
    let target = single_running(found)?;
    Ok(Report {
        lines: read_live_lines(target),
        complete: true,
    })
}

fn summary(found: &Scan, prefix: &str, run: Option<&str>) -> Result<Report, String> {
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
    Ok(Report {
        lines: summary_lines_of_saved(chosen)?,
        complete: true,
    })
}

fn control(
    home: &Home,
    found: &Scan,
    run_id: Option<&str>,
    action: ControlAction,
) -> Result<Report, String> {
    let target = match run_id {
        Some(id) => {
            if !is_run_id(id) {
                return Err(usage(format!(
                    "a run identifier required. But encountered {id}"
                )));
            }
            found
                .running
                .iter()
                .find(|r| r.id == id)
                .ok_or_else(|| usage(format!("run {id} is not currently running")))?
        }
        None => single_running(found)?,
    };
    if lock_state(&home.incoming_dir(), &target.id) != LockState::Held {
        return Err(usage(format!("run {} is no longer active", target.id)));
    }
    live::send_control(&target.dir, action).map_err(usage)?;
    let line = match action {
        ControlAction::Stop => format!(
            "WHAT\tSTOP_REQUESTED\trun={}\tCooperative stop signal written.",
            target.id
        ),
        ControlAction::Pause => format!(
            "WHAT\tPAUSE_REQUESTED\trun={}\tCheckpoint pause signal written.",
            target.id
        ),
    };
    Ok(Report {
        lines: vec![line],
        complete: true,
    })
}

fn watch(home: &Home, found: &Scan, run_id: Option<&str>, once: bool) -> Result<Report, String> {
    let target_id = match run_id {
        Some(id) => {
            if !is_run_id(id) {
                return Err(usage(format!(
                    "a run identifier required. But encountered {id}"
                )));
            }
            id.to_string()
        }
        None => single_running(found)?.id.clone(),
    };
    if once {
        let rep = query(found, Some(&target_id))?;
        let text = rep.lines.join("\n");
        let rendered = if text.starts_with("WHAT\tRUNNING_")
            || text.starts_with("WHAT\tPAUSING_")
            || text.starts_with("WHAT\tSTOPPING_")
        {
            hud::render_hud(&text)
        } else {
            format!("{text}\n")
        };
        return Ok(Report {
            lines: rendered.lines().map(str::to_string).collect(),
            complete: true,
        });
    }
    loop {
        let current = scan(home).map_err(usage)?;
        if let Some(active) = current.running.iter().find(|r| r.id == target_id) {
            let live_text = read_live_lines(active).join("\n");
            let frame = hud::render_hud(&live_text);
            let mut out = std::io::stdout().lock();
            let _ = write!(out, "\x1b[2J\x1b[H{frame}");
            let _ = out.flush();
            std::thread::sleep(Duration::from_millis(500));
            continue;
        }
        if let Some(saved) = current.saved.iter().rev().find(|r| r.id == target_id) {
            return Ok(Report {
                lines: summary_lines_of_saved(saved)?,
                complete: true,
            });
        }
        return Err(usage(format!(
            "run {target_id} ended without saved history"
        )));
    }
}

fn single_running(found: &Scan) -> Result<&InProgress, String> {
    match &found.running[..] {
        [one] => Ok(one),
        [] => Err(usage("no run is currently in progress")),
        many => {
            let ids: Vec<&str> = many.iter().map(|r| r.id.as_str()).collect();
            Err(usage(format!(
                "multiple runs are in progress ({}); specify a run identifier",
                ids.join(", ")
            )))
        }
    }
}

fn read_live_lines(active: &InProgress) -> Vec<String> {
    if let Ok(text) = fs::read_to_string(active.dir.join(LIVE_FILE)) {
        if !text.trim().is_empty() {
            return text.lines().map(str::to_string).collect();
        }
    }
    vec![
        "WHAT\tRUNNING_CHECK\tsignal=STEADY_BOUNDED\tproof=no\tModel checker is initializing.".to_string(),
        "WHY\tTelemetry snapshot is awaiting the first 250ms sample.".to_string(),
        "WHERE\tspec=-\tstage=parse\tlevel=0..0".to_string(),
        format!("WHEN\trun={}\telapsed_s=0\tstage_s=0\tqueue_eta_s=none\tram_eta_s=none\ttime_left_s=none", active.id),
        "WHO\tworkers_busy=1/1\tpool_eff_pct=100".to_string(),
        "HOW_MUCH\tgen=0\tdist=0\tstates_s=0\tqueue=0\td_queue_s=+0\tnovelty_pct=0\tram_mib=0\tb_per_state=0".to_string(),
        format!("HOW\tDECISION=KEEP\tkeep=\"no action\"\tpause=\"tlc-rs --tlcrs-runs pause {}\"\tstop=\"tlc-rs --tlcrs-runs stop {}\"", active.id, active.id),
    ]
}

fn summary_lines_of_saved(saved: &Saved) -> Result<Vec<String>, String> {
    let stdout = fs::read_to_string(saved.dir.join("stdout.txt"))
        .map_err(|e| usage(format!("cannot read stdout.txt of {}: {e}", saved.id)))?;
    let stderr = fs::read_to_string(saved.dir.join("stderr.txt")).unwrap_or_default();
    let captured = Captured {
        stdout: stdout.lines().map(str::to_string).collect(),
        stderr: stderr.lines().map(str::to_string).collect(),
    };
    let meta = &saved.meta;
    let exit: i32 = meta.get("exit").and_then(|v| v.parse().ok()).unwrap_or(1);
    let outcome = meta.get("outcome").unwrap_or("verdict");
    let limit = meta.get("limit").filter(|&v| v != "-");
    let spec = meta.get("spec").unwrap_or("Spec").to_string();
    let args_str = meta.get("args").unwrap_or("");
    let cfg = extract_cfg_from_args(args_str, &spec);
    let (fp_index, seed, workers) = extract_banner_params(&captured.stdout);
    let simulate = args_str.split_whitespace().any(|w| w == "-simulate");
    let dfid = extract_flag_i32(args_str, "-dfid");
    let chkpt_dir: PathBuf = saved.dir.join(CHECKPOINT_DIR);
    let checkpoint_dir = chkpt_dir.is_dir().then_some(chkpt_dir);
    let ctx = RunContext {
        spec,
        cfg,
        fp_index,
        seed,
        workers,
        simulate,
        dfid,
        elapsed_ms: u128::from(meta.number("duration_ms")),
        run_id: Some(saved.id.clone()),
        ram_bytes: 0,
        checkpoint_dir,
        stage: "done",
    };
    let digest = build(&captured, exit, outcome, limit, &ctx);
    Ok(render_5w2h(&digest).lines().map(str::to_string).collect())
}

fn extract_cfg_from_args(args: &str, spec: &str) -> String {
    let tokens: Vec<&str> = args.split_whitespace().collect();
    for window in tokens.windows(2) {
        if window[0] == "-config" {
            let name = window[1].strip_suffix(".cfg").unwrap_or(window[1]);
            return format!("{name}.cfg");
        }
    }
    let stem = std::path::Path::new(spec)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| spec.to_string());
    format!("{stem}.cfg")
}

fn extract_flag_i32(args: &str, flag: &str) -> Option<i32> {
    let tokens: Vec<&str> = args.split_whitespace().collect();
    for window in tokens.windows(2) {
        if window[0] == flag {
            return window[1].parse().ok();
        }
    }
    None
}

fn extract_banner_params(stdout: &[String]) -> (usize, i64, usize) {
    for line in stdout.iter().take(10) {
        if line.starts_with("Running ") {
            let fp = between(line, " with fp ", " and seed ")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            let seed = between(line, " and seed ", " with ")
                .and_then(|s| s.parse().ok())
                .unwrap_or(1);
            let workers = between(line, " with ", " worker")
                .and_then(|s| s.rsplit_once(' ').map(|(_, n)| n).or(Some(s)))
                .and_then(|s| s.parse().ok())
                .unwrap_or(1);
            return (fp, seed, workers);
        }
    }
    (0, 1, 1)
}

fn between<'a>(text: &'a str, left: &str, right: &str) -> Option<&'a str> {
    let start = text.find(left)? + left.len();
    let tail = &text[start..];
    let end = tail.find(right)?;
    Some(&tail[..end])
}
