---
title: tlc-rs v0.8.1 Release Notes
project: tlc-rs
version: v0.8.1
updated: 2026-12-26
---

# `tlc-rs v0.8.1` — Sealed LLM Guides, Beyond-TLC Agent Protocol, and Release Smoke Fix

`tlc-rs v0.8.1` ships all Beyond-TLC agent interfaces and embedded SHA-256 sealed guides inside the standalone release binaries.
This patch aligns published binaries with the `main` documentation, Wiki Chapter 10, and `README.md` guides.
The core `tlc-rs` artifact remains at zero external crates (`Cargo.lock` `source = ` count `0`).
Default CLI runs without opt-in flags preserve `100%` classic `tlc2.TLC` behavior and `TLC 1.8.0` parity.

## 1. Changes Since `v0.8.0`

| PR | Area | Change |
| :---: | :--- | :--- |
| `#186` | Release CI | Bound `RealsSmoke` state space in `.github/workflows/release.yml` for clean multi-platform smoke checks. |
| `#187` | Wiki | Add Chapter 10 Beyond-TLC practical guide (`10-Beyond-TLC-Practical-Guide.md` and `-LLM.md`) and sync wiring. |
| `#188` | Agent CLI / MCP | Add 7th MCP tool `tlcrs_ontology_check`, `Opt-in fix:` `5W2H` / Coach helpers preserving `replay_command`, `12` `--help-llm` synonyms, and `06-beyond-tlc` skill reference. |
| `#190` | Governance | Align `AGENTS.md` with the `v0.8.0` protocol and hard governance gates. |
| `#191` | Docs | Streamline `README.md` for clarity and current release scope. |
| `#192` | Docs / i18n | Highlight Beyond-TLC `10 / 10`, verified `TLC 1.8.0` metrics, and sync `pt-BR`, `es`, and `fr` READMEs. |
| `#194` | Skills | Expand TLA+ `.cfg` directive and PlusCal authoring guidance in `.agents/skills/tlc-rs/references/`. |
| `#195` | Embedded Help | Embed three token-dense, plain-ASCII, SHA-256 sealed guides (`cfg-guide`, `pluscal-guide`, `beyond-tlc`) and `7` synonyms (`73` rows in `golden/help-seals.tsv`). |

## 2. Embedded Sealed Guides

Run these commands with the standalone `tlc-rs` binary to read the embedded guides without external files:

1. Run `tlc-rs --help-llm cfg-guide` for `.cfg` directives and constraints.
2. Run `tlc-rs --help-llm pluscal-guide` for PlusCal authoring and translation rules.
3. Run `tlc-rs --help-llm beyond-tlc` for opt-in Beyond-TLC flags and scopes.

Every embedded topic carries a SHA-256 seal verified against `golden/help-seals.tsv`.

## 3. Release Artifacts

`release.yml` builds, smoke-checks, checksums, and attaches four multi-platform binaries:

| Binary | Workspace | External Crates | Role |
| :--- | :--- | :---: | :--- |
| `tlc-rs` | core | `0` | Classic `TLC 1.8.0` parity checker, `CoreI128Exact`, native `CdclOracle`, `7` MCP tools, sealed LLM guides |
| `tlc-rs-jit` | `jit/` | Isolated | Cranelift `flat-jit` CPU engine and opt-in Apple Silicon Metal |
| `tlc-rs-ext` | `ext/` | Isolated | Arbitrary-precision exact `Reals` via `num-bigint` / `num-rational` |
| `tlc-rs-ontology` | `ontology/` | Isolated | RDF Turtle ontology export via `oxrdf` / `oxttl` and Lean 4 skeletons |

## 4. Install `v0.8.1`

### Homebrew (macOS and Linux)

```sh
brew upgrade tlc-rs
```

### Shell Installer (macOS and Linux)

```sh
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/download/v0.8.1/install.sh \
  | sh -s -- --version v0.8.1
```

### Optional `tlc-rs-ext` and `tlc-rs-ontology` Archives

```sh
TAG="v0.8.1"
TARGET="x86_64-unknown-linux-gnu"   # or aarch64-apple-darwin, x86_64-apple-darwin, aarch64-unknown-linux-gnu
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/tlc-rs-ext-${TAG}-${TARGET}.tar.gz"
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/tlc-rs-ontology-${TAG}-${TARGET}.tar.gz"
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/SHA256SUMS.txt"
sha256sum -c --ignore-missing SHA256SUMS.txt
```

### Windows PowerShell

```powershell
$Tag = "v0.8.1"
$Zip = "tlc-rs-$Tag-x86_64-pc-windows-msvc.zip"
$Base = "https://github.com/samuraisatoshi/tlc-rs/releases/download/$Tag"
curl.exe -fsSLO "$Base/$Zip"
curl.exe -fsSLO "$Base/SHA256SUMS.txt"
$Expected = (Select-String -Path .\SHA256SUMS.txt -Pattern ([regex]::Escape($Zip))).Line.Split()[0].ToLower()
$Actual = (Get-FileHash -Algorithm SHA256 .\$Zip).Hash.ToLower()
if ($Actual -ne $Expected) { throw "SHA-256 mismatch" }
Expand-Archive -Force .\$Zip -DestinationPath .
.\tlc-rs-v0.8.1-x86_64-pc-windows-msvc\tlc-rs.exe --version
```
