use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use super::parse::Digest;

#[derive(Debug, Clone)]
pub struct CodeSnippet {
    pub title: String,
    pub location: String,
    pub lines: Vec<(usize, bool, String)>,
}

#[derive(Debug, Clone)]
pub struct CoachReport {
    pub headline: String,
    pub plain_summary: String,
    pub adjustments: Vec<String>,
    pub crash_diffs: Vec<(String, String, String)>,
    pub snippets: Vec<CodeSnippet>,
    pub syntax_tips: Vec<(&'static str, &'static str)>,
}

pub fn build_coach(digest: &Digest) -> CoachReport {
    let inv_name = violated_invariant(&digest.why_text);
    let last_step_num = digest
        .steps
        .last()
        .map_or(digest.depth as usize, |s| s.number);
    let changed_list = if digest.changed_vars.is_empty() {
        "model variables".to_string()
    } else {
        digest.changed_vars.join(", ")
    };

    let (headline, plain_summary, adjustments) = match digest.what_code {
        "INVARIANT_VIOLATED" => {
            let rule = inv_name.as_deref().unwrap_or("configured INVARIANT");
            let head = format!("Safety Rule Broken: '{rule}' became FALSE at Step {last_step_num}");
            let summary = format!(
                "Think of an INVARIANT as a global assert!() checked after every state transition. \
                 In Step {last_step_num}, action '{}' ({}) updated [{}], producing a state that violates '{}'.",
                digest.who_action, digest.where_spec, changed_list, rule
            );
            let mut fixes = vec![
                format!(
                    "Compare action '{}' ({}) against rule '{}': check how [{}] was calculated in Step {last_step_num}.",
                    digest.who_action, digest.where_spec, rule, changed_list
                ),
                "Look at the 'Before -> After' values below to spot which variable took an unexpected value.".to_string(),
            ];
            if last_step_num >= 3 {
                fixes.push(
                    "If two workers collided (check-then-act race), merge the guard check and state update into one atomic action (like CAS or SELECT FOR UPDATE).".to_string(),
                );
            } else {
                fixes.push(
                    "If a business formula failed right away, check whether an extra term leaked into the calculation or a guard condition is missing.".to_string(),
                );
            }
            (head, summary, fixes)
        }
        "DEADLOCK_REACHED" => {
            let head = format!(
                "Workflow Froze (Deadlock): Zero actions can run after Step {last_step_num}"
            );
            let summary = format!(
                "After action '{}' ({}) ran in Step {last_step_num}, every action guard in Next evaluated to FALSE. \
                 Either workers are waiting on each other in a circle, or your workflow reached a normal final state without a completion loop.",
                digest.who_action, digest.where_spec
            );
            let fixes = vec![
                "Ask first: Is Step {last} a valid finished state (e.g. status = \"settled\" or \"committed\")? If YES, add 'Completed == /\\ <done_guard> /\\ UNCHANGED vars' to Next."
                    .replace("{last}", &last_step_num.to_string()),
                format!(
                    "If Step {last_step_num} should NOT freeze (real deadlock): inspect '{}' ({}) and enforce a global lock order (always acquire lower ID before higher ID).",
                    digest.who_action, digest.where_spec
                ),
                "Only pass '-deadlock' on the CLI when your system intentionally halts without terminal self-loops.".to_string(),
            ];
            (head, summary, fixes)
        }
        "TEMPORAL_VIOLATED" => {
            let loop_start = digest.lasso_step.unwrap_or(1);
            let head =
                format!("Infinite Retry / Starvation Loop (Cycles back to Step {loop_start})");
            let summary = format!(
                "No data-corrupting safety bug occurred, and the system never froze, yet execution can loop forever from Step {last_step_num} ('{}') back to Step {loop_start} without ever satisfying your temporal PROPERTY.",
                digest.who_action
            );
            let fixes = vec![
                format!(
                    "Inspect the loop between Step {loop_start} and Step {last_step_num} ({}): those actions can repeat endlessly.",
                    digest.where_spec
                ),
                "In production code, cap retries (e.g. 'retries < MAX_RETRIES' routing to a Dead-Letter Queue) or add backoff.".to_string(),
                "In TLA+, if external environment drops cannot happen 100% forever, add Strong Fairness 'SF_vars(<SuccessAction>)' to Spec.".to_string(),
            ];
            (head, summary, fixes)
        }
        "SYNTAX_OR_SEMA_ERROR" | "CONFIG_ERROR" | "EVALUATION_ERROR" => {
            let head = format!("Model Setup or Formula Error ({})", digest.what_code);
            let summary = format!(
                "tlc-rs stopped before completing state exploration because of a specification or config error: {}",
                digest.why_text
            );
            let mut fixes = setup_error_fixes(&digest.why_text, &digest.where_cfg);
            if let Some(opt_fix) = extract_opt_in_fix(&digest.how_text) {
                fixes.insert(0, opt_fix.to_string());
            } else if let Some(hint) =
                crate::llm::ext_hints::beyond_tlc_hint(Some(&digest.why_text), &[])
            {
                fixes.insert(0, hint.to_string());
            }
            (head, summary, fixes)
        }
        "LIMIT_STOPPED" | "PAUSED_CHECKPOINT" | "CLIENT_STOPPED" => {
            let head = format!(
                "Search Stopped Early at {} Distinct States (Not an Exhaustive Proof Yet)",
                digest.distinct
            );
            let summary = format!(
                "Zero rule violations were found so far, and execution stopped early: {}",
                digest.why_text
            );
            let fixes = if digest.what_code == "PAUSED_CHECKPOINT" {
                vec![digest.how_text.clone()]
            } else {
                vec![
                    "Check if an integer counter or queue grows without bound (e.g. 'nextId' = nextId + 1' with no upper guard).".to_string(),
                    format!(
                        "To prove a finite window exhaustively, add 'StateConstraint == <var> <= MAX' in .tla and 'CONSTRAINT StateConstraint' in {}.",
                        digest.where_cfg
                    ),
                ]
            };
            (head, summary, fixes)
        }
        "VALID_EXHAUSTIVE" if !digest.dead_actions.is_empty() => {
            let dead = digest.dead_actions.join(", ");
            let head = format!("False-Green Alert: Dead Action(s) Never Executed ({dead})");
            let summary = format!(
                "All invariants held across {} states, EXCEPT action(s) [{dead}] generated 0 states! \
                 A bug inside a dead branch passes 100% only because its guard condition was never satisfied.",
                digest.distinct
            );
            let fixes = vec![
                format!(
                    "Open your .tla file at [{dead}] and inspect the guard condition (e.g. 'status = \"expired\"')."
                ),
                "Confirm that an earlier action actually sets that state value, and check for spelling mismatches in string states.".to_string(),
            ];
            (head, summary, fixes)
        }
        _ if digest.proof => {
            let mut fixes = vec!["No fix needed for the configured constants. Keep '-coverage 1' enabled in CI to guard against dead branches.".to_string()];
            if let Some(opt_fix) = extract_opt_in_fix(&digest.how_text) {
                fixes.push(opt_fix.to_string());
            }
            (
                "All Safety & Liveness Rules Hold Exhaustively".to_string(),
                format!(
                    "tlc-rs explored all {} distinct states ({} transitions, max depth {}) with zero errors and zero dead actions.",
                    digest.distinct, digest.generated, digest.depth
                ),
                fixes,
            )
        }
        _ => {
            let mut fixes = vec![digest.how_text.clone()];
            if let Some(opt_fix) = extract_opt_in_fix(&digest.how_text) {
                if !digest.how_text.starts_with(opt_fix) {
                    fixes.insert(0, opt_fix.to_string());
                }
            } else if let Some(hint) =
                crate::llm::ext_hints::beyond_tlc_hint(Some(&digest.why_text), &[])
            {
                fixes.insert(0, hint.to_string());
            }
            (
                format!("Verification Ended Without Proof ({})", digest.what_code),
                digest.why_text.clone(),
                fixes,
            )
        }
    };

    let crash_diffs = extract_crash_diffs(digest);
    let snippets = load_snippets(digest, inv_name.as_deref());
    let syntax_tips = collect_syntax_tips(digest);

    CoachReport {
        headline,
        plain_summary,
        adjustments,
        crash_diffs,
        snippets,
        syntax_tips,
    }
}

pub fn render_human(digest: &Digest, coach: &CoachReport) -> String {
    let mut out = String::new();
    let badge = if digest.proof && digest.dead_actions.is_empty() {
        "PASS"
    } else if digest.proof {
        "PASS WITH VACUITY WARNING"
    } else {
        "NEEDS ADJUSTMENT"
    };
    let _ = writeln!(
        out,
        "=== tlc-rs Developer Coach [{badge} | {} | exit={}] ===",
        digest.what_code, digest.exit
    );
    let mut sec = 1usize;
    let _ = writeln!(out, "\n{sec}. WHAT HAPPENED");
    let _ = writeln!(out, "   {}", coach.headline);
    let _ = writeln!(out, "   {}", coach.plain_summary);

    sec += 1;
    let _ = writeln!(out, "\n{sec}. WHAT TO ADJUST");
    for (idx, item) in coach.adjustments.iter().enumerate() {
        let _ = writeln!(out, "   {}. {item}", idx + 1);
    }

    if !coach.crash_diffs.is_empty() {
        sec += 1;
        let step_no = digest.steps.last().map_or(1, |s| s.number);
        let _ = writeln!(
            out,
            "\n{sec}. STATE CHANGES IN FAILING STEP (Step {step_no} — {})",
            digest.who_action
        );
        for (var, before, after) in &coach.crash_diffs {
            let _ = writeln!(out, "   - {var}: {before}  -->  {after}");
        }
    }

    if !coach.snippets.is_empty() {
        sec += 1;
        let _ = writeln!(out, "\n{sec}. EXACT .tla CODE TO INSPECT");
        for snip in &coach.snippets {
            let _ = writeln!(out, "   [{} — {}]", snip.title, snip.location);
            for (ln, focus, text) in &snip.lines {
                let mark = if *focus { ">" } else { " " };
                let _ = writeln!(out, "   {mark} {ln:>4} | {text}");
            }
        }
    }

    if !digest.steps.is_empty() {
        sec += 1;
        let _ = writeln!(
            out,
            "\n{sec}. PLAY-BY-PLAY TIMELINE ({} steps)",
            digest.steps.len()
        );
        for step in &digest.steps {
            let lasso = if digest.lasso_step == Some(step.number) {
                " [LOOP REPEATS FROM HERE]"
            } else {
                ""
            };
            let pairs = if step.changes.is_empty() {
                "no variable changed".to_string()
            } else {
                step.changes
                    .iter()
                    .map(|(k, v)| format!("{k} = {v}"))
                    .collect::<Vec<_>>()
                    .join("; ")
            };
            let _ = writeln!(
                out,
                "   Step {} [{} @ {}]{}: {}",
                step.number, step.action, step.span, lasso, pairs
            );
        }
    }

    if !coach.syntax_tips.is_empty() {
        sec += 1;
        let _ = writeln!(out, "\n{sec}. QUICK TLA+ NOTATION DECODER");
        for (sym, desc) in &coach.syntax_tips {
            let _ = writeln!(out, "   - {sym:<18} => {desc}");
        }
    }

    sec += 1;
    let _ = writeln!(out, "\n{sec}. REPRODUCE COMMAND");
    let _ = writeln!(out, "   {}", digest.how_text);
    out
}

fn violated_invariant(why: &str) -> Option<String> {
    let rest = why.strip_prefix("Invariant ")?;
    let name = rest.strip_suffix(" is violated.")?;
    Some(name.trim().to_string())
}

fn extract_opt_in_fix(how: &str) -> Option<&str> {
    let start = how.find("Opt-in fix:")?;
    let rest = &how[start..];
    if let Some((prefix, _)) = rest.split_once(" Inspect ") {
        Some(prefix.trim())
    } else {
        Some(rest.trim())
    }
}

fn setup_error_fixes(why: &str, cfg: &str) -> Vec<String> {
    let mut out = Vec::new();
    if why.contains("'-'") || why.contains("unary") || why.contains("Integers") {
        out.push(
            "Using negative numbers like -1? Change 'EXTENDS Naturals' to 'EXTENDS Integers' at the top of your .tla file.".to_string(),
        );
    }
    if why.contains("Len") || why.contains("Append") || why.contains("Tail") || why.contains("Seq")
    {
        out.push(
            "Using list operators (Len, Append, Tail)? Add 'Sequences' to 'EXTENDS Naturals, Sequences'.".to_string(),
        );
    }
    if why.contains("CONSTANT") || why.contains("configuration") || why.contains("not assigned") {
        out.push(format!(
            "Check {cfg}: every 'CONSTANT X' in your .tla file needs a matching 'CONSTANT X = ...' entry in {cfg}."
        ));
    }
    out.push(
        "Check that every action defines next values (x') or lists untouched variables in 'UNCHANGED <<...>>'.".to_string(),
    );
    out
}

fn extract_crash_diffs(digest: &Digest) -> Vec<(String, String, String)> {
    let Some(last) = digest.steps.last() else {
        return Vec::new();
    };
    last.changes
        .iter()
        .map(|(k, after)| {
            let before = last
                .before
                .iter()
                .find(|(bk, _)| bk == k)
                .map_or_else(|| "<initial>".to_string(), |(_, bv)| bv.clone());
            (k.clone(), before, after.clone())
        })
        .collect()
}

fn load_snippets(digest: &Digest, inv_name: Option<&str>) -> Vec<CodeSnippet> {
    let (file_part, line_opt) = parse_span(&digest.where_spec);
    let path = resolve_spec_path(&digest.spec_dir, file_part);
    let Ok(raw) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let all_lines: Vec<&str> = raw.lines().collect();
    if all_lines.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    if let Some(target_line) = line_opt {
        if target_line >= 1 && target_line <= all_lines.len() {
            let start = find_def_start(&all_lines, target_line);
            let end = find_def_end(&all_lines, start, target_line);
            let rows = (start..=end)
                .map(|ln| (ln, ln == target_line, all_lines[ln - 1].to_string()))
                .collect();
            out.push(CodeSnippet {
                title: format!("Action '{}'", digest.who_action),
                location: format!("{file_part}:{target_line}"),
                lines: rows,
            });
        }
    }
    if let Some(inv) = inv_name {
        if let Some(snip) = find_named_block(&all_lines, file_part, inv, "Violated Invariant") {
            out.push(snip);
        }
    } else if let Some(dead) = digest.dead_actions.first() {
        if let Some(snip) = find_named_block(&all_lines, file_part, dead, "Unreachable Dead Action")
        {
            out.push(snip);
        }
    }
    out
}

fn parse_span(where_spec: &str) -> (&str, Option<usize>) {
    let mut parts = where_spec.split(':');
    let file = parts.next().unwrap_or(where_spec);
    let line = parts.next().and_then(|s| s.parse::<usize>().ok());
    (file, line)
}

fn resolve_spec_path(spec_dir: &Path, file_part: &str) -> std::path::PathBuf {
    let candidate = spec_dir.join(file_part);
    if candidate.is_file() {
        return candidate;
    }
    std::path::PathBuf::from(file_part)
}

fn find_def_start(lines: &[&str], target_line: usize) -> usize {
    let floor = target_line.saturating_sub(10).max(1);
    for ln in (floor..=target_line).rev() {
        let trimmed = lines[ln - 1].trim_start();
        if !lines[ln - 1].starts_with(' ') && trimmed.contains("==") {
            return ln;
        }
    }
    target_line.saturating_sub(2).max(1)
}

fn find_def_end(lines: &[&str], start: usize, target_line: usize) -> usize {
    let cap = (start + 25).min(lines.len());
    let mut end = target_line.min(cap);
    while end < cap {
        let next = lines[end].trim();
        if next.is_empty() || next.starts_with("====") {
            break;
        }
        if !lines[end].starts_with(' ') && next.contains("==") {
            break;
        }
        end += 1;
    }
    end
}

fn find_named_block(
    lines: &[&str],
    file_part: &str,
    name: &str,
    label: &str,
) -> Option<CodeSnippet> {
    let needle_eq = format!("{name} ==");
    let needle_fn = format!("{name}(");
    let start_idx = lines.iter().position(|line| {
        let t = line.trim_start();
        !line.starts_with(' ') && (t.starts_with(&needle_eq) || t.starts_with(&needle_fn))
    })?;
    let start = start_idx + 1;
    let mut end = start;
    while end < lines.len() && end < start + 7 {
        let next = lines[end].trim();
        if next.is_empty() || next.starts_with("====") {
            break;
        }
        if !lines[end].starts_with(' ') && next.contains("==") {
            break;
        }
        end += 1;
    }
    let rows = (start..=end)
        .map(|ln| (ln, ln == start, lines[ln - 1].to_string()))
        .collect();
    Some(CodeSnippet {
        title: format!("{label} '{name}'"),
        location: format!("{file_part}:{start}"),
        lines: rows,
    })
}

fn collect_syntax_tips(digest: &Digest) -> Vec<(&'static str, &'static str)> {
    let mut has_map = false;
    let mut has_rec = false;
    let mut has_seq = false;
    for step in &digest.steps {
        for (_, v) in &step.changes {
            if v.contains(":>") || v.contains("@@") {
                has_map = true;
            }
            if v.contains("|->") {
                has_rec = true;
            }
            if v.contains("<<") {
                has_seq = true;
            }
        }
    }
    let mut tips = Vec::new();
    if has_map {
        tips.push((
            "k1 :> v1 @@ k2 :> v2",
            "Dictionary / Map { k1: v1, k2: v2 }",
        ));
    }
    if has_rec {
        tips.push(("[a |-> 1, b |-> 2]", "Struct / Object { a: 1, b: 2 }"));
    }
    if has_seq {
        tips.push(("<<x, y>>", "Array / List [x, y] (1-indexed in TLA+)"));
    }
    tips
}
