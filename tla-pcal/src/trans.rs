use crate::error::{error_at, unrecoverable, UNRECOVERABLE};
use crate::generate::{self, GenerateError};
use crate::parse::{parse_module, AddedLabel, Parsed};
use crate::report::{missing_labels, missing_procedure, renames};

const VERSION: &str = "pcal.trans Version 1.11 of 31 December 2020";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranslateOutcome {
    pub module: String,
    pub output: String,
    pub added_labels: usize,
    pub renamed_symbols: bool,
}

pub fn translate(text: &str, input: &str, report_labels: bool) -> Result<TranslateOutcome, String> {
    let parsed = match parse_module(text) {
        Ok(parsed) => parsed,
        Err(error) if error.starts_with(UNRECOVERABLE) => return Err(error),
        Err(error) => return Err(unrecoverable(&error)),
    };
    if !report_labels
        && !parsed.added_labels.is_empty()
        && (!parsed.ast.procs.is_empty() || parsed.has_label)
    {
        return Err(missing_labels(&parsed.added_labels));
    }
    if let Some(report) = renames::symbol_table_errors(&parsed.ast) {
        return Err(unrecoverable(&report));
    }
    let renamed_symbols = renames::symbols_were_renamed(&parsed.ast);
    if let Some(error) = missing_procedure(&parsed) {
        return Err(error);
    }
    let module = match generate::generate_module(text) {
        Ok(rewritten) => rewritten,
        Err(GenerateError::UndeclaredAssignment { var, line, col }) => {
            return Err(error_at(
                &format!("Assignment to undeclared variable {var}"),
                line,
                col,
            ));
        }
        Err(GenerateError::Parse(err)) => {
            if err.starts_with(UNRECOVERABLE) {
                return Err(err);
            }
            return Err(unrecoverable(&err));
        }
        Err(other) => return Err(unrecoverable(&other.to_string())),
    };
    let mut output = format!("{VERSION}\n");
    if report_labels {
        push_report_labels(&mut output, &parsed);
    } else if !parsed.added_labels.is_empty() {
        output.push_str("Labels added.\n");
    }
    output.push_str("Parsing completed.\n");
    if renamed_symbols {
        output.push_str("Warning: symbols were renamed.\n");
    }
    output.push_str("Translation completed.\n");
    output.push_str(&format!("New file {}.tla written.\n", file_stem(input)));
    Ok(TranslateOutcome {
        module,
        output,
        added_labels: parsed.added_labels.len(),
        renamed_symbols,
    })
}

fn push_report_labels(out: &mut String, parsed: &Parsed) {
    match parsed.added_labels.len() {
        0 => return,
        1 => out.push_str("The following label was added:\n"),
        _ => out.push_str("The following labels were added:\n"),
    }
    for label in &parsed.added_labels {
        out.push_str(&format!("  {} at {}\n", label.label, format_label(label)));
    }
}

fn format_label(label: &AddedLabel) -> String {
    let mut text = crate::error::location(label.line, label.col);
    if let Some((line, col)) = label.macro_site {
        text.push_str(&format!(
            " of macro called at {}",
            crate::error::location(line, col)
        ));
    }
    text
}

fn file_stem(input: &str) -> &str {
    let name = input.rsplit(['/', '\\']).next().unwrap_or(input);
    name.strip_suffix(".tla").unwrap_or(name)
}
