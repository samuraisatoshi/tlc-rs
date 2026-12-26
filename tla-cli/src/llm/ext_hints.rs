pub fn has_symmetry_liveness_warning(stdout: &[String]) -> bool {
    stdout
        .iter()
        .any(|line| line.contains("Declaring symmetry during liveness checking is dangerous"))
}

fn match_line(line: &str) -> Option<&'static str> {
    if line.contains("must be of forms <>[]A or []<>A") {
        return Some("Opt-in fix: re-run with --tlcrs-ext (1C) for <><<A>>_v and P => [][A]_v.");
    }
    if line.contains("does not support action composition") || line.contains("\\cdot") {
        return Some("Opt-in fix: re-run with --tlcrs-ext (2B) for action composition (\\cdot).");
    }
    if line.contains("-+->") {
        return Some("Opt-in fix: re-run with --tlcrs-ext (2A) for while-plus (-+->).");
    }
    if line.contains("temporal existential")
        || (line.contains("TLC cannot handle the temporal formula") && line.contains("\\EE"))
    {
        return Some(
            "Opt-in fix: re-run with --tlcrs-ext (3A) for finite-domain \\EE refinement witnesses.",
        );
    }
    if line.contains("TLC cannot handle the temporal formula") {
        return Some("Opt-in fix: if using -+-> or \\EE, re-run with --tlcrs-ext (2A/3A).");
    }
    if (line.contains("of module Reals") || line.contains("Reals"))
        && (line.contains("not enumerable")
            || line.contains("not defined")
            || line.contains("cannot evaluate")
            || line.contains("unsupported")
            || line.contains('/'))
    {
        return Some(
            "Opt-in fix: re-run with --tlcrs-ext (3B) or tlc-rs-ext --tlcrs-ext for exact Reals rationals.",
        );
    }
    if line.contains("either undefined or not an operator")
        || line.contains("was not yet assigned")
        || line.contains("not yet defined")
        || line.contains("never assigned")
    {
        return Some("Opt-in fix: reorder primed conjuncts or re-run with --tlcrs-ext (1A).");
    }
    None
}

pub fn beyond_tlc_hint(error_line: Option<&str>, stdout: &[String]) -> Option<&'static str> {
    if let Some(err) = error_line {
        if let Some(hint) = match_line(err) {
            return Some(hint);
        }
    }
    for line in stdout {
        if let Some(hint) = match_line(line) {
            return Some(hint);
        }
    }
    let mentions_reals = stdout.iter().any(|l| l.contains("of module Reals"));
    let reals_failure = stdout.iter().any(|l| {
        l.contains("not enumerable")
            || l.contains("not defined")
            || l.contains("cannot evaluate")
            || l.contains("unsupported")
    });
    if mentions_reals && reals_failure {
        return Some(
            "Opt-in fix: re-run with --tlcrs-ext (3B) or tlc-rs-ext --tlcrs-ext for exact Reals rationals.",
        );
    }
    if has_symmetry_liveness_warning(stdout) {
        return Some(
            "Opt-in fix: re-run with --tlcrs-ext (2C) for sound SYMMETRY liveness without warning 2279.",
        );
    }
    None
}
