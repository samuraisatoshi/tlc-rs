# tlc-rs

Languages: **EN-US** | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | [FR](README.fr.md)

`tlc-rs` is a standalone, zero-JVM unified Rust model checker for **TLA+** and **PlusCal** (`0` external crates in core domain crates `tla-intern`..`tla-pcal` and `xtask`).  
Starting in `v0.9.0`, one `tlc-rs` binary enables `Auto` (`flat-jit`), `--tlcrs-ext`, `--tlcrs-check-machine-closure`, and `--tlcrs-audit=warn` by default with zero flags.  
Pass `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` with `TLCRS_ENGINE=interp` to preserve `100%` classic **Java TLC `1.8.0`** (`rev 8650790`) parity.  
It ships **`10 / 10` Beyond-TLC capabilities** plus a native `7`-tool STDIO MCP server.

---

## Quick Start

Install the unified binary on macOS or Linux:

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

# 2. Unified exhaustive check (Auto flat-jit + Beyond-TLC + audit warning)
tlc-rs -workers auto -coverage 1 --tlcrs-mermaid=trace.mmd -config MySpec.cfg MySpec.tla

# 3. Strict CI audit gate or classic Java TLC 1.8.0 parity mode
tlc-rs --tlcrs-audit-strict --tlcrs-llm -config MySpec.cfg MySpec.tla
TLCRS_ENGINE=interp tlc-rs --tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off -config MySpec.cfg MySpec.tla
```

See [`wiki/01-Install-tlc-rs.md`](wiki/01-Install-tlc-rs.md) for manual archive verification and [`wiki/04-Quick-Guide.md`](wiki/04-Quick-Guide.md) for all flags and exit codes.

---

## Beyond Java TLC `1.8.0` (`10 / 10` Previously Unsupported Capabilities)

Unified `tlc-rs v0.10.0` enables tracks `1A`–`3B` by default with zero flags. Pass `=off` flags for classic `TLC 1.8.0` parity.

| Track | Capability | Java TLC `1.8.0` (Before) | `tlc-rs v0.10.0` Default / Flag | Problem Solved |
| :---: | :--- | :--- | :--- | :--- |
| `1A` | Def-use conjunct reordering | `exit 75` (rejects unassigned `x'`) | Default ON (`exit 0`) | Write natural math order without brittle line rewrites. |
| `1B` | Fairness machine-closure linter | `exit 0` (no closure check) | Default ON (`exit 13`) | Catch false-green unclosed liveness specs. |
| `1C` | Temporal action equations (`<><<A>>_v`, `P => [][A]_v`) | `exit 255` (rejects form) | Default ON (`exit 0`) | Verify SLA milestones and phase locks. |
| `2A` | While-plus assume-guarantee (`-+->`) | `exit 255` (rejects `-+->`) | Default ON (`exit 0` / `13`) | Check compositional microservice contracts. |
| `2B` | Action composition (`\cdot`) & `ENABLED Next^+` | `exit 75` (rejects `\cdot`) | Default ON (`exit 0`) | Model multi-hop sagas and macro-steps cleanly. |
| `2C` | Sound `SYMMETRY` liveness & `OrdinalSymmetry` | `exit 0` (warns unsound `2279`) | Default ON (`exit 13`, `0` warning) | Catch cluster starvation without disabling symmetry. |
| `2D` | Exact discrete domain compaction | Baseline (no sparse compaction) | Automatic (`tla-layout` + `jit/`) | `1.99x–2.73x` throughput win with identical fingerprints. |
| `2E` | Static pre-proof spec auditor | `exit 0` (no quality audit) | Default `warn` / `--tlcrs-audit-strict` (`exit 5`, `proof=no`) | Catch `Inv == TRUE`, orphan state, and weak specs early. |
| `3A` | Temporal `\EE` refinement witnesses | `exit 255` (rejects `\EE`) | Default ON (`exit 0` / `13`) | Prove `TwoPhase` implements `TCommit` via native CDCL. |
| `3B` | Exact `Reals` rationals to `10^96` | `exit 75` (rejects `Reals` `/`) | Default ON (`exit 0`) | Financial ledgers and tax ratios with zero rounding drift. |
| `3C` | Ontology alignment & Lean 4 export | `exit 0` (no ontology/export) | `tlc-rs --tlcrs-ontology` (`exit 0` / `6`, `proof=no`) | Detect domain-term drift and emit Lean 4 skeletons. |

Read [`wiki/10-Beyond-TLC-Practical-Guide.md`](wiki/10-Beyond-TLC-Practical-Guide.md) for engineering examples and failure modes.  
Read [`BEYOND-TLC-SCORECARD.md`](obsidian-vault/02-Verification/BEYOND-TLC-SCORECARD.md) for declared bounds and reproduction commands.

---

## Classic Parity & Verified `TLC 1.8.0` Metrics

Measured against **Java TLC `1.8.0`** on official `tlaplus/Examples` and sparse-domain models (Apple M5, `0` semantic mismatches):

| Campaign | Scope | Measured Result vs Java TLC `1.8.0` | Report |
| :--- | :--- | :--- | :--- |
| **`v0.9.0` Unified Binary** | `245` official specs (`-workers 1`, `60s` cap, `jobs=4`) | **`0` wrong verdicts / `0` wrong counts**. Classic (`=off`): `244/245`, `1.50x` agg / `9.91x` med (`284.55s` vs `427.52s`). Unified (zero flags): `240/245`, `1.07x` agg / `8.88x` med (`400.14s`). | [`V090-UNIFIED-SINGLE-BINARY-BENCHMARK.md`](obsidian-vault/03-Performance/V090-UNIFIED-SINGLE-BINARY-BENCHMARK.md) |
| **Full Official Corpus (`v0.5.0`)** | `124` non-zero searched models (`-workers 1`, `20s` cap) | `tlc-rs`: `2.36x` aggregate / `24.67x` median speedup (`84.08s` vs `198.19s`). Lamport subset (`45/45`): `5.97x` aggregate. | [`V050-OFFICIAL-EXAMPLES-BENCHMARK.md`](obsidian-vault/03-Performance/V050-OFFICIAL-EXAMPLES-BENCHMARK.md) |
| **Heavy Official Suite (`v0.5.0`)** | `18` completed models (`-workers 4`) | `flat-jit`: `2.18x` aggregate / `6.47x` median (`22.99x` on `7` pure `flat-jit` models). Median Peak RSS: `117.4 MiB` (**`25.6x` less**) vs `229.7 MiB` (`flat-jit`, `13.1x` less) vs `3,001.9 MiB` (`TLC 1.8.0`). | [`V050-OFFICIAL-EXAMPLES-BENCHMARK.md`](obsidian-vault/03-Performance/V050-OFFICIAL-EXAMPLES-BENCHMARK.md) |
| **Wave `2D` Compaction** | `SparseEpochNet` & `SparsePortRouter` (`-workers 1`) | `1.99x–2.02x` (`flat-interp`) and `2.06x–2.73x` (`flat-jit`) vs `interp`, with `0` fallbacks and identical counts. | [`V070-DISCRETE-COMPACTION-BENCH.md`](obsidian-vault/03-Performance/V070-DISCRETE-COMPACTION-BENCH.md) |

See [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) and [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) for parity rulers and exclusions.

---

## Release Binary (Unified `v0.10.0`)

One `tlc-rs` release binary bundles all verified adapters while core domain crates stay at `0` external dependencies:

| Layer | Crates | Dependencies | Purpose |
| :--- | :--- | :---: | :--- |
| **Core Domain** | `tla-intern`..`tla-pcal`, `xtask` | `0` crates | Classic TLC/SANY/PlusCal engine, `5W2H`, Mermaid, and `7`-tool MCP server. |
| **JIT Adapter** | `jit/` | Isolated | Cranelift `flat-jit` evaluator and optional macOS Metal backend (`Auto` default). |
| **Exact `Reals` Adapter** | `ext/` | Isolated | Arbitrary-precision exact `Reals` rationals up to `10^96` (`3B`, default ON). |
| **Ontology Adapter** | `ontology/` | Isolated | RDF Turtle (`oxrdf`/`oxttl`) and Lean 4 skeleton export (`3C`, `--tlcrs-ontology`). |

---

## AI Agent & IDE Integration

`tlc-rs` embeds a native `7`-tool STDIO MCP server (`--tlcrs-mcp`), `ASD-STE100 5W2H` output (`--tlcrs-llm`), and `tlcrs.trace.v1` JSON (`--tlcrs-trace-json`).  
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
| `v0.10.0` release notes and declared limits | [`RELEASE-NOTES-v0.10.0.md`](obsidian-vault/04-Operations/RELEASE-NOTES-v0.10.0.md) · [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) |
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
