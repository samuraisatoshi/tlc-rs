use std::fmt::Write as _;

use super::parse::{Digest, StepDelta};

const MAX_STEPS: usize = 512;
const MAX_LABEL_CHARS: usize = 56;

pub fn clean_mermaid_label(raw: &str, limit: usize) -> String {
    let arrow_safe = raw.replace("-->", "->");
    let mut cleaned = String::with_capacity(arrow_safe.len());
    let mut prev_space = true;
    for ch in arrow_safe.chars() {
        let forbidden = ch.is_control()
            || matches!(
                ch,
                '\u{202A}'..='\u{202E}'
                    | '\u{2066}'..='\u{2069}'
                    | '"'
                    | '\''
                    | '`'
                    | '<'
                    | '>'
                    | '&'
                    | '#'
                    | '%'
                    | ';'
                    | ':'
                    | '\\'
                    | '{'
                    | '}'
                    | '['
                    | ']'
            );
        if forbidden || ch.is_whitespace() {
            if !prev_space {
                cleaned.push(' ');
                prev_space = true;
            }
        } else {
            cleaned.push(ch);
            prev_space = false;
        }
    }
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        return "-".to_string();
    }
    let count = trimmed.chars().count();
    if count <= limit {
        return trimmed.to_string();
    }
    if limit <= 3 {
        return trimmed.chars().take(limit).collect();
    }
    let prefix: String = trimmed.chars().take(limit - 3).collect();
    format!("{prefix}...")
}

fn extract_violated_property(why_text: &str) -> Option<String> {
    for prefix in [
        "Invariant ",
        "Property ",
        "Temporal property ",
        "Action property ",
    ] {
        if let Some(rest) = why_text.strip_prefix(prefix) {
            if let Some((name, _)) = rest.split_once(" is violated") {
                let trimmed = name.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
    }
    None
}

fn format_step_changes(step: &StepDelta) -> String {
    if step.changes.is_empty() {
        return "(unchanged)".to_string();
    }
    let mut parts = Vec::with_capacity(4);
    for (k, v) in step.changes.iter().take(4) {
        parts.push(format!("{k}={v}"));
    }
    parts.join(", ")
}

pub fn render_mermaid(digest: &Digest) -> String {
    let mut out = String::with_capacity(512);
    out.push_str("stateDiagram-v2\n");
    let verdict = clean_mermaid_label(digest.what_code, 32);

    if digest.steps.is_empty() {
        let label = if digest.distinct > 0 {
            clean_mermaid_label(
                &format!("{verdict} ({} distinct states)", digest.distinct),
                MAX_LABEL_CHARS,
            )
        } else {
            verdict
        };
        let _ = writeln!(out, "    state \"{label}\" as S0");
        out.push_str("    [*] --> S0\n");
        return out;
    }

    let mut nodes: Vec<(String, usize, String)> = Vec::new();
    for (idx, step) in digest.steps.iter().take(MAX_STEPS).enumerate() {
        let step_no = if step.number <= 1_000_000 {
            step.number
        } else {
            idx + 1
        };
        let nid = format!("S{step_no}");
        let summary = clean_mermaid_label(&format_step_changes(step), 44);
        let _ = writeln!(out, "    state \"Step {step_no} - {summary}\" as {nid}");
        let action = clean_mermaid_label(&step.action, 28);
        nodes.push((nid, step_no, action));
    }

    if let Some((first_id, _, first_act)) = nodes.first() {
        let _ = writeln!(out, "    [*] --> {first_id} : {first_act}");
    }
    for pair in nodes.windows(2) {
        let src = &pair[0].0;
        let dst = &pair[1].0;
        let act = &pair[1].2;
        let _ = writeln!(out, "    {src} --> {dst} : {act}");
    }

    if let (Some((last_id, _, _)), Some(lasso)) = (nodes.last(), digest.lasso_step) {
        if nodes.iter().any(|(_, n, _)| *n == lasso) {
            let _ = writeln!(out, "    {last_id} --> S{lasso} : Back to step {lasso}");
        }
    }

    if let Some((last_id, _, _)) = nodes.last() {
        if let Some(prop) = extract_violated_property(&digest.why_text) {
            let clean_prop = clean_mermaid_label(&prop, 36);
            let _ = writeln!(
                out,
                "    note right of {last_id} : Violated {clean_prop} ({verdict})"
            );
        } else if verdict != "VALID_EXHAUSTIVE" {
            let _ = writeln!(out, "    note right of {last_id} : {verdict}");
        }
    }

    out
}
