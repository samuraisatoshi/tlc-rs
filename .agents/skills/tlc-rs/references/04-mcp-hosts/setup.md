# Standalone MCP Setup for Agent Hosts (ASD-STE100)

## Host Independence

`tlc-rs --tlcrs-mcp` runs a native STDIO JSON-RPC `2.0` MCP server inside the `tlc-rs` binary.
It requires zero external runtimes (no Java, no Node.js, no Python, and no external orchestrator).

## Quick Setup Commands

| Host | Setup Command or Config File |
| :--- | :--- |
| **Claude Code CLI** | `claude mcp add tlc-rs -- tlc-rs --tlcrs-mcp` |
| **Claude Desktop / `.mcp.json`** | Run `tlc-rs --tlcrs-mcp-config claude` and paste into `.mcp.json`. |
| **OpenCode CLI / Desktop** | Run `tlc-rs --tlcrs-mcp-config opencode` and merge into `opencode.json` or `opencode.jsonc`. |
| **Antigravity** | Run `tlc-rs --tlcrs-mcp-config antigravity` and merge into `mcp_config.json`. |

## Exposed MCP Tools

| Tool Name | Purpose |
| :--- | :--- |
| `tlcrs_sany_check` | Validate `.tla` and `.cfg` syntax and semantics in milliseconds. |
| `tlcrs_spec_audit` | Run `--tlcrs-audit` static quality checks (`exit=0` or `exit=5`, `proof=no`). |
| `tlcrs_ontology_check` | Run `--tlcrs-ontology` gap checks and optional confined exports (`exit=0` or `exit=6`, `proof=no`). |
| `tlcrs_pcal_translate` | Translate PlusCal (`--algorithm`) or check CRC-32 drift without JVM. |
| `tlcrs_check_run` | Run bounded model checking (`ext`, `check_machine_closure`) returning `5W2H` + `tlcrs.trace.v1`. |
| `tlcrs_runs_query` | Query `250 ms` live telemetry and `DECISION` (`KEEP\|PAUSE\|STOP\|STOP_OR_PAUSE`). |
| `tlcrs_runs_control` | Send cooperative `pause` (atomic checkpoint), `stop`, or `list` for managed runs. |
