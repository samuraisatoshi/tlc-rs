pub mod jsonrpc;
pub mod tools;

use std::io::{self, BufReader};

use crate::llm::json::json_escape;
use jsonrpc::{parse_json, read_message, rpc_err, rpc_ok, write_message, JVal};
use tools::{call_tool, tools_list_json};

pub const OPTION_MCP: &str = "--tlcrs-mcp";
pub const OPTION_MCP_CONFIG: &str = "--tlcrs-mcp-config";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostTarget {
    Claude,
    OpenCode,
    Antigravity,
    All,
}

pub fn parse_config_args(args: &[String]) -> Result<HostTarget, String> {
    let mut target: Option<HostTarget> = None;
    let mut idx = 0usize;
    while idx < args.len() {
        let arg = &args[idx];
        idx += 1;
        if let Some((_, inline)) = arg.split_once('=') {
            if arg.starts_with(OPTION_MCP_CONFIG) {
                target = Some(parse_host(inline)?);
                continue;
            }
        }
        if arg == OPTION_MCP_CONFIG {
            if let Some(next) = args.get(idx) {
                if !next.starts_with('-') {
                    idx += 1;
                    target = Some(parse_host(next)?);
                }
            }
            continue;
        }
        return Err(format!(
            "Error: unrecognized --tlcrs-mcp-config argument: {arg}"
        ));
    }
    Ok(target.unwrap_or(HostTarget::All))
}

fn parse_host(raw: &str) -> Result<HostTarget, String> {
    match raw.to_ascii_lowercase().as_str() {
        "claude" | "claude-code" | "claude-desktop" => Ok(HostTarget::Claude),
        "opencode" | "open-code" => Ok(HostTarget::OpenCode),
        "antigravity" | "agy" => Ok(HostTarget::Antigravity),
        "all" => Ok(HostTarget::All),
        _ => Err(format!(
            "Error: --tlcrs-mcp-config expects 'claude', 'opencode', 'antigravity', or 'all' (got '{raw}')."
        )),
    }
}

pub fn parse_mcp_args(args: &[String]) -> Result<(), String> {
    for arg in args {
        if arg != OPTION_MCP {
            return Err(format!(
                "Error: --tlcrs-mcp takes no extra arguments (got '{arg}')."
            ));
        }
    }
    Ok(())
}

pub fn print_mcp_config(target: &HostTarget) -> i32 {
    let bin = std::env::current_exe()
        .ok()
        .and_then(|p| p.canonicalize().ok())
        .map_or_else(|| "tlc-rs".to_string(), |p| p.display().to_string());
    let bin_esc = json_escape(&bin);

    let claude = format!(
        "# Claude Code CLI:\nclaude mcp add tlc-rs -- \"{bin_esc}\" --tlcrs-mcp\n\n# Claude Code (.mcp.json) / Claude Desktop (claude_desktop_config.json):\n{{\n  \"mcpServers\": {{\n    \"tlc-rs\": {{\n      \"command\": \"{bin_esc}\",\n      \"args\": [\"--tlcrs-mcp\"]\n    }}\n  }}\n}}"
    );
    let opencode = format!(
        "# OpenCode CLI / Desktop (opencode.json):\n{{\n  \"$schema\": \"https://opencode.ai/config.json\",\n  \"mcp\": {{\n    \"tlc-rs\": {{\n      \"type\": \"local\",\n      \"command\": [\"{bin_esc}\", \"--tlcrs-mcp\"],\n      \"enabled\": true\n    }}\n  }}\n}}"
    );
    let antigravity = format!(
        "# Antigravity (mcp_config.json):\n{{\n  \"mcpServers\": {{\n    \"tlc-rs\": {{\n      \"command\": \"{bin_esc}\",\n      \"args\": [\"--tlcrs-mcp\"]\n    }}\n  }}\n}}"
    );

    match target {
        HostTarget::Claude => println!("{claude}"),
        HostTarget::OpenCode => println!("{opencode}"),
        HostTarget::Antigravity => println!("{antigravity}"),
        HostTarget::All => println!("{claude}\n\n{opencode}\n\n{antigravity}"),
    }
    0
}

pub fn serve_stdio() -> i32 {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = BufReader::new(stdin.lock());
    let mut writer = stdout.lock();
    loop {
        match read_message(&mut reader) {
            Ok(Some((raw, framing))) => {
                if let Some(reply) = handle_rpc(&raw) {
                    if write_message(&mut writer, framing, &reply).is_err() {
                        break;
                    }
                }
            }
            Ok(None) => break,
            Err(err) => {
                let msg = rpc_err("null", -32700, &format!("parse/framing error: {err}"));
                let _ = write_message(&mut writer, jsonrpc::Framing::Line, &msg);
                break;
            }
        }
    }
    0
}

pub fn handle_rpc(raw: &str) -> Option<String> {
    let doc = match parse_json(raw) {
        Ok(v) => v,
        Err(e) => return Some(rpc_err("null", -32700, &format!("Invalid JSON: {e}"))),
    };
    let id_opt = doc.get("id");
    let Some(method) = doc.get("method").and_then(JVal::as_str) else {
        let id = id_opt.map_or_else(|| "null".to_string(), JVal::to_id_json);
        return Some(rpc_err(&id, -32600, "Missing 'method' in JSON-RPC request"));
    };
    let id_json = id_opt?.to_id_json();
    let params = doc.get("params");

    match method {
        "initialize" => {
            let requested = params
                .and_then(|p| p.get("protocolVersion"))
                .and_then(JVal::as_str)
                .unwrap_or("2024-11-05");
            let version = match requested {
                "2025-06-18" | "2025-03-26" | "2024-11-05" => requested,
                _ => "2024-11-05",
            };
            let res = format!(
                "{{\"protocolVersion\":\"{}\",\"capabilities\":{{\"tools\":{{\"listChanged\":false}}}},\"serverInfo\":{{\"name\":\"tlc-rs\",\"version\":\"{}\"}}}}",
                json_escape(version),
                json_escape(env!("CARGO_PKG_VERSION"))
            );
            Some(rpc_ok(&id_json, &res))
        }
        "ping" => Some(rpc_ok(&id_json, "{}")),
        "tools/list" => Some(rpc_ok(&id_json, tools_list_json())),
        "resources/list" => Some(rpc_ok(&id_json, "{\"resources\":[]}")),
        "prompts/list" => Some(rpc_ok(&id_json, "{\"prompts\":[]}")),
        "tools/call" => {
            let Some(tool_name) = params.and_then(|p| p.get("name")).and_then(JVal::as_str) else {
                return Some(rpc_err(
                    &id_json,
                    -32602,
                    "Missing tool 'name' in tools/call",
                ));
            };
            let tool_args = params.and_then(|p| p.get("arguments"));
            match call_tool(tool_name, tool_args) {
                Ok((text, is_err)) => {
                    let result = format!(
                        "{{\"content\":[{{\"type\":\"text\",\"text\":\"{}\"}}],\"isError\":{}}}",
                        json_escape(&text),
                        if is_err { "true" } else { "false" }
                    );
                    Some(rpc_ok(&id_json, &result))
                }
                Err(msg) => Some(rpc_err(&id_json, -32602, &msg)),
            }
        }
        _ => Some(rpc_err(
            &id_json,
            -32601,
            &format!("Method not found: {method}"),
        )),
    }
}
