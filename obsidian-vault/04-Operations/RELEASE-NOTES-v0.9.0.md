# tlc-rs v0.9.0 Release Notes

---
project: tlc-rs
title: tlc-rs v0.9.0 Release Notes
updated: "2026-12-28"
version: v0.9.0
---
# `tlc-rs v0.9.0` — Unified Single Binary and Default Beyond-TLC Verification

`tlc-rs v0.9.0` unifies `tlc-rs`, `tlc-rs-jit`, `tlc-rs-ext`, and `tlc-rs-ontology` into one `tlc-rs` release binary.
Zero flags now enable `Auto` (`flat-jit`), `--tlcrs-ext`, `--tlcrs-check-machine-closure`, and `--tlcrs-audit=warn`.
Core domain crates (`tla-intern`..`tla-pcal` and `xtask`) stay at zero external crates.
Pass `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` with `TLCRS_ENGINE=interp` for classic **Java TLC `1.8.0`** parity.

## 1. Changes Since `v0.8.3`

| PR | Area | Change |
| :---: | :--- | :--- |
| `#216` | Architecture / CLI | Unify four binaries into one `tlc-rs` binary with isolated `jit/`, `ext/`, and `ontology/` adapters. |
| `#216` | Default Modes | Enable `Auto` (`flat-jit`), `--tlcrs-ext`, `--tlcrs-check-machine-closure`, and single-parse `stderr` `--tlcrs-audit=warn` by default. |
| `#216` | Liveness / Perf | Add static Abadi-Lamport machine-closure fast path, `NODE_FLAG_CONJ_MAY_REORDER` pre-filter, `LazyValue::may_have_prime`, and graceful degradation on `nbacc_ray97` (`exit 0`, `3,016` dist, `49,592` gen). |
| `#216` | Ontology / Audit | Support composable ontology outputs (`--tlcrs-ontology`) alongside full BFS without disabling checking. |
| `#216` | Validation / CI | Lock zero-flag unified defaults in `verify-beyond-tlc.py`, `critical-check`, and `beyond-tlc-scorecard.py`. Slim `release.yml` from `20` to `5` builds and remove duplicate CI jobs. |
| `#216` | Spock Models | Add `6` joint `formal/spock/unified_*.spock` protocol models (`209 / 209` passing). |

## 2. Verification Summary

1. Formal Spock models (`formal/spock/`): **`209 / 209`** passed (`0.16 s`).
2. Safety-critical mutation ruler (`xtask critical-check`, zero flags): **`CRITICAL_CHECK_OK 33/33`** (`strict=5 default_warn=0`).
3. Adversarial soundness ruler (`xtask soundness-check`): **`SOUNDNESS_CHECK_OK 15/15`**.
4. Beyond-TLC runnable suite (`examples/10-beyond-tlc/verify-beyond-tlc.py`, zero flags): **`BEYOND_TLC_EXAMPLES_OK 10/10`** (`lean=0`).
5. Beyond-TLC scorecard (`scripts/beyond-tlc-scorecard.py`, zero flags): **`BEYOND_TLC_SCORECARD_OK 10/10`** (`lean exit 0`).
6. Official `tlaplus/Examples` (`245` specs vs `TLC 1.8.0`, `timeout=60s`, `jobs=4`): **`0` wrong verdicts, `0` wrong counts** (`classic`: `244 / 245`, `1.50x` agg / `9.91x` med; `unified`: `240 / 245`, `1.07x` agg / `8.88x` med; `5` timeout diffs only).
7. Oracle (Tier 2) rulers: `eval-check` (`61`), `check-check` (`1`), `cli-check` (`41`, decision `0/0/0/0`), `stress-check` (`8 / 8`), `liveness-check`, `tlc18-check`, and `help-check` all passed.
8. Governance and supply chain: `GOVERNANCE_CHECK_OK (0 violations)`, `cargo deny` (`advisories ok, bans ok, licenses ok, sources ok`).

## 3. Release Artifact

`release.yml` builds, smoke-checks, checksums, and attaches one unified `tlc-rs` binary across `5` targets (`aarch64-apple-darwin`, `x86_64-apple-darwin`, `aarch64-unknown-linux-gnu`, `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc`), plus `tlc-rs-addons`, `install.sh`, and `SHA256SUMS.txt`.

| Layer | Crates | External Crates | Role |
| :--- | :--- | :---: | :--- |
| Core Domain | `tla-intern`..`tla-pcal`, `xtask` | `0` | Classic `TLC 1.8.0` parity, SANY, PlusCal, `5W2H`, Mermaid, `7` MCP tools |
| `jit/` Adapter | `tla-jit`, `tla-metal`, `jit-check` | Isolated | Cranelift `flat-jit` CPU engine (`Auto` default) and opt-in Apple Silicon Metal |
| `ext/` Adapter | `tla-ext` | Isolated | Arbitrary-precision exact `Reals` rationals to `10^96` (`3B`, default ON) |
| `ontology/` Adapter | `tla-ontology` | Isolated | RDF Turtle (`oxrdf`/`oxttl`) and Lean 4 skeleton export (`3C`, `--tlcrs-ontology`) |

## 4. Install `v0.9.0`

### Homebrew (macOS and Linux)

```sh
brew upgrade tlc-rs
```

`tlc-rs-jit` remains as a deprecated transitional alias formula pointing to `tlc-rs`.

### Shell Installer (macOS and Linux)

```sh
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/download/v0.9.0/install.sh \
  | sh -s -- --version v0.9.0
```

### Windows PowerShell

```powershell
$Tag = "v0.9.0"
$Zip = "tlc-rs-$Tag-x86_64-pc-windows-msvc.zip"
$Base = "https://github.com/samuraisatoshi/tlc-rs/releases/download/$Tag"
curl.exe -fsSLO "$Base/$Zip"
curl.exe -fsSLO "$Base/SHA256SUMS.txt"
$Expected = (Select-String -Path .\SHA256SUMS.txt -Pattern ([regex]::Escape($Zip))).Line.Split()[0].ToLower()
$Actual = (Get-FileHash -Algorithm SHA256 .\$Zip).Hash.ToLower()
if ($Actual -ne $Expected) { throw "SHA-256 mismatch" }
Expand-Archive -Force .\$Zip -DestinationPath .
.\tlc-rs-v0.9.0-x86_64-pc-windows-msvc\tlc-rs.exe --version
```

