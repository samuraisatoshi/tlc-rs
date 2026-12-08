# Chapter 2 — Install Add-ons and Workflows by AI Harness

> **LLM Edition**: Read [`02-Install-Addons-By-Harness-LLM`](./02-Install-Addons-By-Harness-LLM) for the deterministic per-harness installation and workflow matrix.

This chapter installs **only** the optional add-ons (`tlc-rs-plugin`, `tlc-rs-mermaid`, skill bundles, and MCP definitions) and explains how each AI harness uses `tlc-rs`.  
Do not reinstall the core `tlc-rs` binary if `tlc-rs` is already available on your `PATH`.

---

## 1. How Each Harness Uses `tlc-rs` and Key Engineering Benefits

| AI Harness | Runtime Integration | Daily Agent Workflow | Engineering & Team Benefit |
| :--- | :--- | :--- | :--- |
| **Claude Code (`claude`)** | Native GitHub Marketplace plugin + lazy `SKILL.md` + STDIO MCP (`tlc-rs --tlcrs-mcp`). | Runs `tlcrs_sany_check` on every `.tla`/`.cfg` edit and `tlcrs_check_run` for `5W2H` `STEP_DELTA` traces. | Eliminates hallucinated concurrency logic before code edits and saves `~90%` context tokens vs raw TLC logs. |
| **Google Antigravity (`agy`)** | `~/.gemini/config/plugins/tlc-rs/` rules + progressive `SKILL.md` + native MCP server. | Enforces `VALID_EXHAUSTIVE` and `dead_count=0` state-machine proofs before spawning parallel subagents. | Prevents multi-agent merge conflicts and shared-state race conditions across parallel tasks. |
| **OpenCode (`opencode`)** | `~/.config/opencode/skills/tlc-rs/` + STDIO MCP + `--tlcrs-llm` terminal output. | Executes `< 5 ms` SANY preflight, multi-core BFS checks, and `tlcrs.trace.v1` JSON counterexample dumps. | Delivers sub-`10 ms` terminal edit-verify feedback and direct counterexample-to-unit-test generation. |
| **Hermes (`hermes`)** | `~/.hermes/plugins/tlc-rs/plugin.yaml` with workspace-confined `--tlcrs-mcp-root`. | Launches background `async_run: true` jobs and polls `250 ms` telemetry via `tlcrs_runs_query` (`KEEP\|PAUSE\|STOP`). | Runs multi-million-state checks autonomously with hard time/RAM limits and lossless checkpoint pause/resume. |
| **Cursor (`cursor`)** | `~/.cursor/mcp.json` + `.cursor/skills/tlc-rs/` + native `--tlcrs-mermaid` diagrams. | Verifies protocol specs inside IDE chat and renders `stateDiagram-v2` charts alongside PR diffs. | Gives Tech Leads visual state-transition diagrams and shortest-path bug traces during code review. |
| **OpenAI Codex & Grok** | `~/.codex/plugins/tlc-rs/` and `~/.grok/plugins/tlc-rs/` skill + MCP bundles. | Runs confined `tlcrs_sany_check` and `tlcrs_check_run` loops inside CLI sandboxes. | Guarantees machine-checked `exit=0` and `proof=yes` gates before autonomous patch submission. |
| **CI/CD & Custom Bots** | Direct `tlc-rs` binary (`0` plugins) or `--tlcrs-mcp-mode readonly`. | Runs `tlc-rs -workers auto -coverage 1 --tlcrs-llm --tlcrs-trace-json=trace.json <Spec.tla>`. | Blocks state-machine and financial-rule regressions on every PR with zero OpenJDK container overhead. |

---

## 2. Install the Add-ons Manager (`Without Overwriting tlc-rs`)

Choose one method to get `tlc-rs-plugin` and `tlc-rs-mermaid`:

1. **Via Homebrew (`macOS` and `Linux`)**:
   ```sh
   brew tap samuraisatoshi/tap
   brew trust samuraisatoshi/tap
   brew install tlc-rs-addons
   ```
2. **From the `tlc-rs-addons` Release Archive (`No Homebrew`)**:
   Download `tlc-rs-addons-v<VERSION>.tar.gz` and `SHA256SUMS.txt` from [GitHub Releases](https://github.com/samuraisatoshi/tlc-rs/releases/latest), verify the digest, and extract into `$HOME/.local`.

> **Note**: If you do not have `tlc-rs` yet, run `install.sh --host <harness>` from [`01-Install-tlc-rs`](./01-Install-tlc-rs) to install both in one command.

---

## 3. Install Plugins by Harness Type

Select only the harnesses that you use on your machine:

### 3.1 Google Antigravity (`agy`)

1. Install the Antigravity plugin bundle (`rules/AGENTS.md` + `SKILL.md` + lazy references + stdio MCP config):
   ```sh
   tlc-rs-plugin install antigravity
   ```
2. Target path created: `~/.gemini/config/plugins/tlc-rs/`.

### 3.2 Claude Code (`claude`)

Choose either Claude Code's native GitHub Marketplace command or `tlc-rs-plugin`:

1. **Option A — Native GitHub Marketplace inside Claude Code (`0` shell scripts)**:
   ```text
   /plugin marketplace add samuraisatoshi/tlc-rs
   /plugin install tlc-rs
   ```
2. **Option B — Via `tlc-rs-plugin` CLI**:
   ```sh
   tlc-rs-plugin install claude
   ```
3. Target path created (Option B): `~/.claude/skills/tlc-rs/` (pair with `tlc-rs --tlcrs-mcp-config claude` for MCP).

### 3.3 OpenCode (`opencode`)

1. Install the OpenCode skill tree:
   ```sh
   tlc-rs-plugin install opencode
   ```
2. Target path created: `~/.config/opencode/skills/tlc-rs/` (pair with `tlc-rs --tlcrs-mcp-config opencode` for MCP).

### 3.4 Hermes (`hermes`)

1. Install the Hermes plugin manifest (`plugin.yaml` with `tlc-rs` path resolved) and skill bundle:
   ```sh
   tlc-rs-plugin install hermes
   ```
2. Target path created: `~/.hermes/plugins/tlc-rs/`.

### 3.5 OpenAI Codex (`codex`)

1. Install the Codex skill bundle and TOML MCP snippet:
   ```sh
   tlc-rs-plugin install codex
   ```
2. Target path created: `~/.codex/plugins/tlc-rs/`.
3. Run `tlc-rs --tlcrs-mcp-config codex` to print the TOML snippet for `~/.codex/config.toml`.

### 3.6 Grok Build CLI / Grok Bot (`grok`)

1. Install the Grok plugin manifest, MCP definition, and skill bundle:
   ```sh
   tlc-rs-plugin install grok
   ```
2. Target path created: `~/.grok/plugins/tlc-rs/`.

### 3.7 Cursor (`cursor` + Native Mermaid Statecharts)

1. Install the Cursor plugin manifest, MCP definition, and skill tree:
   ```sh
   tlc-rs-plugin install cursor
   ```
2. Target paths updated: `~/.cursor/plugins/tlc-rs/`, `~/.cursor/skills/tlc-rs/`, and `tlc-rs` in `~/.cursor/mcp.json`.
3. Alternatively, import `https://github.com/samuraisatoshi/tlc-rs` directly via `.cursor-plugin/plugin.json` in Cursor Settings.

### 3.8 Custom Orchestrators and CI Pipelines

External harnesses require zero dedicated adapter binaries:

1. **CLI Contract (`0` setup)**: Invoke `tlc-rs -workers auto -coverage 1 --tlcrs-llm <Spec.tla>` or `--tlcrs-trace-json=trace.json`.
2. **Stdio MCP Contract**: Spawn `tlc-rs --tlcrs-mcp --tlcrs-mcp-root <PROJECT_DIR> --tlcrs-mcp-mode readonly`.
3. **Portable Skill Contract**: Copy `.agents/skills/tlc-rs/` into the harness skill directory.

---

## 4. Batch Selection, Status Audit, and Selective Uninstall

1. Install multiple harnesses in one command:
   ```sh
   tlc-rs-plugin install antigravity claude opencode hermes
   ```
2. Audit the installation state across all seven named harnesses:
   ```sh
   tlc-rs-plugin status
   ```
3. Uninstall a single harness cleanly without touching `tlc-rs` or other harnesses:
   ```sh
   tlc-rs-plugin uninstall grok
   ```
