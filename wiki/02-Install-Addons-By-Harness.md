# Chapter 2 — Install Only Add-ons and Plugins (By Harness Type)

> **LLM Edition**: Read [`02-Install-Addons-By-Harness-LLM`](./02-Install-Addons-By-Harness-LLM) for the deterministic per-harness installation matrix.

This chapter installs **only** the optional add-ons (`tlc-rs-plugin`, `tlc-rs-mermaid`, skill bundles, and MCP definitions) for each AI harness.  
Do not reinstall the core `tlc-rs` binary if `tlc-rs` is already available on your `PATH`.

---

## 1. Install the Add-ons Manager (`Without Overwriting tlc-rs`)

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

## 2. Install Plugins by Harness Type

Select only the harnesses that you use on your machine:

### 2.1 Antigravity (`agy`)

1. Install the Antigravity plugin bundle (`SKILL.md` + lazy references + stdio MCP config):
   ```sh
   tlc-rs-plugin install antigravity
   ```
2. Target path created: `~/.gemini/config/plugins/tlc-rs/`.

### 2.2 Claude Code (`claude`)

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

### 2.3 OpenCode (`opencode`)

1. Install the OpenCode skill tree:
   ```sh
   tlc-rs-plugin install opencode
   ```
2. Target path created: `~/.config/opencode/skills/tlc-rs/` (pair with `tlc-rs --tlcrs-mcp-config opencode` for MCP).

### 2.4 OpenAI Codex (`codex`)

1. Install the Codex skill bundle and TOML MCP snippet:
   ```sh
   tlc-rs-plugin install codex
   ```
2. Target path created: `~/.codex/plugins/tlc-rs/`.
3. Run `tlc-rs --tlcrs-mcp-config codex` to print the TOML snippet for `~/.codex/config.toml`.

### 2.5 Grok Build CLI / Grok Bot (`grok`)

1. Install the Grok plugin manifest, MCP definition, and skill bundle:
   ```sh
   tlc-rs-plugin install grok
   ```
2. Target path created: `~/.grok/plugins/tlc-rs/`.

### 2.6 Hermes (`hermes`)

1. Install the Hermes plugin manifest (`plugin.yaml` with `tlc-rs` path resolved) and skill bundle:
   ```sh
   tlc-rs-plugin install hermes
   ```
2. Target path created: `~/.hermes/plugins/tlc-rs/`.

### 2.7 Cursor (`cursor` + `pstack` `/statechart` Mermaid Upgrade)

1. Install the Cursor plugin manifest, MCP definition, and skill tree:
   ```sh
   tlc-rs-plugin install cursor
   ```
2. Target paths updated: `~/.cursor/plugins/tlc-rs/`, `~/.cursor/skills/tlc-rs/`, and `tlc-rs` in `~/.cursor/mcp.json`.
3. Alternatively, import `https://github.com/samuraisatoshi/tlc-rs` directly via `.cursor-plugin/plugin.json` in Cursor Settings.

### 2.8 External or Custom Harnesses (`Agent-C`, Custom Orchestrators, CI Agents)

External harnesses require zero dedicated adapter binaries:

1. **CLI Contract (`0` setup)**: Invoke `tlc-rs --tlcrs-llm <Spec.tla>` or `tlc-rs --tlcrs-trace-json=trace.json <Spec.tla>`.
2. **Stdio MCP Contract**: Spawn `tlc-rs --tlcrs-mcp --tlcrs-mcp-root <PROJECT_DIR> --tlcrs-mcp-mode readonly`.
3. **Portable Skill Contract**: Copy `.agents/skills/tlc-rs/` into the harness skill directory.

---

## 3. Batch Selection, Status Audit, and Selective Uninstall

1. Install multiple harnesses in one command:
   ```sh
   tlc-rs-plugin install antigravity claude grok
   ```
2. Audit the installation state across all seven named harnesses:
   ```sh
   tlc-rs-plugin status
   ```
3. Uninstall a single harness cleanly without touching `tlc-rs` or other harnesses:
   ```sh
   tlc-rs-plugin uninstall grok
   ```
