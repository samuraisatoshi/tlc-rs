use std::path::PathBuf;

use crate::llm::Captured;

#[derive(Debug, Clone)]
pub struct RunContext {
    pub spec: String,
    pub cfg: String,
    pub fp_index: usize,
    pub seed: i64,
    pub workers: usize,
    pub simulate: bool,
    pub dfid: Option<i32>,
    pub elapsed_ms: u128,
    pub run_id: Option<String>,
    pub ram_bytes: u64,
    pub checkpoint_dir: Option<PathBuf>,
    pub stage: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepDelta {
    pub number: usize,
    pub action: String,
    pub span: String,
    pub before: Vec<(String, String)>,
    pub changes: Vec<(String, String)>,
}

#[derive(Debug, Clone)]
pub struct Digest {
    pub spec_dir: PathBuf,
    pub what_code: &'static str,
    pub exit: i32,
    pub proof: bool,
    pub what_text: &'static str,
    pub why_text: String,
    pub where_spec: String,
    pub where_cfg: String,
    pub stage: &'static str,
    pub run_id: String,
    pub elapsed_ms: u128,
    pub depth: u64,
    pub who_action: String,
    pub changed_vars: Vec<String>,
    pub dead_actions: Vec<String>,
    pub workers: usize,
    pub generated: u64,
    pub distinct: u64,
    pub queue: u64,
    pub ram_mib: u64,
    pub fp_collision: String,
    pub how_text: String,
    pub lasso_step: Option<usize>,
    pub steps: Vec<StepDelta>,
    pub spec_data: Vec<String>,
}

pub fn build(
    captured: &Captured,
    exit: i32,
    outcome: &str,
    limit: Option<&str>,
    ctx: &RunContext,
) -> Digest {
    let mut saw_success = false;
    let mut error_line: Option<String> = None;
    let mut generated = 0u64;
    let mut distinct = 0u64;
    let mut queue = 0u64;
    let mut depth = 0u64;
    let mut fp_collision = "-".to_string();
    let mut dead_actions = Vec::new();
    let mut spec_data = Vec::new();
    let mut in_coverage = false;

    for line in &captured.stdout {
        let trimmed = line.trim();
        if trimmed == "Model checking completed. No error has been found." {
            saw_success = true;
        } else if let Some(rest) = trimmed.strip_prefix("calculated (optimistic):  val = ") {
            fp_collision = rest.trim().to_string();
        } else if let Some((g, d, q)) = parse_totals(trimmed) {
            generated = g;
            distinct = d;
            queue = q;
        } else if let Some(d) = trimmed
            .strip_prefix("The depth of the complete state graph search is ")
            .and_then(|s| s.strip_suffix('.'))
            .and_then(|s| s.parse::<u64>().ok())
        {
            depth = d;
        } else if trimmed.starts_with("The coverage statistics at ") {
            in_coverage = true;
        } else if trimmed == "End of statistics." {
            in_coverage = false;
        } else if in_coverage {
            if !line.starts_with(' ') {
                if let Some(dead) = parse_dead_coverage_root(trimmed) {
                    dead_actions.push(dead);
                }
            }
        } else if trimmed.starts_with("Error: ") && error_line.is_none() {
            if !trimmed.starts_with("Error: The behavior up to this point is:")
                && !trimmed.starts_with("Error: The following behavior constitutes")
            {
                error_line = Some(clean_field(trimmed.trim_start_matches("Error: ")));
            }
        } else if is_untrusted_spec_line(trimmed) && spec_data.len() < 3 {
            spec_data.push(truncate(&clean_field(trimmed), 120));
        }
    }
    for line in &captured.stderr {
        let trimmed = line.trim();
        if !trimmed.is_empty() && error_line.is_none() {
            error_line = Some(clean_field(trimmed.trim_start_matches("Error: ")));
        }
    }

    let (steps, lasso_step, changed_vars) = parse_trace(&captured.stdout);
    if depth == 0 && !steps.is_empty() {
        depth = steps.len() as u64;
    }

    let (what_code, proof, what_text) = classify(exit, outcome, limit, saw_success, ctx);
    let last_step = steps.last();
    let where_spec = last_step
        .map(|s| s.span.clone())
        .filter(|s| s != "-")
        .unwrap_or_else(|| format!("{}.tla", ctx.spec));
    let who_action = last_step
        .map(|s| s.action.clone())
        .unwrap_or_else(|| "-".to_string());

    let why_text = build_why(what_code, error_line.as_deref(), limit, &dead_actions);
    let how_text = build_how(what_code, ctx, &dead_actions, &where_spec);

    let spec_dir = std::path::Path::new(&ctx.spec)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map_or_else(|| PathBuf::from("."), std::path::Path::to_path_buf);

    Digest {
        spec_dir,
        what_code,
        exit,
        proof,
        what_text,
        why_text,
        where_spec,
        where_cfg: ctx.cfg.clone(),
        stage: ctx.stage,
        run_id: ctx.run_id.clone().unwrap_or_else(|| "-".to_string()),
        elapsed_ms: ctx.elapsed_ms,
        depth,
        who_action,
        changed_vars,
        dead_actions,
        workers: ctx.workers,
        generated,
        distinct,
        queue,
        ram_mib: ctx.ram_bytes / (1024 * 1024),
        fp_collision,
        how_text,
        lasso_step,
        steps,
        spec_data,
    }
}

fn classify(
    exit: i32,
    outcome: &str,
    limit: Option<&str>,
    saw_success: bool,
    ctx: &RunContext,
) -> (&'static str, bool, &'static str) {
    match (outcome, limit, exit) {
        ("refused", _, _) => (
            "REFUSED_UNSUPPORTED",
            false,
            "tlc-rs refused an unsupported option combination.",
        ),
        ("defect", _, _) => (
            "INTERNAL_DEFECT",
            false,
            "tlc-rs stopped on an internal defect.",
        ),
        ("stopped", Some("pause"), _) => (
            "PAUSED_CHECKPOINT",
            false,
            "Search paused and wrote a recovery checkpoint.",
        ),
        ("stopped", Some("client"), _) => (
            "CLIENT_STOPPED",
            false,
            "Client stopped the search before completion.",
        ),
        ("stopped", _, _) => (
            "LIMIT_STOPPED",
            false,
            "Resource limit stopped the search before completion.",
        ),
        (_, _, 0) if saw_success && ctx.simulate => (
            "SIMULATION_COMPLETED",
            false,
            "Random simulation completed with zero errors.",
        ),
        (_, _, 0) if saw_success && ctx.dfid.is_some() => (
            "DFID_BOUNDED_VALID",
            false,
            "Bounded depth-first search found zero errors.",
        ),
        (_, _, 0) if saw_success => (
            "VALID_EXHAUSTIVE",
            true,
            "Model checking completed with zero errors.",
        ),
        (_, _, 10) => (
            "ASSUME_VIOLATED",
            false,
            "Model checking failed an ASSUME statement.",
        ),
        (_, _, 11) => (
            "DEADLOCK_REACHED",
            false,
            "Model checking reached a deadlock state.",
        ),
        (_, _, 12) => (
            "INVARIANT_VIOLATED",
            false,
            "Model checking found a safety violation.",
        ),
        (_, _, 13) => (
            "TEMPORAL_VIOLATED",
            false,
            "Model checking found a temporal liveness violation.",
        ),
        (_, _, 14) => (
            "ASSERT_FAILED",
            false,
            "Model checking hit an Assert failure.",
        ),
        (_, _, 75..=77) => (
            "EVALUATION_ERROR",
            false,
            "Specification evaluation failed at runtime.",
        ),
        (_, _, 150) => (
            "SYNTAX_OR_SEMA_ERROR",
            false,
            "Specification parsing or semantic analysis failed.",
        ),
        (_, _, 151) => (
            "CONFIG_ERROR",
            false,
            "Configuration file parsing or binding failed.",
        ),
        _ => (
            "CHECK_FAILED",
            false,
            "Model checking ended without a validity proof.",
        ),
    }
}

fn build_why(
    what_code: &str,
    error_line: Option<&str>,
    limit: Option<&str>,
    dead_actions: &[String],
) -> String {
    if what_code == "VALID_EXHAUSTIVE"
        || what_code == "SIMULATION_COMPLETED"
        || what_code == "DFID_BOUNDED_VALID"
    {
        if dead_actions.is_empty() {
            return "All configured properties hold across all explored states.".to_string();
        }
        return format!(
            "Configured properties hold. Warning: {} action(s) generated 0 states ({}).",
            dead_actions.len(),
            dead_actions.join(", ")
        );
    }
    if let Some(err) = error_line {
        return truncate(err, 160);
    }
    if let Some(kind) = limit {
        return format!("Execution hit the {kind} limit.");
    }
    "Execution stopped before reaching a valid verdict.".to_string()
}

fn build_how(
    what_code: &str,
    ctx: &RunContext,
    dead_actions: &[String],
    where_spec: &str,
) -> String {
    if what_code == "PAUSED_CHECKPOINT" {
        if let Some(dir) = &ctx.checkpoint_dir {
            return format!(
                "Resume with: tlc-rs -recover {} -config {} {}",
                dir.display(),
                ctx.cfg,
                ctx.spec
            );
        }
    }
    if what_code == "VALID_EXHAUSTIVE" && !dead_actions.is_empty() {
        return format!(
            "Inspect dead action guards ({}) before accepting this model.",
            dead_actions.join(", ")
        );
    }
    if what_code == "VALID_EXHAUSTIVE" {
        return "No action required. Model is valid for the configured constants.".to_string();
    }
    format!(
        "Inspect {where_spec} and replay with: tlc-rs -workers 1 -fp {} -seed {} -config {} {}",
        ctx.fp_index, ctx.seed, ctx.cfg, ctx.spec
    )
}

fn parse_totals(line: &str) -> Option<(u64, u64, u64)> {
    let rest = line.strip_suffix(" states left on queue.")?;
    let (gen_part, mid) = rest.split_once(" states generated, ")?;
    let (dist_part, queue_part) = mid.split_once(" distinct states found, ")?;
    Some((
        gen_part.replace(',', "").parse().ok()?,
        dist_part.replace(',', "").parse().ok()?,
        queue_part.replace(',', "").parse().ok()?,
    ))
}

fn parse_dead_coverage_root(line: &str) -> Option<String> {
    let (head, counts) = line.rsplit_once(">: ")?;
    let (_primary, generated) = counts.split_once(':')?;
    if generated.trim() != "0" {
        return None;
    }
    let inner = head.strip_prefix('<')?;
    let name = inner.split_whitespace().next()?;
    Some(clean_field(name))
}

type RawState = (usize, String, String, Vec<(String, String)>);

fn parse_trace(lines: &[String]) -> (Vec<StepDelta>, Option<usize>, Vec<String>) {
    let mut raw_states: Vec<RawState> = Vec::new();
    let mut lasso_step = None;
    let mut current: Option<RawState> = None;

    for line in lines {
        let trimmed = line.trim();
        if let Some(num) = parse_back_to_state(trimmed) {
            lasso_step = Some(num);
            if let Some(done) = current.take() {
                raw_states.push(done);
            }
            continue;
        }
        if let Some((num, action, span)) = parse_state_header(trimmed) {
            if let Some(done) = current.take() {
                raw_states.push(done);
            }
            current = Some((num, action, span, Vec::new()));
            continue;
        }
        if let Some((_, _, _, vars)) = current.as_mut() {
            if let Some(assign) = trimmed.strip_prefix("/\\ ") {
                if let Some((k, v)) = assign.split_once(" = ") {
                    vars.push((clean_field(k.trim()), clean_field(v.trim())));
                }
            } else if vars.is_empty()
                && !trimmed.starts_with("Error:")
                && !trimmed.starts_with("@!@!@")
                && trimmed.split_once(" = ").is_some_and(|(k, _)| {
                    !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                })
            {
                if let Some((k, v)) = trimmed.split_once(" = ") {
                    vars.push((clean_field(k.trim()), clean_field(v.trim())));
                }
            } else if trimmed.is_empty()
                || trimmed.ends_with(" states left on queue.")
                || trimmed.starts_with("Finished ")
            {
                if let Some(done) = current.take() {
                    raw_states.push(done);
                }
            } else if let Some((_, last_val)) = vars.last_mut() {
                if !trimmed.starts_with("Error:") && !trimmed.starts_with("@!@!@") {
                    last_val.push(' ');
                    last_val.push_str(&clean_field(trimmed));
                }
            }
        }
    }
    if let Some(done) = current.take() {
        raw_states.push(done);
    }

    let mut prev: Vec<(String, String)> = Vec::new();
    let mut steps = Vec::new();
    let mut changed_union: Vec<String> = Vec::new();
    for (number, action, span, vars) in raw_states {
        let mut before = Vec::new();
        let mut changes = Vec::new();
        for (k, v) in &vars {
            let prev_val = prev.iter().find(|(pk, _)| pk == k).map(|(_, pv)| pv);
            if prev_val != Some(v) {
                if let Some(pv) = prev_val {
                    before.push((k.clone(), truncate(pv, 96)));
                }
                changes.push((k.clone(), truncate(v, 96)));
                if number > 1 && !changed_union.contains(k) {
                    changed_union.push(k.clone());
                }
            }
        }
        if !vars.is_empty() {
            prev = vars;
        }
        steps.push(StepDelta {
            number,
            action,
            span,
            before,
            changes,
        });
    }
    (steps, lasso_step, changed_union)
}

fn parse_back_to_state(line: &str) -> Option<usize> {
    if let Some(rest) = line.strip_prefix("Back to state ") {
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        return digits.parse().ok();
    }
    if let Some(rest) = line.strip_prefix("Stuttering at state ") {
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        return digits.parse().ok();
    }
    None
}

fn parse_state_header(line: &str) -> Option<(usize, String, String)> {
    let rest = line.strip_prefix("State ")?;
    let (num_str, label) = rest.split_once(": ")?;
    let num: usize = num_str.parse().ok()?;
    let inner = label
        .strip_prefix('<')
        .and_then(|s| s.strip_suffix('>'))
        .unwrap_or(label);
    if inner == "Initial predicate" {
        return Some((num, "<Init>".to_string(), "-".to_string()));
    }
    if let Some((name, loc)) = inner.split_once(" line ") {
        let line_num = loc.split(',').next().unwrap_or("0").trim();
        let col_num = loc
            .split("col ")
            .nth(1)
            .and_then(|s| s.split_whitespace().next())
            .unwrap_or("1");
        let module = loc.rsplit(" of module ").next().unwrap_or("Spec").trim();
        return Some((
            num,
            clean_field(name.trim()),
            format!("{module}.tla:{line_num}:{col_num}"),
        ));
    }
    Some((num, clean_field(inner), "-".to_string()))
}

fn is_untrusted_spec_line(line: &str) -> bool {
    if line.is_empty() {
        return false;
    }
    let known = [
        "TLC2 Version",
        "Running ",
        "Parsing file ",
        "Semantic processing ",
        "Starting...",
        "Computing initial states",
        "Computed ",
        "Finished ",
        "Checking temporal ",
        "Implied-temporal ",
        "Model checking completed",
        "Estimates of the probability",
        "because two distinct states",
        "calculated (optimistic)",
        "based on the actual",
        "The depth of the complete",
        "The average outdegree",
        "Checkpointing ",
        "Starting recovery ",
        "Recovery completed",
        "Progress(",
        "State ",
        "Back to state ",
        "Stuttering at state ",
        "Error:",
        "/\\",
        "@!@!@",
        "Warning:",
    ];
    !known.iter().any(|prefix| line.starts_with(prefix))
}

pub fn clean_field(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            if c == '\t' || c == '\n' || c == '\r' {
                ' '
            } else {
                c
            }
        })
        .collect()
}

pub fn truncate(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    let head: String = value.chars().take(max_chars.saturating_sub(3)).collect();
    format!("{head}...")
}
