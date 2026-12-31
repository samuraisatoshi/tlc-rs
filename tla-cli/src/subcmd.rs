use std::fs;
use std::path::Path;

use tla_msg::sink;

use crate::llm::{self, ExplainTarget, LlmTarget, Requested};
use crate::{mcp, pcal_cmd, sany_cmd};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Version,
    Pcal(pcal_cmd::PcalArgs),
    Sany(sany_cmd::SanyArgs),
    Mcp(mcp::McpPolicy),
    McpConfig(mcp::HostTarget),
}

pub fn try_parse(
    args: &[String],
    lookup: &dyn Fn(&str) -> Option<String>,
) -> Option<Result<Command, String>> {
    if let [only] = args {
        if matches!(only.as_str(), "--version" | "-V" | "--tlcrs-version") {
            return Some(Ok(Command::Version));
        }
    }
    let mut has_pcal = false;
    let mut has_sany = false;
    let mut has_mcp = false;
    let mut has_mcp_cfg = false;
    let mut idx = 0usize;
    while idx < args.len() {
        let a = args[idx].as_str();
        idx += 1;
        if a == "--" {
            break;
        }
        if a == pcal_cmd::OPTION_PCAL {
            has_pcal = true;
        } else if a == sany_cmd::OPTION_SANY {
            has_sany = true;
        } else if a == mcp::OPTION_MCP {
            has_mcp = true;
        } else if a == mcp::OPTION_MCP_CONFIG
            || a.starts_with(&format!("{}=", mcp::OPTION_MCP_CONFIG))
        {
            has_mcp_cfg = true;
            if a == mcp::OPTION_MCP_CONFIG && args.get(idx).is_some_and(|n| !n.starts_with('-')) {
                idx += 1;
            }
        } else if option_takes_separate_value(a) {
            idx += 1;
        }
    }
    let count = usize::from(has_pcal)
        + usize::from(has_sany)
        + usize::from(has_mcp)
        + usize::from(has_mcp_cfg);
    if count == 0 {
        return None;
    }
    if count > 1 {
        return Some(Err(
            "Error: cannot combine multiple standalone --tlcrs-* subcommands in one call."
                .to_string(),
        ));
    }
    if has_pcal {
        return Some(pcal_cmd::parse_args(args, lookup).map(Command::Pcal));
    }
    if has_sany {
        return Some(sany_cmd::parse_args(args, lookup).map(Command::Sany));
    }
    if has_mcp {
        return Some(mcp::parse_mcp_args(args).map(Command::Mcp));
    }
    Some(mcp::parse_config_args(args).map(Command::McpConfig))
}

fn option_takes_separate_value(opt: &str) -> bool {
    matches!(
        opt,
        "-lncheck"
            | "-config"
            | "-coverage"
            | "-checkpoint"
            | "-depth"
            | "-seed"
            | "-aril"
            | "-maxSetSize"
            | "-recover"
            | "-metadir"
            | "-userFile"
            | "-workers"
            | "-workers-min"
            | "-workers-max"
            | "-dfid"
            | "-fp"
            | "-fpmem"
            | "-fpbits"
            | "--tlcrs-priority"
            | "--tlcrs-report-html"
            | "--tlcrs-dump-mermaid-max"
            | "--tlcrs-max-time"
            | "--tlcrs-max-output"
            | "--tlcrs-max-memory"
            | "--tlcrs-max-disk"
            | "--tlcrs-home"
            | "--tlcrs-history-keep"
            | "--tlcrs-history-max-size"
            | "--tlcrs-mcp-root"
            | "--tlcrs-mcp-mode"
            | "--tlcrs-ontology-turtle"
            | "--tlcrs-ontology-lean"
            | "--tlcrs-inductive-smt"
            | "--tlcrs-proof-cert"
    )
}

pub fn execute(command: &Command) -> i32 {
    match command {
        Command::Version => {
            sink::println(&format!("{} (TLC2 1.8.0 rev: 8650790)", crate::RELEASE));
            0
        }
        Command::Pcal(args) => pcal_cmd::execute(args),
        Command::Sany(args) => sany_cmd::execute(args),
        Command::Mcp(policy) => mcp::serve_stdio(policy),
        Command::McpConfig(target) => mcp::print_mcp_config(target),
    }
}

pub fn emit_subcmd_output(
    ux: &Requested,
    default_stdout: &str,
    default_stderr: &str,
    llm_tsv: &str,
    coach_text: &str,
) -> bool {
    let mut ok = true;
    let suppress_default = ux.suppress_stdout();
    if !suppress_default {
        for line in default_stdout.lines() {
            sink::println(line);
        }
        for line in default_stderr.lines() {
            sink::eprintln(line);
        }
    }
    match &ux.llm {
        Some(LlmTarget::Stdout) => {
            for line in llm_tsv.lines() {
                println!("{line}");
            }
        }
        Some(LlmTarget::File(path)) => {
            if let Err(err) = llm::write_atomic(path, llm_tsv) {
                sink::eprintln(&format!("Error: cannot write --tlcrs-llm file: {err}"));
                ok = false;
            }
        }
        Some(LlmTarget::Off) | None => {}
    }
    let llm_already_stdout = matches!(ux.llm, Some(LlmTarget::Stdout));
    match &ux.explain {
        Some(ExplainTarget::HumanStdout) => {
            for line in coach_text.lines() {
                println!("{line}");
            }
        }
        Some(ExplainTarget::LlmStdout) => {
            if !llm_already_stdout {
                for line in llm_tsv.lines() {
                    println!("{line}");
                }
            }
        }
        Some(ExplainTarget::AutoStdout) => {
            if llm::is_agent_environment() {
                if !llm_already_stdout {
                    for line in llm_tsv.lines() {
                        println!("{line}");
                    }
                }
            } else {
                for line in coach_text.lines() {
                    println!("{line}");
                }
            }
        }
        Some(ExplainTarget::File(path)) => {
            if let Err(err) = llm::write_atomic(path, coach_text) {
                sink::eprintln(&format!("Error: cannot write --tlcrs-explain file: {err}"));
                ok = false;
            }
        }
        Some(ExplainTarget::Off) | None => {}
    }
    ok
}

pub fn parse_line_col(text: &str) -> Option<(usize, usize)> {
    let lower = text.to_ascii_lowercase();
    let mut from = 0usize;
    while let Some(rel) = lower[from..].find("line ") {
        let after_idx = from + rel + 5;
        let after_line = &lower[after_idx..];
        let line_digits: String = after_line
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if let Ok(line_num) = line_digits.parse::<usize>() {
            let rest = &after_line[line_digits.len()..];
            let col_num = parse_col_after_line(rest).unwrap_or(1);
            return Some((line_num.max(1), col_num.max(1)));
        }
        from = after_idx;
    }
    None
}

fn parse_col_after_line(rest: &str) -> Option<usize> {
    let mut from = 0usize;
    while from < rest.len() {
        let next_column = rest[from..].find("column ").map(|p| (from + p, 7));
        let next_col = rest[from..].find("col ").map(|p| (from + p, 4));
        let (pos, skip) = match (next_column, next_col) {
            (Some(a), Some(b)) => {
                if a.0 <= b.0 {
                    a
                } else {
                    b
                }
            }
            (Some(a), None) => a,
            (None, Some(b)) => b,
            (None, None) => return None,
        };
        let digits: String = rest[pos + skip..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if let Ok(col) = digits.parse::<usize>() {
            return Some(col);
        }
        from = pos + skip;
    }
    None
}

pub fn render_source_excerpt(path: &Path, target_line: usize) -> Option<String> {
    let content = fs::read_to_string(path).ok()?;
    let lines: Vec<&str> = content.lines().collect();
    if target_line == 0 || target_line > lines.len() {
        return None;
    }
    let start = target_line.saturating_sub(2).max(1);
    let end = (target_line + 2).min(lines.len());
    let mut out = format!("  Source ({}:{target_line}):\n", path.display());
    for lno in start..=end {
        let marker = if lno == target_line { ">>" } else { "  " };
        out.push_str(&format!("  {marker} {lno:>4} | {}\n", lines[lno - 1]));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_flags_parse_to_version_command_and_exit_zero() {
        for flag in ["--version", "-V", "--tlcrs-version"] {
            let args = vec![flag.to_string()];
            let parsed = try_parse(&args, &|_| None);
            assert_eq!(parsed, Some(Ok(Command::Version)));
        }
        sink::reset();
        sink::set_echo(false);
        assert_eq!(execute(&Command::Version), 0);
        let out = sink::take().join("\n");
        assert!(out.starts_with("tlc-rs ") && out.contains("TLC2 1.8.0"));
    }
}
