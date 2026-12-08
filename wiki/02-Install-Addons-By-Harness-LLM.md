# Chapter 2 — Add-ons by Harness — LLM Edition (`02-Install-Addons-By-Harness-LLM`)

> **Human Edition**: [`02-Install-Addons-By-Harness`](./02-Install-Addons-By-Harness)

## 1. `5W2H` Execution Header

```text
WHO=llm-agent
WHAT=INSTALL_ADDONS_ONLY_BY_HARNESS
WHEN=tlc-rs-present-and-harness-integration-requested
WHERE=user-home-harness-plugin-dir
WHY=attach-skill-mcp-and-mermaid-without-touching-core-binary
HOW=tlc-rs-plugin-or-native-github-manifest
HOW_MUCH=harnesses=7+external,core_binary_overwrites=0
```

## 2. Prerequisite Check (`Add-ons Manager Only`)

| Check | Action if Missing |
| :--- | :--- |
| `command -v tlc-rs-plugin` | Run `brew tap samuraisatoshi/tap && brew trust samuraisatoshi/tap && brew install tlc-rs-addons` or verify `SHA256SUMS.txt` and extract `tlc-rs-addons-<TAG>.tar.gz` to `$HOME/.local`. |
| `command -v tlc-rs` | Run [`01-Install-tlc-rs-LLM`](./01-Install-tlc-rs-LLM) first, or pass `TLCRS_BIN=/abs/path/to/tlc-rs`. |

## 3. Per-Harness Deterministic Dispatch and Workflow Matrix

| Harness ID | Install Command (Add-on Only) | Installed Artifacts | Primary Agent Loop & Benefit | Uninstall Command |
| :--- | :--- | :--- | :--- | :--- |
| `claude` (Native) | `/plugin marketplace add samuraisatoshi/tlc-rs` then `/plugin install tlc-rs` | Managed by Claude Code `.claude-plugin/` | `tlcrs_sany_check` -> `tlcrs_check_run` (`5W2H` `STEP_DELTA`, `~90%` fewer tokens) | `/plugin uninstall tlc-rs` |
| `claude` (CLI) | `tlc-rs-plugin install claude` | `~/.claude/skills/tlc-rs/` (+ `tlc-rs --tlcrs-mcp-config claude`) | Lazy `SKILL.md` + STDIO MCP pre-edit safety proof | `tlc-rs-plugin uninstall claude` |
| `antigravity` | `tlc-rs-plugin install antigravity` | `~/.gemini/config/plugins/tlc-rs/{plugin.json,mcp_config.json,rules/,skills/}` | Mandatory `VALID_EXHAUSTIVE` gate before parallel subagents | `tlc-rs-plugin uninstall antigravity` |
| `opencode` | `tlc-rs-plugin install opencode` | `~/.config/opencode/skills/tlc-rs/` (+ `tlc-rs --tlcrs-mcp-config opencode`) | `< 5 ms` terminal SANY + `tlcrs.trace.v1` JSON to unit test | `tlc-rs-plugin uninstall opencode` |
| `hermes` | `tlc-rs-plugin install hermes` | `~/.hermes/plugins/tlc-rs/{plugin.yaml,skills/tlc-rs/}` | Confined `--tlcrs-mcp-root` + async `tlcrs_runs_query` (`KEEP\|PAUSE\|STOP`) | `tlc-rs-plugin uninstall hermes` |
| `cursor` | `tlc-rs-plugin install cursor` | `~/.cursor/plugins/tlc-rs/` + `~/.cursor/skills/tlc-rs/` + `~/.cursor/mcp.json` | IDE MCP + native `--tlcrs-mermaid` `stateDiagram-v2` PR charts | `tlc-rs-plugin uninstall cursor` |
| `codex` | `tlc-rs-plugin install codex` | `~/.codex/plugins/tlc-rs/{plugin.json,mcp.json,config.toml.example,skills/}` | Sandboxed CLI preflight + exhaustive BFS gate | `tlc-rs-plugin uninstall codex` |
| `grok` | `tlc-rs-plugin install grok` | `~/.grok/plugins/tlc-rs/{plugin.json,.mcp.json,skills/tlc-rs/}` | Autonomous MCP `exit=0` + `proof=yes` patch gate | `tlc-rs-plugin uninstall grok` |
| `external` | None (`0` files needed) | Invoke `tlc-rs -workers auto -coverage 1 --tlcrs-llm` or `--tlcrs-mcp-mode readonly` | Zero-JVM CI/CD regression gate (`0` OpenJDK overhead) | N/A |

## 4. Mandatory Agent Rules

1. Install only the specific `<harness>` requested by the user.
2. Do not pass `all` unless the user explicitly requests every harness.
3. Run `tlc-rs-plugin status` after installation to confirm `installed` state.
4. Do not delete directories lacking `.tlcrs-plugin-managed` (`tlc-rs-plugin uninstall` enforces this guard automatically).
5. Set `TLCRS_BIN=/abs/path/to/tlc-rs` before `tlc-rs-plugin install` if `tlc-rs` resides outside standard `PATH`.
