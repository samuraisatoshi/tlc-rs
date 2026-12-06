use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::llm::parse::clean_field;
use crate::llm::trace::shell_arg;
use crate::llm::{self, Requested};
use crate::subcmd::{emit_subcmd_output, parse_line_col, render_source_excerpt};

pub const OPTION_PCAL: &str = "--tlcrs-pcal";
pub const OPTION_TRANSLATE: &str = "--tlcrs-translate";
pub const ENV_TRANSLATE: &str = "TLCRS_TRANSLATE";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcalArgs {
    pub spec: String,
    pub check_only: bool,
    pub stdout_only: bool,
    pub report_labels: bool,
    pub ux: Requested,
}

pub fn parse_args(
    args: &[String],
    lookup: &dyn Fn(&str) -> Option<String>,
) -> Result<PcalArgs, String> {
    let mut spec: Option<String> = None;
    let mut check_only = false;
    let mut stdout_only = false;
    let mut report_labels = false;
    let mut ux = Requested::default();
    let mut idx = 0usize;
    while idx < args.len() {
        let arg = &args[idx];
        idx += 1;
        if arg == OPTION_PCAL {
            continue;
        }
        if arg == "--check" {
            check_only = true;
            continue;
        }
        if arg == "--stdout" {
            stdout_only = true;
            continue;
        }
        if arg == "--report-labels" || arg == "-reportLabels" {
            report_labels = true;
            continue;
        }
        if let Some((name, inline)) = split_tlcrs_ux(arg) {
            let val = inline.or_else(|| consume_optional_mode(args, &mut idx, spec.is_some()));
            apply_ux(&mut ux, name, val.as_deref())?;
            continue;
        }
        if arg.starts_with('-') {
            return Err(format!("Error: unrecognized --tlcrs-pcal option: {arg}"));
        }
        if let Some(prev) = &spec {
            return Err(format!(
                "Error: more than one input files: {prev} and {arg}"
            ));
        }
        spec = Some(arg.clone());
    }
    if check_only && stdout_only {
        return Err("Error: cannot combine --check and --stdout in --tlcrs-pcal.".to_string());
    }
    let Some(spec) = spec else {
        return Err("Error: Missing input TLA+ module.".to_string());
    };
    ux.fill_from_environment(lookup)?;
    Ok(PcalArgs {
        spec,
        check_only,
        stdout_only,
        report_labels,
        ux,
    })
}

pub fn translate_for_run(main_file: &str) -> Result<Option<String>, String> {
    let tla_path = resolve_tla_path(main_file);
    let text = fs::read_to_string(&tla_path)
        .map_err(|e| format!("Cannot read {}: {e}", tla_path.display()))?;
    if !tla_sema::spec::has_pluscal_algorithm(&text) {
        return Ok(None);
    }
    let display = tla_path.display().to_string();
    let outcome = tla_pcal::translate(&text, &display, false)?;
    if outcome.module != text {
        llm::write_atomic(&tla_path, &outcome.module)?;
    }
    Ok(Some(outcome.output))
}

pub fn execute(args: &PcalArgs) -> i32 {
    let started = Instant::now();
    let tla_path = resolve_tla_path(&args.spec);
    let display = tla_path
        .file_name()
        .map_or_else(|| args.spec.clone(), |n| n.to_string_lossy().into_owned());
    let module_stem = display.strip_suffix(".tla").unwrap_or(&display);
    let text = match fs::read_to_string(&tla_path) {
        Ok(t) => t,
        Err(err) => {
            let msg = format!("Cannot read {}: {err}", tla_path.display());
            return finish_pcal(
                args,
                &tla_path,
                &display,
                "PCAL_ERROR",
                150,
                &msg,
                "",
                &format!("Error: {msg}"),
                started.elapsed().as_millis(),
            );
        }
    };
    if !tla_sema::spec::has_pluscal_algorithm(&text) {
        let msg = format!("No PlusCal algorithm (--algorithm) found in {display}.");
        return finish_pcal(
            args,
            &tla_path,
            &display,
            "PCAL_NO_ALGORITHM",
            150,
            &msg,
            "",
            &format!("Error: {msg}"),
            started.elapsed().as_millis(),
        );
    }
    if args.check_only {
        return run_check_mode(args, &tla_path, &display, module_stem, &text, started);
    }
    match tla_pcal::translate(&text, &display, args.report_labels) {
        Ok(outcome) => {
            let elapsed_ms = started.elapsed().as_millis();
            if args.stdout_only {
                let why = format!(
                    "Translated PlusCal algorithm in {display} (added_labels={} renamed={}).",
                    outcome.added_labels, outcome.renamed_symbols
                );
                return finish_pcal(
                    args,
                    &tla_path,
                    &display,
                    "PCAL_TRANSLATED",
                    0,
                    &why,
                    &outcome.module,
                    "",
                    elapsed_ms,
                );
            }
            if outcome.module != text {
                if let Err(err) = llm::write_atomic(&tla_path, &outcome.module) {
                    let msg = format!("Cannot write {}: {err}", tla_path.display());
                    return finish_pcal(
                        args,
                        &tla_path,
                        &display,
                        "PCAL_ERROR",
                        150,
                        &msg,
                        "",
                        &format!("Error: {msg}"),
                        elapsed_ms,
                    );
                }
            }
            let why = format!(
                "Updated BEGIN/END TRANSLATION in {display} (added_labels={} renamed={}).",
                outcome.added_labels, outcome.renamed_symbols
            );
            finish_pcal(
                args,
                &tla_path,
                &display,
                "PCAL_TRANSLATED",
                0,
                &why,
                &outcome.output,
                "",
                elapsed_ms,
            )
        }
        Err(err) => finish_pcal(
            args,
            &tla_path,
            &display,
            "PCAL_ERROR",
            150,
            &err,
            &format!("pcal.trans Version 1.11 of 31 December 2020\n{err}"),
            "",
            started.elapsed().as_millis(),
        ),
    }
}

fn run_check_mode(
    args: &PcalArgs,
    tla_path: &Path,
    display: &str,
    module_stem: &str,
    text: &str,
    started: Instant,
) -> i32 {
    let elapsed_ms = started.elapsed().as_millis();
    if !tla_pcal::validator::has_checksum(text) {
        let msg = format!(
            "PlusCal translation block with chksum(pcal)/chksum(tla) is missing in {display}."
        );
        return finish_pcal(
            args,
            tla_path,
            display,
            "PCAL_DRIFT",
            1,
            &msg,
            &format!("!! WARNING: {msg}"),
            "",
            elapsed_ms,
        );
    }
    let msgs = tla_pcal::validator::messages(text, module_stem);
    let has_err = msgs
        .iter()
        .any(|m| m.contains("Unrecoverable error") || m.starts_with("!! WARNING:"));
    if has_err {
        let joined = msgs.join("\n");
        let code = if joined.contains("Unrecoverable error") {
            "PCAL_ERROR"
        } else {
            "PCAL_DRIFT"
        };
        let exit = if code == "PCAL_ERROR" { 150 } else { 1 };
        return finish_pcal(
            args, tla_path, display, code, exit, &joined, &joined, "", elapsed_ms,
        );
    }
    let ok_msg = format!("PlusCal translation checksum matches algorithm in {display}.");
    finish_pcal(
        args,
        tla_path,
        display,
        "PCAL_SYNCED",
        0,
        &ok_msg,
        &ok_msg,
        "",
        elapsed_ms,
    )
}

#[allow(clippy::too_many_arguments)]
fn finish_pcal(
    args: &PcalArgs,
    tla_path: &Path,
    display: &str,
    what_code: &str,
    exit: i32,
    why: &str,
    stdout_text: &str,
    stderr_text: &str,
    elapsed_ms: u128,
) -> i32 {
    let loc = parse_line_col(why);
    let where_span = match loc {
        Some((l, c)) => format!("{display}:{l}:{c}"),
        None => display.to_string(),
    };
    let spec_arg = shell_arg(&tla_path.display().to_string());
    let how = match what_code {
        "PCAL_DRIFT" => format!(
            "Run: tlc-rs --tlcrs-pcal {spec_arg} to synchronize the TLA+ translation block."
        ),
        "PCAL_TRANSLATED" | "PCAL_SYNCED" => {
            format!("Next: run tlc-rs --tlcrs-sany {spec_arg} to validate semantics in < 2 ms.")
        }
        _ => format!(
            "Fix the PlusCal algorithm in {where_span} and re-run tlc-rs --tlcrs-pcal {spec_arg}."
        ),
    };
    let mut tsv = String::new();
    let _ = writeln!(
        tsv,
        "WHAT\t{what_code}\texit={exit}\tproof=no\tPlusCal preflight status."
    );
    let _ = writeln!(tsv, "WHY\t{}", clean_field(why));
    let _ = writeln!(
        tsv,
        "WHERE\tspec={}\tcfg=-\tstage=pcal",
        clean_field(&where_span)
    );
    let _ = writeln!(tsv, "WHEN\trun=-\telapsed_ms={elapsed_ms}\tdepth=0");
    let _ = writeln!(
        tsv,
        "WHO\taction=pcal.trans\tchanged_vars=-\tdead_actions=-\tworkers=1"
    );
    let _ = writeln!(
        tsv,
        "HOW_MUCH\tgen=0\tdist=0\tqueue=0\tram_mib=0\tdead_count=0\tfp_coll=-"
    );
    let _ = writeln!(tsv, "HOW\t{}", clean_field(&how));

    let mut coach = String::new();
    let badge = if exit == 0 { "[OK]" } else { "[ACTION NEEDED]" };
    let _ = writeln!(
        coach,
        "{badge} PlusCal Translator ({what_code}, exit={exit})"
    );
    let _ = writeln!(coach, "  Summary: {}", clean_field(why));
    if let Some((line, _)) = loc {
        if let Some(snippet) = render_source_excerpt(tla_path, line) {
            coach.push_str(&snippet);
        }
    }
    let _ = writeln!(coach, "  Next Step: {how}");
    let io_ok = emit_subcmd_output(&args.ux, stdout_text, stderr_text, &tsv, &coach);
    if !io_ok && exit == 0 {
        1
    } else {
        exit
    }
}

pub(crate) fn resolve_tla_path(spec: &str) -> PathBuf {
    if spec.ends_with(".tla") {
        PathBuf::from(spec)
    } else {
        PathBuf::from(format!("{spec}.tla"))
    }
}

pub(crate) fn split_tlcrs_ux(arg: &str) -> Option<(&str, Option<String>)> {
    let (name, inline) = match arg.split_once('=') {
        Some((n, v)) => (n, Some(v.to_string())),
        None => (arg, None),
    };
    if matches!(name, llm::OPTION_LLM | llm::OPTION_EXPLAIN) {
        Some((name, inline))
    } else {
        None
    }
}

pub(crate) fn consume_optional_mode(
    args: &[String],
    idx: &mut usize,
    spec_seen: bool,
) -> Option<String> {
    let next = args.get(*idx)?;
    if is_ux_mode(next) {
        *idx += 1;
        return Some(next.clone());
    }
    if next.starts_with('-') || next.ends_with(".tla") || next.ends_with(".cfg") {
        return None;
    }
    if spec_seen || remaining_positionals(args, *idx + 1) >= 1 {
        *idx += 1;
        return Some(next.clone());
    }
    None
}

fn is_ux_mode(s: &str) -> bool {
    matches!(
        s,
        "-" | "0" | "1" | "on" | "off" | "stdout" | "human" | "llm" | "agent" | "auto"
    )
}

fn remaining_positionals(args: &[String], mut k: usize) -> usize {
    let mut count = 0usize;
    while k < args.len() {
        let tok = args[k].as_str();
        k += 1;
        if tok == "-config" {
            k += 1;
            continue;
        }
        if matches!(tok, llm::OPTION_LLM | llm::OPTION_EXPLAIN) {
            if args.get(k).is_some_and(|n| is_ux_mode(n)) {
                k += 1;
            }
            continue;
        }
        if tok.starts_with('-') {
            continue;
        }
        count += 1;
    }
    count
}

pub(crate) fn apply_ux(ux: &mut Requested, name: &str, val: Option<&str>) -> Result<(), String> {
    match name {
        llm::OPTION_LLM => ux.apply_llm(val, name),
        llm::OPTION_EXPLAIN => ux.apply_explain(val, name),
        _ => Ok(()),
    }
}
