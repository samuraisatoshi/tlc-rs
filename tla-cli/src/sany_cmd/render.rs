use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::llm::json::json_escape;
use crate::llm::parse::clean_field;
use crate::llm::trace::shell_arg;
use crate::subcmd::{emit_subcmd_output, parse_line_col, render_source_excerpt};

use super::deps::ActionDep;
use super::{SanyArgs, SanySummary};

pub(super) fn finish_sany(
    args: &SanyArgs,
    tla_path: &Path,
    spec_display: &str,
    summary: SanySummary,
    elapsed_ms: u128,
) -> i32 {
    let loc = parse_line_col(&summary.why);
    let err_name = summary.error_file.file_name().map_or_else(
        || spec_display.to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    let where_spec = match loc {
        Some((l, c)) if summary.exit != 0 => format!("{err_name}:{l}:{c}"),
        _ => spec_display.to_string(),
    };
    let join_or_dash = |items: &[String]| {
        if items.is_empty() {
            "-".to_string()
        } else {
            items.join(",")
        }
    };
    let spec_arg = shell_arg(&tla_path.display().to_string());
    let how = match summary.exit {
        0 if summary.cfg_display == "-" => {
            format!("Create a .cfg file with SPECIFICATION and INVARIANT, then run tlc-rs --tlcrs-llm {spec_arg}.")
        }
        0 => format!("Run model checking: tlc-rs --tlcrs-llm -coverage 1 {spec_arg}."),
        151 => format!(
            "Fix configuration file {} and re-run tlc-rs --tlcrs-sany {spec_arg}.",
            summary.cfg_display
        ),
        _ => format!(
            "Fix TLA+ syntax/semantic error at {where_spec} and re-run tlc-rs --tlcrs-sany {spec_arg}."
        ),
    };

    let mut tsv = String::new();
    let _ = writeln!(
        tsv,
        "WHAT\t{}\texit={}\tproof=no\tSANY static preflight.",
        summary.what_code, summary.exit
    );
    let _ = writeln!(tsv, "WHY\t{}", clean_field(&summary.why));
    let _ = writeln!(
        tsv,
        "WHERE\tspec={}\tcfg={}\tstage=sany",
        clean_field(&where_spec),
        clean_field(&summary.cfg_display)
    );
    let _ = writeln!(tsv, "WHEN\trun=-\telapsed_ms={elapsed_ms}\tdepth=0");
    let _ = writeln!(
        tsv,
        "WHO\tvariables={}\tconstants={}\tactions={}\tinvariants={}\tproperties={}",
        clean_field(&join_or_dash(&summary.variables)),
        clean_field(&join_or_dash(&summary.constants)),
        clean_field(&join_or_dash(&summary.actions)),
        clean_field(&join_or_dash(&summary.invariants)),
        clean_field(&join_or_dash(&summary.properties))
    );
    let _ = writeln!(
        tsv,
        "HOW_MUCH\tvars={}\tconsts={}\tactions={}\tinvariants={}\tproperties={}\tindependent_pairs={}",
        summary.variables.len(),
        summary.constants.len(),
        summary.actions.len(),
        summary.invariants.len(),
        summary.properties.len(),
        summary.deps.independent_pairs.len()
    );
    let _ = writeln!(tsv, "HOW\t{}", clean_field(&how));
    if summary.exit == 0 {
        let reads_row = format_dep_cols(&summary.deps.actions, true);
        let writes_row = format_dep_cols(&summary.deps.actions, false);
        let pairs_row = if summary.deps.independent_pairs.is_empty() {
            "-".to_string()
        } else {
            summary
                .deps
                .independent_pairs
                .iter()
                .map(|(a, b)| clean_field(&format!("{a}:{b}")))
                .collect::<Vec<_>>()
                .join("\t")
        };
        let _ = writeln!(tsv, "ACTION_READS\t{reads_row}");
        let _ = writeln!(tsv, "ACTION_WRITES\t{writes_row}");
        let _ = writeln!(tsv, "INDEPENDENT_PAIRS\t{pairs_row}");
    }

    let mut coach = String::new();
    let badge = if summary.exit == 0 {
        "[OK]"
    } else {
        "[FIX REQUIRED]"
    };
    let _ = writeln!(
        coach,
        "{badge} SANY Static Validator ({}, exit={}, {elapsed_ms} ms)",
        summary.what_code, summary.exit
    );
    let _ = writeln!(coach, "  Summary: {}", clean_field(&summary.why));
    if summary.exit == 0 {
        let _ = writeln!(
            coach,
            "  Symbols: vars=[{}] actions=[{}] invariants=[{}]",
            join_or_dash(&summary.variables),
            join_or_dash(&summary.actions),
            join_or_dash(&summary.invariants)
        );
        let pairs: Vec<String> = summary
            .deps
            .independent_pairs
            .iter()
            .map(|(a, b)| format!("{a}:{b}"))
            .collect();
        let _ = writeln!(coach, "  Independent Actions: [{}]", join_or_dash(&pairs));
    } else if let Some((line, _)) = loc {
        if let Some(snippet) = render_source_excerpt(&summary.error_file, line) {
            coach.push_str(&snippet);
        }
    }
    let _ = writeln!(coach, "  Next Step: {how}");
    let io_ok = emit_subcmd_output(
        &args.ux,
        &summary.stdout_text,
        &summary.stderr_text,
        &tsv,
        &coach,
    );
    if !io_ok && summary.exit == 0 {
        1
    } else {
        summary.exit
    }
}

pub(super) fn pcal_drift_warning(tla_path: &Path, root_name: &str) -> Option<String> {
    let text = fs::read_to_string(tla_path).ok()?;
    if !tla_sema::spec::has_pluscal_algorithm(&text) {
        return None;
    }
    if !tla_pcal::validator::has_checksum(&text) {
        return Some(format!(
            "!! WARNING: PlusCal translation block with chksum(pcal)/chksum(tla) is missing in {root_name}.tla."
        ));
    }
    let msgs = tla_pcal::validator::messages(&text, root_name);
    msgs.into_iter()
        .find(|m| m.starts_with("!! WARNING:") || m.contains("Unrecoverable error"))
}

pub(super) fn first_meaningful_error(text: &str) -> Option<String> {
    let mut picked = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if line.starts_with("Parsing file ")
            || line.starts_with("Semantic processing of module ")
            || line.starts_with("Starting... (")
            || line == "***Parse Error***"
            || line.starts_with("Semantic errors:")
        {
            continue;
        }
        picked.push(line);
        if picked.len() >= 3 {
            break;
        }
    }
    if picked.is_empty() {
        None
    } else {
        Some(picked.join(" | "))
    }
}

pub(super) enum CfgResolution {
    Present { path: PathBuf, display: String },
    MissingExplicit { path: PathBuf, display: String },
    None,
}

pub(super) fn resolve_cfg(
    tla_path: &Path,
    root_name: &str,
    explicit: Option<&str>,
) -> CfgResolution {
    if let Some(raw) = explicit {
        let with_ext = if raw.ends_with(".cfg") {
            raw.to_string()
        } else {
            format!("{raw}.cfg")
        };
        let direct = PathBuf::from(&with_ext);
        let candidate = if direct.is_file() || direct.is_absolute() {
            direct
        } else if let Some(parent) = tla_path.parent().filter(|p| !p.as_os_str().is_empty()) {
            let joined = parent.join(&with_ext);
            if joined.is_file() {
                joined
            } else {
                PathBuf::from(&with_ext)
            }
        } else {
            direct
        };
        let display = candidate
            .file_name()
            .map_or_else(|| with_ext.clone(), |n| n.to_string_lossy().into_owned());
        if candidate.is_file() {
            CfgResolution::Present {
                path: candidate,
                display,
            }
        } else {
            CfgResolution::MissingExplicit {
                path: candidate,
                display,
            }
        }
    } else {
        let default_name = format!("{root_name}.cfg");
        let candidate = match tla_path.parent().filter(|p| !p.as_os_str().is_empty()) {
            Some(parent) => parent.join(&default_name),
            None => PathBuf::from(&default_name),
        };
        if candidate.is_file() {
            CfgResolution::Present {
                path: candidate,
                display: default_name,
            }
        } else {
            CfgResolution::None
        }
    }
}

pub(super) fn absolute_parent(path: &Path) -> PathBuf {
    let parent = path.parent().unwrap_or_else(|| Path::new(""));
    if parent.is_absolute() {
        return parent.to_path_buf();
    }
    match std::env::current_dir() {
        Ok(cwd) if parent.as_os_str().is_empty() => cwd,
        Ok(cwd) => cwd.join(parent),
        Err(_) => PathBuf::from("."),
    }
}

fn format_dep_cols(actions: &[ActionDep], is_reads: bool) -> String {
    if actions.is_empty() {
        return "-".to_string();
    }
    actions
        .iter()
        .map(|dep| {
            let list = if is_reads { &dep.reads } else { &dep.writes };
            let joined = if list.is_empty() {
                "-".to_string()
            } else {
                list.join(",")
            };
            clean_field(&format!("{}={joined}", dep.name))
        })
        .collect::<Vec<_>>()
        .join("\t")
}

pub fn extract_deps_json(report_5w2h: &str) -> String {
    let mut reads_entries = Vec::new();
    let mut writes_entries = Vec::new();
    let mut pairs_entries = Vec::new();
    for line in report_5w2h.lines() {
        if let Some(rest) = line.strip_prefix("ACTION_READS\t") {
            parse_dep_row(rest, &mut reads_entries);
        } else if let Some(rest) = line.strip_prefix("ACTION_WRITES\t") {
            parse_dep_row(rest, &mut writes_entries);
        } else if let Some(rest) = line.strip_prefix("INDEPENDENT_PAIRS\t") {
            if rest.trim() != "-" {
                for item in rest.split('\t') {
                    if let Some((a, b)) = item.split_once(':') {
                        pairs_entries.push(format!(
                            "[\"{}\",\"{}\"]",
                            json_escape(a),
                            json_escape(b)
                        ));
                    }
                }
            }
        }
    }
    let mut out = String::new();
    let _ = write!(
        out,
        "\"action_reads\":{{{}}},\"action_writes\":{{{}}},\"independent_pairs\":[{}]",
        reads_entries.join(","),
        writes_entries.join(","),
        pairs_entries.join(",")
    );
    out
}

fn parse_dep_row(rest: &str, out: &mut Vec<String>) {
    if rest.trim() == "-" {
        return;
    }
    for col in rest.split('\t') {
        if let Some((act, vars)) = col.split_once('=') {
            let list = if vars == "-" || vars.is_empty() {
                String::new()
            } else {
                vars.split(',')
                    .map(|v| format!("\"{}\"", json_escape(v)))
                    .collect::<Vec<_>>()
                    .join(",")
            };
            out.push(format!("\"{}\":[{list}]", json_escape(act)));
        }
    }
}
