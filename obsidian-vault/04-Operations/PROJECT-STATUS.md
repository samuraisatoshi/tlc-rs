---
title: Project Status and Verification Runbook
project: tlc-rs
version: v0.10.0-next
updated: 2026-12-30
---

# Project Status (`v0.10.0-next` on `next`, `v0.9.1` released)

`tlc-rs` ships one unified binary (`tlc-rs`) that enables `flat-jit`, exact `BigRational` arithmetic, ontology export, machine-closure checks, and static auditing by default.
Classic TLC `1.8.0` parity stays active when `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` and `TLCRS_ENGINE=interp` are set.
Domain crates (`tla-intern` through `tla-pcal`) and `xtask` keep zero external crates.

## 1. Current Branch Heads

| Branch / Tag | Commit | State |
| :--- | :--- | :--- |
| `main` (`v0.9.1`) | `140c07d` | Latest released unified binary |
| `next` (`v0.10.0-next`) | `0f573d0` | Wave 4 Tracks `4A`, `4B`, `4C`, `4D`, and `4E` merged |

## 2. Wave 4 Progress on `next`

See [`../01-Architecture/RFC-V010-WAVE4.md`](../01-Architecture/RFC-V010-WAVE4.md) and [`../02-Verification/BEYOND-TLC-SCORECARD.md`](../02-Verification/BEYOND-TLC-SCORECARD.md) for bounds and details.

| Track | PR | Scope | State |
| :--- | :---: | :--- | :--- |
| `4A` | `#227` | Vacuity checks (`--tlcrs-check-vacuity`) | Merged (`a432af0`) |
| `4B` | `#228` | Temporal soundness (`1B+`, `1C+`, `2A+`) | Merged (`15d7321`) |
| `4C` | `#229` | Semantic TLA+ to Lean 4 translation (`--tlcrs-ontology-lean`) | Merged (`e1799cf`) |
| `4D` | `#231` | Inductive checker, SMT-LIB2 export, `DRAT`/`LRAT` certificates (`--tlcrs-inductive`, `--tlcrs-proof-cert`) | Merged (`b6274eb`) |
| `4E` | `#232` | `\EE` liveness witnesses, CEGIS synthesis, sound `VIEW`, `2C+` coset-quotient symmetry liveness | Merged (`0f573d0`) |
| `4F` | In PR | Hybrid `BMC`/k-induction/`IC3-PDR`/DBM (`--tlcrs-engine=symbolic`), `2B+` `flat-jit` `\cdot`, nested `1A+` reorder | Verified (`CD-WAVE4-4F`) |

## 3. Verification Gates (`e1799cf`)

| Gate / Ruler | Measured Result | Notes |
| :--- | :--- | :--- |
| `governance-check.py --base next` | `GOVERNANCE_CHECK_OK (0 violations)` | `LOC <= 540`, `0` comments, `0` core deps, `#![forbid(unsafe_code)]` |
| `spock check --no-cache formal/spock/` | `222 / 222` passed | Includes `ext_ontology_lean_4c.spock` |
| `formal/tla/*.cfg` (`tlc-rs`) | `42 / 42` (`ok=14`, `bug=28`) | Includes `OntologyLean4C.tla` |
| `xtask eval-check` | `61` matched, `0` changed | Golden parity manifest |
| `xtask check-check` | `268` files, `1` matched, `0` changed | Golden parity manifest |
| `xtask cli-check` | `98 / 98` directed, `10 / 10` help | Uses sealed `golden/help-seals.tsv` |
| `xtask soundness-check` | `15 / 15` | Soundness gate |
| `xtask critical-check` | `33 / 33` | Safety-critical corpus |
| `xtask pcal-*` (5 rulers) | `89/89`, `93/93`, `89/89`, `88/88`, `10/10` | PlusCal parity rulers |
| `verify-beyond-tlc.py` | `10 / 10` (`3C lean=0`) | Verified with Lean `4.37.1` |

## 4. Verification Runbooks

### 4.1 Pre-RC Full Gate

Run the automated release gate script before cutting a Release Candidate:

```sh
scripts/pre-rc-gate.sh
```

### 4.2 Tier 1 Pre-Push Gate

Run these commands without Java or `.refs/`:

```sh
python3 scripts/governance-check.py --base next
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
spock check --no-cache formal/spock/
```

### 4.3 Tier 2 Oracle Gate

Run each differential ruler against the pinned oracle jars:

```sh
./target/release/xtask fetch-oracle
./target/release/xtask eval-check
./target/release/xtask check-check
./target/release/xtask cli-check --binary target/release/tlc-rs --work .oracle-out/cli-run
./target/release/xtask liveness-check --jar .refs/tla2tools-1.8.0.jar --binary target/release/tlc-rs --work .oracle-out/live-run
./target/release/xtask tlc18-check --binary target/release/tlc-rs --work .oracle-out/tlc18-run
./target/release/xtask help-check --binary target/release/tlc-rs --work .oracle-out/help-run
./target/release/xtask stress-check --jar .refs/tla2tools-1.8.0.jar --binary target/release/tlc-rs --work .oracle-out/stress-run --skip-fetch 1
```
