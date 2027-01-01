use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;

use tla_seal::{sha256_hex, to_hex, Sha256};
use tla_sema::directives::{canonicalize_directives, parse_directives_if_ext};
use tla_sema::spec::{Source, Spec};

use crate::options::RunOptions;

pub struct EvidenceInput<'a> {
    pub spec: &'a Spec,
    pub cfg_text: Option<&'a str>,
    pub ext_enabled: bool,
    pub release: &'a str,
    pub semantic_flags: &'a [(String, String)],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceDigest {
    pub hash: String,
    pub module_count: usize,
    pub module_names: Vec<String>,
}

const DISPLAY_ONLY_FLAGS: &[&str] = &[
    "--tlcrs-blueprint-json",
    "--tlcrs-blueprint-full",
    "--tlcrs-metrics-json",
    "--tlcrs-llm",
    "--tlcrs-trace-json",
    "--tlcrs-explain",
    "--tlcrs-html",
    "--tlcrs-mermaid",
    "--tlcrs-dump-mermaid",
    "--tlcrs-dump-mermaid-max",
    "--tlcrs-progress-json",
];

pub fn normalize_tla_code(source: &str) -> String {
    normalize_source(source, true)
}

pub fn normalize_cfg_text(source: &str) -> String {
    normalize_source(source, false)
}

fn normalize_source(source: &str, stop_at_eq: bool) -> String {
    let mut out = String::with_capacity(source.len());
    let mut block_depth = 0usize;
    for raw_line in source.lines() {
        if stop_at_eq && block_depth == 0 && is_module_terminator(raw_line) {
            break;
        }
        let cleaned = strip_line_comments(raw_line, &mut block_depth);
        let collapsed = collapse_ascii_ws(&cleaned);
        if !collapsed.is_empty() {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(&collapsed);
        }
    }
    out
}

fn is_module_terminator(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.len() >= 4 && trimmed.bytes().take(4).all(|b| b == b'=')
}

fn strip_line_comments(line: &str, block_depth: &mut usize) -> String {
    let bytes = line.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    let mut in_string = false;
    while i < bytes.len() {
        if *block_depth > 0 {
            if bytes[i] == b'(' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
                *block_depth += 1;
                i += 2;
            } else if bytes[i] == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b')' {
                *block_depth -= 1;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        if in_string {
            out.push(bytes[i]);
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                out.push(bytes[i + 1]);
                i += 2;
            } else {
                if bytes[i] == b'"' {
                    in_string = false;
                }
                i += 1;
            }
            continue;
        }
        if bytes[i] == b'"' {
            in_string = true;
            out.push(bytes[i]);
            i += 1;
            continue;
        }
        if bytes[i] == b'\\' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            break;
        }
        if bytes[i] == b'(' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            *block_depth += 1;
            out.push(b' ');
            i += 2;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_default()
}

fn collapse_ascii_ws(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut in_string = false;
    let mut pending_space = false;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if in_string {
            if pending_space && !out.is_empty() {
                out.push(b' ');
            }
            pending_space = false;
            out.push(b);
            if b == b'\\' && i + 1 < bytes.len() {
                out.push(bytes[i + 1]);
                i += 2;
            } else {
                if b == b'"' {
                    in_string = false;
                }
                i += 1;
            }
            continue;
        }
        if b.is_ascii_whitespace() {
            pending_space = true;
            i += 1;
            continue;
        }
        if pending_space && !out.is_empty() {
            out.push(b' ');
        }
        pending_space = false;
        if b == b'"' {
            in_string = true;
        }
        out.push(b);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_default()
}

pub fn collect_semantic_flags(options: &RunOptions) -> Vec<(String, String)> {
    let mut flags: Vec<(String, String)> = options
        .hashed
        .iter()
        .filter(|(k, _)| !DISPLAY_ONLY_FLAGS.contains(&k.as_str()))
        .cloned()
        .collect();
    flags.push((
        "check_deadlock".to_string(),
        if options.check_deadlock { "1" } else { "0" }.to_string(),
    ));
    flags.push((
        "tlcrs_ext".to_string(),
        if options.ext.ext.unwrap_or(true) {
            "1"
        } else {
            "0"
        }
        .to_string(),
    ));
    flags.push((
        "tlcrs_machine_closure".to_string(),
        if options.ext.check_machine_closure.unwrap_or(true) {
            "1"
        } else {
            "0"
        }
        .to_string(),
    ));
    flags.sort();
    flags.dedup();
    flags
}

pub fn compute_evidence_hash(input: &EvidenceInput<'_>) -> Result<EvidenceDigest, String> {
    let mut modules: BTreeMap<String, (String, String)> = BTreeMap::new();
    for unit in &input.spec.units {
        let raw = match &unit.source {
            Source::Standard(_) => continue,
            Source::File(path) => fs::read_to_string(path).map_err(|err| {
                format!(
                    "Cannot read module {} at {}: {err}",
                    unit.name,
                    path.display()
                )
            })?,
            Source::Extracted(text) => text.as_ref().to_string(),
        };
        let norm_code = normalize_tla_code(&raw);
        let code_hash = sha256_hex(norm_code.as_bytes());
        let dir_res = parse_directives_if_ext(&raw, input.ext_enabled);
        let dir_canon = canonicalize_directives(&dir_res.directives);
        modules.insert(unit.name.clone(), (code_hash, dir_canon));
    }

    let mut hasher = Sha256::new();
    let mut buf = String::new();
    let _ = writeln!(buf, "tlcrs.evidence.v1");
    let _ = writeln!(buf, "release:{}", input.release);
    let _ = writeln!(buf, "ext:{}", if input.ext_enabled { 1 } else { 0 });
    for (mod_name, (code_hash, dir_canon)) in &modules {
        let _ = writeln!(buf, "module:{mod_name}");
        let _ = writeln!(buf, "code:{code_hash}");
        let _ = writeln!(buf, "directives_len:{}", dir_canon.len());
        buf.push_str(dir_canon);
        buf.push('\n');
    }
    match input.cfg_text {
        Some(cfg) => {
            let cfg_norm = normalize_cfg_text(cfg);
            let _ = writeln!(buf, "cfg:{}", sha256_hex(cfg_norm.as_bytes()));
        }
        None => {
            let _ = writeln!(buf, "cfg:none");
        }
    }
    let mut sorted_flags: Vec<&(String, String)> = input.semantic_flags.iter().collect();
    sorted_flags.sort();
    sorted_flags.dedup();
    for (k, v) in sorted_flags {
        let _ = writeln!(buf, "flag:{k}={v}");
    }
    hasher.update(buf.as_bytes());

    let module_names: Vec<String> = modules.keys().cloned().collect();
    let module_count = module_names.len();
    Ok(EvidenceDigest {
        hash: format!("sha256:{}", to_hex(&hasher.finish())),
        module_count,
        module_names,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_tla_code_strips_prose_and_nested_comments() {
        let a = "---- MODULE M ----\n\\* prose one\nInit == x = 0 (* outer (* inner *) end *)\nNext == x' = x\n====\npost prose a\n";
        let b = "---- MODULE M ----\n\\* different prose\nInit  ==   x = 0\nNext ==   x' = x\n====\npost prose b\n";
        assert_eq!(normalize_tla_code(a), normalize_tla_code(b));
    }

    #[test]
    fn normalize_tla_code_preserves_strings_with_comment_tokens() {
        let a = "Init == s = \"a \\* b   c\"\n====\n";
        let b = "Init == s = \"a \\* b c\"\n====\n";
        assert_ne!(normalize_tla_code(a), normalize_tla_code(b));
        assert!(normalize_tla_code(a).contains("\\* b   c"));
    }

    #[test]
    fn normalize_cfg_text_strips_comments_and_whitespace() {
        let a = "\\* comment a\nINIT   Init\n(* block *) NEXT Next\n";
        let b = "INIT Init\nNEXT Next\n";
        assert_eq!(normalize_cfg_text(a), normalize_cfg_text(b));
    }
}
