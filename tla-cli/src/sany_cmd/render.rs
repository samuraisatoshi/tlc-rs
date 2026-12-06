use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::llm::parse::clean_field;
use crate::llm::trace::shell_arg;
use crate::subcmd::{emit_subcmd_output, parse_line_col, render_source_excerpt};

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
        "HOW_MUCH\tvars={}\tconsts={}\tactions={}\tinvariants={}\tproperties={}",
        summary.variables.len(),
        summary.constants.len(),
        summary.actions.len(),
        summary.invariants.len(),
        summary.properties.len()
    );
    let _ = writeln!(tsv, "HOW\t{}", clean_field(&how));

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
