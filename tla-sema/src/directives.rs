use std::collections::BTreeSet;
use std::fmt::Write as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SeamKind {
    Fault,
    Command,
}

impl SeamKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fault => "fault",
            Self::Command => "command",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Directive {
    RoleHistory {
        var: String,
        line: usize,
    },
    Mitigates {
        property: String,
        hazard: String,
        line: usize,
    },
    Seam {
        kind: SeamKind,
        action: String,
        line: usize,
    },
    Domain {
        target: String,
        concept: String,
        line: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectiveError {
    pub line: usize,
    pub code: &'static str,
    pub detail: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DirectiveParseResult {
    pub directives: Vec<Directive>,
    pub errors: Vec<DirectiveError>,
}

pub fn parse_directives_if_ext(source: &str, ext_enabled: bool) -> DirectiveParseResult {
    if !ext_enabled {
        return DirectiveParseResult::default();
    }
    let mut out = DirectiveParseResult::default();
    let mut block_depth = 0usize;
    for (idx, raw_line) in source.lines().enumerate() {
        let line_no = idx + 1;
        if block_depth == 0 && is_module_terminator(raw_line) {
            break;
        }
        let comment = extract_line_comment(raw_line, &mut block_depth);
        if let Some(text) = comment {
            parse_comment_directive(text, line_no, &mut out);
        }
    }
    out
}

pub fn canonicalize_directives(directives: &[Directive]) -> String {
    let mut entries: BTreeSet<(u8, String, String)> = BTreeSet::new();
    for dir in directives {
        match dir {
            Directive::RoleHistory { var, .. } => {
                entries.insert((0, "history".to_string(), var.clone()));
            }
            Directive::Mitigates {
                property, hazard, ..
            } => {
                entries.insert((1, property.clone(), hazard.clone()));
            }
            Directive::Seam { kind, action, .. } => {
                entries.insert((2, kind.as_str().to_string(), action.clone()));
            }
            Directive::Domain {
                target, concept, ..
            } => {
                entries.insert((3, target.clone(), concept.clone()));
            }
        }
    }
    let mut out = String::new();
    for (rank, first, second) in entries {
        let tag = match rank {
            0 => "role",
            1 => "mitigates",
            2 => "seam",
            _ => "domain",
        };
        let _ = writeln!(out, "{tag}:{first}:{second}");
    }
    out
}

fn is_module_terminator(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.len() >= 4 && trimmed.bytes().take(4).all(|b| b == b'=')
}

fn extract_line_comment<'a>(line: &'a str, block_depth: &mut usize) -> Option<&'a str> {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    let mut in_string = false;
    while i < bytes.len() {
        if *block_depth > 0 {
            if bytes[i] == b'(' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
                *block_depth += 1;
                i += 2;
                continue;
            }
            if bytes[i] == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b')' {
                *block_depth -= 1;
                i += 2;
                continue;
            }
            i += 1;
            continue;
        }
        if in_string {
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if bytes[i] == b'"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if bytes[i] == b'"' {
            in_string = true;
            i += 1;
            continue;
        }
        if bytes[i] == b'(' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            *block_depth = 1;
            i += 2;
            continue;
        }
        if bytes[i] == b'\\' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            return Some(&line[i + 2..]);
        }
        i += 1;
    }
    None
}

fn parse_comment_directive(text: &str, line: usize, out: &mut DirectiveParseResult) {
    let trimmed = text.trim();
    if !trimmed.starts_with('@') {
        return;
    }
    let tokens: Vec<&str> = trimmed.split_whitespace().collect();
    let Some(&head) = tokens.first() else {
        return;
    };
    match head {
        "@role" => parse_role(&tokens, line, out),
        "@mitigates" => parse_mitigates(&tokens, line, out),
        "@seam" => parse_seam(&tokens, line, out),
        "@domain" => parse_domain(&tokens, line, out),
        _ => {}
    }
}

fn parse_role(tokens: &[&str], line: usize, out: &mut DirectiveParseResult) {
    if tokens.len() < 2 {
        out.errors.push(DirectiveError {
            line,
            code: "DIRECTIVE_MISSING_TARGET",
            detail: "@role requires 'history <var>'".to_string(),
        });
        return;
    }
    if tokens[1] != "history" {
        out.errors.push(DirectiveError {
            line,
            code: "DIRECTIVE_UNKNOWN_ROLE",
            detail: format!("unsupported @role kind '{}'; expected 'history'", tokens[1]),
        });
        return;
    }
    if tokens.len() < 3 {
        out.errors.push(DirectiveError {
            line,
            code: "DIRECTIVE_MISSING_TARGET",
            detail: "@role history requires an explicit variable identifier".to_string(),
        });
        return;
    }
    if tokens.len() != 3 {
        out.errors.push(DirectiveError {
            line,
            code: "DIRECTIVE_ARITY_ERROR",
            detail: "@role history accepts exactly one variable identifier".to_string(),
        });
        return;
    }
    if !is_tla_ident(tokens[2]) {
        out.errors.push(DirectiveError {
            line,
            code: "DIRECTIVE_INVALID_IDENT",
            detail: format!("invalid identifier '{}' in @role history", tokens[2]),
        });
        return;
    }
    out.directives.push(Directive::RoleHistory {
        var: tokens[2].to_string(),
        line,
    });
}

fn parse_mitigates(tokens: &[&str], line: usize, out: &mut DirectiveParseResult) {
    if tokens.len() != 3 {
        out.errors.push(DirectiveError {
            line,
            code: "DIRECTIVE_ARITY_ERROR",
            detail: "@mitigates requires '<InvOrProp> <Hazard>'".to_string(),
        });
        return;
    }
    if !is_tla_ident(tokens[1]) || !is_tla_ident(tokens[2]) {
        out.errors.push(DirectiveError {
            line,
            code: "DIRECTIVE_INVALID_IDENT",
            detail: "@mitigates requires valid identifiers".to_string(),
        });
        return;
    }
    out.directives.push(Directive::Mitigates {
        property: tokens[1].to_string(),
        hazard: tokens[2].to_string(),
        line,
    });
}

fn parse_seam(tokens: &[&str], line: usize, out: &mut DirectiveParseResult) {
    if tokens.len() < 2 {
        out.errors.push(DirectiveError {
            line,
            code: "DIRECTIVE_MISSING_TARGET",
            detail: "@seam requires 'fault|command <Action>'".to_string(),
        });
        return;
    }
    let kind = match tokens[1] {
        "fault" => SeamKind::Fault,
        "command" => SeamKind::Command,
        other => {
            out.errors.push(DirectiveError {
                line,
                code: "DIRECTIVE_UNKNOWN_SEAM",
                detail: format!("unsupported @seam kind '{other}'; expected 'fault' or 'command'"),
            });
            return;
        }
    };
    if tokens.len() != 3 {
        out.errors.push(DirectiveError {
            line,
            code: "DIRECTIVE_ARITY_ERROR",
            detail: "@seam requires '<fault|command> <Action>'".to_string(),
        });
        return;
    }
    if !is_tla_ident(tokens[2]) {
        out.errors.push(DirectiveError {
            line,
            code: "DIRECTIVE_INVALID_IDENT",
            detail: format!("invalid action identifier '{}' in @seam", tokens[2]),
        });
        return;
    }
    out.directives.push(Directive::Seam {
        kind,
        action: tokens[2].to_string(),
        line,
    });
}

fn parse_domain(tokens: &[&str], line: usize, out: &mut DirectiveParseResult) {
    if tokens.len() != 3 {
        out.errors.push(DirectiveError {
            line,
            code: "DIRECTIVE_ARITY_ERROR",
            detail: "@domain requires '<Target> <Concept>'".to_string(),
        });
        return;
    }
    if !is_tla_ident(tokens[1]) || !is_tla_ident(tokens[2]) {
        out.errors.push(DirectiveError {
            line,
            code: "DIRECTIVE_INVALID_IDENT",
            detail: "@domain requires valid identifiers".to_string(),
        });
        return;
    }
    out.directives.push(Directive::Domain {
        target: tokens[1].to_string(),
        concept: tokens[2].to_string(),
        line,
    });
}

fn is_tla_ident(raw: &str) -> bool {
    let mut chars = raw.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_four_directives_and_canonicalizes() {
        let src = r#"---- MODULE M ----
\* @domain log HistoryLog
\* @seam command Append
\* @seam fault Crash
\* @mitigates Safety DataLoss
\* @role history log
\* @author Leslie Lamport
(*@ @role history ignoredBlock @*)
s == "\\* @role history ignoredStr"
====
\* @role history afterEnd
"#;
        let res = parse_directives_if_ext(src, true);
        assert!(res.errors.is_empty(), "{:?}", res.errors);
        assert_eq!(res.directives.len(), 5);
        assert_eq!(
            canonicalize_directives(&res.directives),
            "role:history:log\nmitigates:Safety:DataLoss\nseam:command:Append\nseam:fault:Crash\ndomain:log:HistoryLog\n"
        );
    }

    #[test]
    fn ext_off_returns_empty() {
        let src = "\\* @role history\n\\* @mitigates A\n";
        let res = parse_directives_if_ext(src, false);
        assert!(res.directives.is_empty());
        assert!(res.errors.is_empty());
    }

    #[test]
    fn rejects_missing_targets_and_bad_kinds() {
        let src = r#"---- MODULE Bad ----
\* @role history
\* @role prophecy p
\* @mitigates Inv
\* @seam network Drop
\* @domain x
\* @role history 123bad
====
"#;
        let res = parse_directives_if_ext(src, true);
        assert!(res.directives.is_empty());
        let codes: Vec<&str> = res.errors.iter().map(|e| e.code).collect();
        assert_eq!(
            codes,
            vec![
                "DIRECTIVE_MISSING_TARGET",
                "DIRECTIVE_UNKNOWN_ROLE",
                "DIRECTIVE_ARITY_ERROR",
                "DIRECTIVE_UNKNOWN_SEAM",
                "DIRECTIVE_ARITY_ERROR",
                "DIRECTIVE_INVALID_IDENT",
            ]
        );
    }

    #[test]
    fn ignores_nested_block_comments_and_trailing_directives() {
        let src = r#"---- MODULE Nested ----
(* outer (* inner *) \* @role history hidden *)
x == 1 \* @role history real
====
"#;
        let res = parse_directives_if_ext(src, true);
        assert!(res.errors.is_empty());
        assert_eq!(res.directives.len(), 1);
        assert_eq!(
            res.directives[0],
            Directive::RoleHistory {
                var: "real".to_string(),
                line: 3,
            }
        );
    }
}
