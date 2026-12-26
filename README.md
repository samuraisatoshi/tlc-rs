# tlc-rs

Languages: **EN-US** | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | [FR](README.fr.md)

`tlc-rs` is a standalone, zero-JVM Rust model checker for **TLA+** and **PlusCal** (`0` external crates in core `tlc-rs`).  
By default, it preserves `100%` classic **Java TLC `v1.8.0`** (`rev 8650790`) behavior while running `2.2x–23.2x` faster with `4.4x–29x` less RAM.  
With opt-in flags, `v0.8.0` adds `10 / 10` Beyond-TLC capabilities and a native `7`-tool STDIO MCP server for AI coding agents.

---

## Quick Start

Install the standalone binary on macOS or Linux:

```sh
# Homebrew Tap
brew tap samuraisatoshi/tap && brew install tlc-rs

# SHA-256 verified installer
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh | sh
```

Download prebuilt archives and `SHA256SUMS.txt` from [GitHub Releases](https://github.com/samuraisatoshi/tlc-rs/releases/latest).

Verify a specification in three commands:

```sh
# 1. Static syntax and .cfg preflight (< 5 ms)
tlc-rs --tlcrs-sany -config MySpec.cfg MySpec.tla

# 2. Classic exhaustive check with dead-action coverage
tlc-rs -workers auto -coverage 1 -config MySpec.cfg MySpec.tla

# 3. Optional pre-proof audit, Beyond-TLC mode, and Mermaid trace
tlc-rs --tlcrs-audit --tlcrs-llm -config MySpec.cfg MySpec.tla
tlc-rs --tlcrs-ext --tlcrs-mermaid=trace.mmd -config MySpec.cfg MySpec.tla
```

See [`wiki/01-Install-tlc-rs.md`](wiki/01-Install-tlc-rs.md) for manual archive verification and [`wiki/04-Quick-Guide.md`](wiki/04-Quick-Guide.md) for all flags and exit codes.

---

## What `tlc-rs` Solves

### Classic Mode (Default)

`tlc-rs` accepts standard `tlc2.TLC` flags and `.cfg` directives as a drop-in replacement.  
It checks invariants, deadlocks, temporal liveness, and fairness across `10M–60M+` state spaces in `< 1 GiB` RAM.  
All `12 / 12` differential parity rulers and `139 / 139` `tlaplus/Examples` match the pinned reference (`rev 8650790`).

### Beyond-TLC Opt-In (`v0.8.0`, `10 / 10` Head-to-Head)

Classic behavior stays unchanged unless you pass an opt-in flag.

| Theme | Tracks | Flag / Binary | Problem Solved |
| :--- | :---: | :--- | :--- |
| **Natural Math** | `1A`, `2B`, `3B` | `--tlcrs-ext` / `tlc-rs-ext` | Primed conjunct ordering, action composition (`\cdot`), and exact `Reals` to `10^96`. |
| **Temporal & Fairness** | `1B`, `1C`, `2A`, `2C` | `--tlcrs-check-machine-closure` / `--tlcrs-ext` | Unclosed fairness, `<><<A>>_v`, while-plus (`-+->`), and sound `SYMMETRY` liveness. |
| **Refinement Witnesses** | `3A` | `--tlcrs-ext` | Temporal `\EE` refinement checks (for example, `TwoPhase` → `TCommit`) via native CDCL. |
| **Audit & Ontology** | `2E`, `3C` | `--tlcrs-audit` / `tlc-rs-ontology` | Weak invariants, orphan vars, term drift, RDF Turtle, and Lean 4 skeletons (`proof=no`). |
| **Memory Packing** | `2D` | Automatic (`tla-layout` + `jit/`) | Exact discrete compaction (`1.99x–2.73x`) with identical fingerprints and verdicts. |

Read [`wiki/10-Beyond-TLC-Practical-Guide.md`](wiki/10-Beyond-TLC-Practical-Guide.md) for analogies and examples.  
Read [`BEYOND-TLC-SCORECARD.md`](obsidian-vault/02-Verification/BEYOND-TLC-SCORECARD.md) for exact scope boundaries and reproduction commands.

---

## Release Binaries

| Binary | Workspace | Dependencies | Purpose |
| :--- | :--- | :---: | :--- |
| `tlc-rs` | Core | `0` crates | Classic TLC/SANY/PlusCal engine, `5W2H` telemetry, Mermaid, and `7`-tool MCP server. |
| `tlc-rs-jit` | `jit/` | Isolated | Cranelift `flat-jit` evaluator and optional macOS Metal backend. |
| `tlc-rs-ext` | `ext/` | Isolated | Arbitrary-precision exact `Reals` rationals up to `10^96` (`3B`). |
| `tlc-rs-ontology` | `ontology/` | Isolated | RDF Turtle (`oxrdf`/`oxttl`) and Lean 4 skeleton obligation export (`3C`). |

---

## AI Agent & IDE Integration

`tlc-rs` includes a native `7`-tool STDIO MCP server (`--tlcrs-mcp`), `ASD-STE100 5W2H` output (`--tlcrs-llm`), and `tlcrs.trace.v1` JSON (`--tlcrs-trace-json`).  
It ships lazy `SKILL.md` bundles for Claude Code, Antigravity, OpenCode, Hermes, Cursor, Codex, and Grok.

```sh
brew install tlc-rs-addons && tlc-rs-plugin install claude   # or antigravity, opencode, hermes, cursor, codex, grok, all
tlc-rs --tlcrs-mcp-config claude                             # prints ready-to-paste host config
```

Use `--tlcrs-mcp-root <ABS_DIR>` and `--tlcrs-mcp-mode readonly` to confine untrusted specifications.  
See [`wiki/02-Install-Addons-By-Harness.md`](wiki/02-Install-Addons-By-Harness.md) for per-harness setup.

---

## Documentation

| Audience / Goal | Start Here |
| :--- | :--- |
| Official Wiki index (Human + LLM editions) | [`wiki/Home.md`](wiki/Home.md) · [`wiki/Home-LLM.md`](wiki/Home-LLM.md) |
| Developers learning TLA+ through `9` real-world stories | [`wiki/07-Guided-Samples-For-Developers.md`](wiki/07-Guided-Samples-For-Developers.md) · [`examples/README.md`](examples/README.md) |
| Beyond-TLC practical guide and scope limits | [`wiki/10-Beyond-TLC-Practical-Guide.md`](wiki/10-Beyond-TLC-Practical-Guide.md) |
| Benchmarks, scaling, and Java TLC parity | [`wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md`](wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md) |
| Architecture, CLI reference, and security posture | [`ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md) · [`CLI-REFERENCE.md`](obsidian-vault/01-Architecture/CLI-REFERENCE.md) · [`SECURITY-POSTURE.md`](obsidian-vault/04-Operations/SECURITY-POSTURE.md) |
| `v0.8.0` release notes and declared limits | [`RELEASE-NOTES-v0.8.0.md`](obsidian-vault/04-Operations/RELEASE-NOTES-v0.8.0.md) · [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) |
| Contributor workflow and parity rulers | [`CONTRIBUTING.md`](CONTRIBUTING.md) · [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) |

---

## Build from Source

```sh
cargo build --release
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Run `cargo xtask fetch-oracle && cargo xtask doctor` to download and verify the pinned `tla2tools-1.8.0.jar` (`rev 8650790`).  
See [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) for all `xtask` differential rulers.

---

## Governance, License & Attribution

- **Maintainer & Governance**: **Júlio Fábio Chagas (`samuraisatoshi`)** — see [`wiki/05-Release-Governance.md`](wiki/05-Release-Governance.md) and [`CODEOWNERS`](.github/CODEOWNERS).
- **Security**: Report vulnerabilities privately per [`SECURITY.md`](SECURITY.md).
- **Contributors**: Thank you to **Staszek Paśko ([`@p88h`](https://github.com/p88h))** and **`@BeLazy167`** — see [`CONTRIBUTORS.md`](CONTRIBUTORS.md).
- **License**: **MIT License** — see [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE). Retain copyright notices for both **Júlio Fábio Chagas (`samuraisatoshi`)** and upstream **TLA+ Tools** (`Compaq`, `Microsoft`, `Microsoft Research`).

---

## Built With

| Tool | Role | Application in this repository |
| :--- | :--- | :--- |
| **AGENT-C** | Private harness by `samuraisatoshi` | Evaluates agent-driven software engineering workflows. |
| [**ACVC**](https://github.com/samuraisatoshi/acvc) | Agent Code Variant Control | Keeps candidate trees and measurements outside Git until promotion. |
| [**TLA+ / TLC**](https://lamport.azurewebsites.net/tla/tla.html) | Specification language and reference checker | Supplies the behavioral reference for differential parity rulers. |
| **`tlc-rs`** | This model checker | Verifies its own protocol models ([`examples/08-tlcrs-self-verification/`](examples/08-tlcrs-self-verification/README.md)). |
| **Models** | AWS ERGO (Amazon Bedrock), Google Hydrogen | Agent-assisted design, implementation, and documentation. |
