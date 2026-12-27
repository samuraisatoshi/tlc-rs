---
project: tlc-rs
title: tlc-rs v0.8.2 Release Notes
updated: "2026-12-27"
version: v0.8.2
---
# `tlc-rs v0.8.2` — Beyond-TLC Soundness Hardening, Adversarial Ruler, Assurance Seals, and Strict Audit Gate

`tlc-rs v0.8.2` hardens Beyond-TLC soundness with exact `2A` (`-+->`) temporal closure extraction, fixes a core classic-mode NNF triple-negation defect, and ships an automated adversarial soundness gate (`xtask soundness-check`).
This patch also adds explicit Assurance Tier seals in `--tlcrs-llm` and `--tlcrs-trace-json`, an opt-in `--tlcrs-audit-strict` refuse-to-run CI gate, and `10 / 10` runnable real-world orbital and distributed examples.
The core `tlc-rs` artifact remains at zero external crates (`Cargo.lock` `source = ` count `0`).
Default CLI runs without opt-in flags preserve `100%` classic `tlc2.TLC` behavior and `TLC 1.8.0` parity.

## 1. Changes Since `v0.8.1`

| PR | Area | Change |
| :---: | :--- | :--- |
| `#205` | Soundness / Liveness | Eliminate silent `SafetyProp::True` fallbacks in `2A` (`-+->`) closure extraction, fix classic-mode `LiveExpr::push_neg()` / `to_nnf()` triple-negation parity with Java TLC `1.8.0`, harden `2C` `SymGroup` closure check, add `formal/spock/ext_while_plus_closure.spock`, and add `227` adversarial matrix runs. |
| `#202` | Oracle / Soundness | Add `xtask soundness-check` (`15 / 15` adversarial cases covering `1A`–`3B` and `WF_vars` closure regressions) wired into `oracle.yml` and `scripts/pre-rc-gate.sh`. Closes `#198`. |
| `#203` | Agent CLI / Scorecard | Emit explicit `ASSURANCE` / `"assurance"` tier and scope-boundary seals in `--tlcrs-llm` and `--tlcrs-trace-json`, and add Assurance Tier column to `beyond-tlc-scorecard.py`. Closes `#199`. |
| `#201` | Examples / Wiki | Add `examples/10-beyond-tlc/` (`10 / 10` verified SpaceX-style orbital booster, GPU cluster, escrow, and TwoPhase settlement specs) and rewrite `wiki/10-Beyond-TLC-Practical-Guide*.md`. |
| `#204` | Agent CLI / MCP | Add opt-in `--tlcrs-audit-strict` (`TLCRS_AUDIT_STRICT=1`) and MCP `audit_strict` pre-BFS sanity gate (`exit 5` on `QUALITY_WEAK`), and regenerate `golden/help-seals.tsv` (`74` rows). Closes `#200`. |

## 2. Verification Summary

1. Formal Spock models (`formal/spock/`): `186 / 186` passed (`0` failed).
2. Adversarial soundness ruler (`xtask soundness-check`): `SOUNDNESS_CHECK_OK 15/15`.
3. Beyond-TLC runnable suite (`examples/10-beyond-tlc/verify-beyond-tlc.py`): `BEYOND_TLC_EXAMPLES_OK 10/10`.
4. Oracle (Tier 2) differential parity vs Java TLC `1.8.0`: `6` parity rulers + `soundness-check` green on `main`.

## 3. Release Artifacts

`release.yml` builds, smoke-checks, checksums, and attaches four multi-platform binaries:

| Binary | Workspace | External Crates | Role |
| :--- | :--- | :---: | :--- |
| `tlc-rs` | core | `0` | Classic `TLC 1.8.0` parity checker, `CoreI128Exact`, native `CdclOracle`, `7` MCP tools, sealed LLM guides |
| `tlc-rs-jit` | `jit/` | Isolated | Cranelift `flat-jit` CPU engine and opt-in Apple Silicon Metal |
| `tlc-rs-ext` | `ext/` | Isolated | Arbitrary-precision exact `Reals` via `num-bigint` / `num-rational` |
| `tlc-rs-ontology` | `ontology/` | Isolated | RDF Turtle ontology export via `oxrdf` / `oxttl` and Lean 4 skeletons |

## 4. Install `v0.8.2`

### Homebrew (macOS and Linux)

```sh
brew upgrade tlc-rs
```

### Shell Installer (macOS and Linux)

```sh
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/download/v0.8.2/install.sh \
  | sh -s -- --version v0.8.2
```

### Optional `tlc-rs-ext` and `tlc-rs-ontology` Archives

```sh
TAG="v0.8.2"
TARGET="x86_64-unknown-linux-gnu"   # or aarch64-apple-darwin, x86_64-apple-darwin, aarch64-unknown-linux-gnu
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/tlc-rs-ext-${TAG}-${TARGET}.tar.gz"
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/tlc-rs-ontology-${TAG}-${TARGET}.tar.gz"
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/SHA256SUMS.txt"
sha256sum -c --ignore-missing SHA256SUMS.txt
```

### Windows PowerShell

```powershell
$Tag = "v0.8.2"
$Zip = "tlc-rs-$Tag-x86_64-pc-windows-msvc.zip"
$Base = "https://github.com/samuraisatoshi/tlc-rs/releases/download/$Tag"
curl.exe -fsSLO "$Base/$Zip"
curl.exe -fsSLO "$Base/SHA256SUMS.txt"
$Expected = (Select-String -Path .\SHA256SUMS.txt -Pattern ([regex]::Escape($Zip))).Line.Split()[0].ToLower()
$Actual = (Get-FileHash -Algorithm SHA256 .\$Zip).Hash.ToLower()
if ($Actual -ne $Expected) { throw "SHA-256 mismatch" }
Expand-Archive -Force .\$Zip -DestinationPath .
.\tlc-rs-v0.8.2-x86_64-pc-windows-msvc\tlc-rs.exe --version
```
