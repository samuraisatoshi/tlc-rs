//! `GenSpec` com fairness: as fórmulas `WF`/`SF` de cada processo (`ProcessFairness`).

use crate::ast::{Ast, Process};

use super::body::WRAP;
use super::expr::{spaces, to_lines};
use super::GenerateError;

/// Uma fórmula de fairness já no formato do jar (uma ou mais linhas, sem o `/\ ` da frente).
pub(super) fn formulas(ast: &Ast) -> Result<Vec<String>, GenerateError> {
    let mut formulas = Vec::new();
    for process in &ast.procs {
        if let Some(formula) = formula(process)? {
            formulas.push(formula);
        }
    }
    Ok(formulas)
}

/// `ProcessFairness.format`: a fórmula do processo, ou `None` se ele é `unfair`.
fn formula(process: &Process) -> Result<Option<String>, GenerateError> {
    if process.fairness == "unfair" {
        return Ok(None);
    }
    let xf = if process.fairness == "wf" { "WF" } else { "SF" };
    let id = to_lines(&process.id, None);
    let named = process.eq_or_in == "=";
    let mut prefix: Vec<String> = Vec::new();
    if !named || id.len() > 1 {
        let (begin, end) = if named {
            ("LET self == ", "")
        } else {
            ("\\A self \\in ", " : ")
        };
        for (index, line) in id.iter().enumerate() {
            let mut text = if index == 0 {
                format!("{begin}{line}")
            } else {
                format!("{}{line}", spaces(begin.chars().count()))
            };
            if index + 1 == id.len() {
                text.push_str(end);
            }
            prefix.push(text);
        }
        if named {
            prefix.push("IN ".to_string());
        }
    }
    let q_self = if named && id.len() == 1 {
        id.first().cloned().unwrap_or_default()
    } else {
        "self".to_string()
    };
    let argument = if named {
        String::new()
    } else {
        "(self)".to_string()
    };
    let mut wf = format!("{xf}_vars(");
    if !process.minus_labels.is_empty() {
        wf.push_str(&format!("(pc[{q_self}] "));
        if process.minus_labels.len() == 1 {
            wf.push_str(&format!("# \"{}\"", process.minus_labels[0]));
        } else {
            let labels: Vec<String> = process
                .minus_labels
                .iter()
                .map(|label| format!("\"{label}\""))
                .collect();
            wf.push_str(&format!("\\notin {{{}}}", labels.join(", ")));
        }
        wf.push_str(") /\\ ");
    }
    wf.push_str(&format!("{}{argument})", process.name));
    let sf = if xf == "WF" && !process.plus_labels.is_empty() {
        let labels: Vec<String> = process
            .plus_labels
            .iter()
            .map(|label| format!("SF_vars({label}{argument})"))
            .collect();
        Some(labels.join(" /\\ "))
    } else {
        None
    };
    let last_prefix = prefix.last().map(|line| line.chars().count()).unwrap_or(0);
    let width =
        last_prefix + wf.chars().count() + sf.as_ref().map(|sf| sf.chars().count()).unwrap_or(0);
    let col = "Spec == /\\ ".len();
    let rendered = render_prefix(&prefix, col);
    if col + width <= WRAP || sf.is_none() {
        let mut text = format!("{rendered}{wf}");
        if let Some(sf) = sf {
            text.push_str(&format!(" /\\ {sf}"));
        }
        return Ok(Some(text));
    }
    let sf = sf.expect("a fórmula que não cabe tem SF");
    let cur_col = col + last_prefix;
    let body = if cur_col + wf.chars().count() + " /\\ ".len() + sf.chars().count() + 3 <= WRAP {
        format!("/\\ {wf} /\\ {sf}")
    } else {
        format!("/\\ {wf}\n{}/\\ {sf}", spaces(cur_col))
    };
    Ok(Some(format!("{rendered}{body}")))
}

/// `prefixAsStringBuffer`: as linhas do prefixo, as demais indentadas por `col`.
fn render_prefix(prefix: &[String], col: usize) -> String {
    prefix
        .iter()
        .enumerate()
        .map(|(index, line)| {
            if index == 0 {
                line.clone()
            } else {
                format!("{}{line}", spaces(col))
            }
        })
        .collect::<Vec<String>>()
        .join("\n")
}
