use std::fs;
use std::path::Path;

use tla_msg::sink;

use crate::llm::{self, ExplainTarget, LlmTarget, Requested};
use crate::{mcp, pcal_cmd, sany_cmd};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Pcal(pcal_cmd::PcalArgs),
    Sany(sany_cmd::SanyArgs),
    Mcp,
    McpConfig(mcp::HostTarget),
}

pub fn try_parse(
    args: &[String],
    lookup: &dyn Fn(&str) -> Option<String>,
) -> Option<Result<Command, String>> {
    let has_pcal = args.iter().any(|a| a == pcal_cmd::OPTION_PCAL);
    let has_sany = args.iter().any(|a| a == sany_cmd::OPTION_SANY);
    let has_mcp = args.iter().any(|a| a == mcp::OPTION_MCP);
    let has_mcp_cfg = args.iter().any(|a| {
        a == mcp::OPTION_MCP_CONFIG || a.starts_with(&format!("{}=", mcp::OPTION_MCP_CONFIG))
    });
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
        return Some(mcp::parse_mcp_args(args).map(|()| Command::Mcp));
    }
    Some(mcp::parse_config_args(args).map(Command::McpConfig))
}

pub fn execute(command: &Command) -> i32 {
    match command {
        Command::Pcal(args) => pcal_cmd::execute(args),
        Command::Sany(args) => sany_cmd::execute(args),
        Command::Mcp => mcp::serve_stdio(),
        Command::McpConfig(target) => mcp::print_mcp_config(target),
    }
}

pub fn emit_subcmd_output(
    ux: &Requested,
    default_stdout: &str,
    default_stderr: &str,
    llm_tsv: &str,
    coach_text: &str,
) {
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
            }
        }
        Some(ExplainTarget::Off) | None => {}
    }
}

pub fn parse_line_col(text: &str) -> Option<(usize, usize)> {
    let lower = text.to_ascii_lowercase();
    let idx = lower.find("line ")?;
    let after_line = &lower[idx + 5..];
    let line_digits: String = after_line
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    let line_num: usize = line_digits.parse().ok()?;
    let rest = &after_line[line_digits.len()..];
    let col_num = if let Some(cidx) = rest.find("column ").or_else(|| rest.find("col ")) {
        let skip = if rest[cidx..].starts_with("column ") {
            7
        } else {
            4
        };
        let col_digits: String = rest[cidx + skip..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        col_digits.parse().unwrap_or(1)
    } else {
        1
    };
    Some((line_num.max(1), col_num.max(1)))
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
