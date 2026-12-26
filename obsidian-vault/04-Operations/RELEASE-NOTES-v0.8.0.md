---
title: tlc-rs v0.8.0 Release Notes
project: tlc-rs
version: v0.8.0
updated: 2026-12-26
---

# `tlc-rs v0.8.0` — Beyond-TLC Wave 3, Four-Binary Packaging, and Deterministic Governance

`tlc-rs v0.8.0` completes Beyond-TLC Wave 3 across isolated external-crate workspaces (`jit/`, `ext/`, `ontology/`).
The core `tlc-rs` artifact remains at zero external crates (`Cargo.lock` `source = ` count `0`).
Default CLI runs without opt-in flags preserve `100%` classic `tlc2.TLC` behavior and `TLC 1.8.0` parity.

## 1. Beyond-TLC Wave 3 (`--tlcrs-ext`, `--tlcrs-ontology`)

| Wave | PR | Capability | Independent Verification |
| :--- | :---: | :--- | :--- |
| `3P0` | `#176` | Isolated `ext/` and `ontology/` workspaces, pinned `deny.toml`, core ports | `cargo deny check` (`4 / 4` workspaces) and `0` core external crates |
| `3B` | `#177` | Exact `Reals` arithmetic (`CoreI128Exact` in `tlc-rs`; `BigRational` in `tlc-rs-ext`) | Ring/field axioms, `1,500`-pair fuzz, `300` chains `> i128::MAX`, CLI test to `10^96` |
| `GOV` | `#178` | `#![forbid(unsafe_code)]`, `scripts/governance-check.py`, hooks, `CODEOWNERS`, CI gate | `GOVERNANCE_CHECK_OK (0 violations)` enforced locally and in CI |
| `3C` | `#179` | Ontology alignment and Lean 4 export (`--tlcrs-ontology`, `tlc-rs-ontology`) | `300`-graph `oxttl` round-trip fuzz, negative gap corpus, `lean v4.37.1` exit `0` |
| `3A` | `#180` | Temporal existential `\EE` refinement witnesses via native `CdclOracle` | `1,000`-graph brute-force fuzz, `500` CNF fuzz, `TwoPhase` → `TCommit` CLI test |
| `P3` | `#181` | Sealed Wave 3 `agent-help.txt` (`70` rows), `PROJECT-STATUS.md`, `ukar` sync | `help-check 356 / 356`, `pre-rc-gate.sh 6 / 6`, `0` ontology drift |
| `HARD` | `#182` | Track 1 deterministic fuzz suites, CLI E2E, and `4`-binary `release.yml` | `14 / 14` new tests pass, `8 / 8` CI green |

The Hillel Wayne Beyond-TLC challenge score rises from `7 / 10` to `10 / 10`.
See [`../02-Verification/BEYOND-TLC-SCORECARD.md`](../02-Verification/BEYOND-TLC-SCORECARD.md) for the reproducible head-to-head scorecard against frozen `TLC 1.8.0`.

## 2. Known Scope Boundaries

1. **`3A` (`\EE`)**: Supports certified finite-domain safety witnesses (`<= 512` tuples, `<= 500k` SAT vars, `<= 200k` subset states). Refuses liveness inside `\EE`, `VIEW`, `-dfid`, negative `\EE`, and safety assumptions.
2. **`3B` (`Reals`)**: Supports exact rationals ($\mathbb{Q}$) and `Infinity`, not irrational numbers ($\sqrt{2}, \pi$). Core `tlc-rs` caps at `i128`; arbitrary precision uses `tlc-rs-ext`.
3. **`3C` (`--tlcrs-ontology`)**: Emits structural Lean 4 skeleton obligations (`proof=no`), not full semantic TLA+-to-Lean translation.

## 3. Release Artifacts

`release.yml` builds, smoke-checks, checksums, and attaches four multi-platform binaries:

| Binary | Workspace | External Crates | Role |
| :--- | :--- | :---: | :--- |
| `tlc-rs` | core | `0` | Classic `TLC 1.8.0` parity checker, `CoreI128Exact`, native `CdclOracle` |
| `tlc-rs-jit` | `jit/` | Isolated | Cranelift `flat-jit` CPU engine and opt-in Apple Silicon Metal |
| `tlc-rs-ext` | `ext/` | Isolated | Arbitrary-precision exact `Reals` via `num-bigint` / `num-rational` |
| `tlc-rs-ontology` | `ontology/` | Isolated | RDF Turtle ontology export via `oxrdf` / `oxttl` and Lean 4 skeletons |

## 4. Verification Gates

| Gate / Ruler | Result |
| :--- | :--- |
| `scripts/governance-check.py` | `GOVERNANCE_CHECK_OK (0 violations)` |
| `cargo deny check` (`core`, `jit`, `ext`, `ontology`) | `4 / 4` pass (`0` external core crates) |
| `spock check --no-cache formal/spock/` | `180 / 180` models passed (`0.20 s`) |
| `xtask eval-check` | `236 / 297` equal + `1` excluded + `61` `known-tlc18` (`0` changed/new/stale) |
| `xtask check-check` | `267 / 268` equal + `1` `known-tlc18` (`TLCGetNamedUndefined`, exit `151`) |
| `xtask cli-check` | `corpus 254 / 295` + `41` `known-tlc18`, `ASB 294 / 295` + `1` `known-tlc18`, directed `98 / 0`, help `10 / 10` |
| `xtask liveness-check` (`-fp 0,3,12,46`) | `104 / 104` equal (`0` diff, `0` excluded) |
| `xtask tlc18-check` | `equal 22 \| known 4 \| changed 0 \| new 0 \| stale 0` |
| `xtask help-check` | `356 / 356` checked (`0` problems) |
| `xtask stress-check` | `8 / 8` cases (`STRESS_CHECK_OK`) |
| `scripts/examples-parity.py` (`245` specs) | `tlc-rs` `245 / 245`; `tlc-rs-jit` `245 / 245`; `rs` vs `jit` `245 / 245` (`141` searched: `TLC18=375.15s`, `rs=185.53s` `2.02x` agg / `22.82x` med, `jit=191.95s` `1.95x` agg / `6.63x` med) |
| Track 1 deterministic fuzz & CLI E2E (`#182`) | `14 / 14` pass (`1,000` `\EE` graphs, `500` CNFs, `1,500` exact pairs, `300` ontology graphs, `500` parser mutations, `TwoPhase` → `TCommit`) |

## 5. Install `v0.8.0`

### Homebrew (macOS and Linux)

```sh
brew upgrade tlc-rs
```

### Shell Installer (macOS and Linux)

```sh
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/download/v0.8.0/install.sh \
  | sh -s -- --version v0.8.0
```

### Optional `tlc-rs-ext` and `tlc-rs-ontology` Archives

```sh
TAG="v0.8.0"
TARGET="x86_64-unknown-linux-gnu"   # or aarch64-apple-darwin, x86_64-apple-darwin, aarch64-unknown-linux-gnu
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/tlc-rs-ext-${TAG}-${TARGET}.tar.gz"
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/tlc-rs-ontology-${TAG}-${TARGET}.tar.gz"
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/SHA256SUMS.txt"
sha256sum -c --ignore-missing SHA256SUMS.txt
```

### Windows PowerShell

```powershell
$Tag = "v0.8.0"
$Zip = "tlc-rs-$Tag-x86_64-pc-windows-msvc.zip"
$Base = "https://github.com/samuraisatoshi/tlc-rs/releases/download/$Tag"
curl.exe -fsSLO "$Base/$Zip"
curl.exe -fsSLO "$Base/SHA256SUMS.txt"
$Expected = (Select-String -Path .\SHA256SUMS.txt -Pattern ([regex]::Escape($Zip))).Line.Split()[0].ToLower()
$Actual = (Get-FileHash -Algorithm SHA256 .\$Zip).Hash.ToLower()
if ($Actual -ne $Expected) { throw "SHA-256 mismatch" }
Expand-Archive -Force .\$Zip -DestinationPath .
.\tlc-rs-v0.8.0-x86_64-pc-windows-msvc\tlc-rs.exe --version
```
