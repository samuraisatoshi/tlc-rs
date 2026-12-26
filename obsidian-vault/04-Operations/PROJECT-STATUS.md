---
title: Project Status and Verification Runbook
project: tlc-rs
version: v0.8.0-next
updated: 2026-12-25
---

# Project Status (`v0.8.0-next` on `next`, `v0.7.0` released)

`tlc-rs` ships four artifacts: `tlc-rs` (zero external crates), `tlc-rs-jit` (`jit/` Cranelift `flat-jit` engine), `tlc-rs-ext` (`ext/` exact `Reals` adapter), and `tlc-rs-ontology` (`ontology/` `oxrdf`/`oxttl` adapter).
All artifacts target the single frozen **Java TLC `v1.8.0`** oracle (`oracle-tlc18-8650790`, `rev 8650790`, SHA-256 `146093074e502bcb04763af8c32bb70d29f7ce7bc1a0f1107b139725385dcf89`).

## 1. Parity and Verification Summary

| Gate / Ruler | Measured Result | Reference Manifest / Mode |
| :--- | :--- | :--- |
| `check-check` | `267 / 268` equal + `1` verified `known-tlc18` (`TLCGetNamedUndefined`, `jvm-artifact`, exit `151`) | `golden/check-corpus.tsv` + `golden/check-known-tlc18.tsv` (`0` JVMs) |
| `eval-check` | `236 / 297` equal + `1` excluded + `61` verified `known-tlc18` (`61/61` match live `TLC 1.8.0` exit and totals) | `golden/eval-corpus.tsv` (`v1.7.4`) + `golden/eval-known-tlc18.tsv` (`0` JVMs) |
| `cli-check` | `corpus 254 / 295` + `41` verified `known-tlc18`, `ASB 294 / 295` + `1` verified (`RandomElementXandY` upstream NPE), directed `98 / 0`, help `10 / 10` | `golden/cli-corpus.tsv` + `golden/cli-known-tlc18.tsv` + `golden/cli-decision-known-tlc18.tsv` (`0` JVMs) |
| `liveness-check` | `104 / 104` at `-fp 0,3,12,46` (`0` diffs, `0` excluded) | Live `tla2tools-1.8.0.jar` (`rev 8650790`) |
| `tlc18-check` | `equal 22 \| known 4 \| changed 0 \| new 0 \| stale 0` | Official `tla2tools-1.8.0.jar` (`rev 8650790`) |
| `help-check` | `356 / 356` | `golden/help-seals.tsv` (`70` sealed rows, `0` JVMs) |
| `stress-check` | `8 / 8` cases (`STRESS_CHECK_OK`) | Live `tla2tools-1.8.0.jar` (`rev 8650790`) + `DFID` `check_fps` overflow fix (`#167`) |
| `governance-check.py` | `GOVERNANCE_CHECK_OK (0 violations)` | `LOC <= 540`, `0` comments, `0` external core crates, `#![forbid(unsafe_code)]` |
| `spock` | `180 / 180` models passed (`0.20 s`) | `formal/spock/` (`--no-cache`) |
| `pre-rc-gate.sh` | `6 / 6` gates (`PRE_RC_GATE_OK`, `7` differential rulers in Gate 5) | Issues (`0`), governance, Tier 1 (`core`, `jit`, `ext`, `ontology`), Spock, Oracle, `examples-parity.py` |
| `examples-parity.py` | `tlc-rs` `245 / 245`; `tlc-rs-jit` `245 / 245`; `rs` vs `jit` `245 / 245`; modes: `interp=215`, `flat-jit-pure=25`, `flat-jit-hybrid=5`; wall (`141` searched): `TLC18=375.15s`, `rs=185.53s` (`2.02x` agg, `22.82x` med), `jit=191.95s` (`1.95x` agg, `6.63x` med) | `245` official `tlaplus/Examples` specs vs `TLC 1.8.0` (`60s` timeout default in `pre-rc-gate.sh`) |
| `pcal-*` (5 rulers) | `port 89/89`, `labels 93/93`, `ast-raw 89/89`, `gen 88/88`, `crc 10/10` | `corpus/pcal-test-model` and `corpus/pcal-examples` |

## 2. Beyond-TLC Wave 2 and Wave 3 Capabilities on `next`

All Wave 2 and Wave 3 capabilities merged on `next` remain opt-in (`--tlcrs-ext`, `--tlcrs-audit`, or `--tlcrs-ontology`) except exact compaction (transparent).
The current Hillel Wayne Beyond-TLC challenge score is `10 / 10`.

| Wave | PR | Capability | Independent Oracle |
| :--- | :---: | :--- | :--- |
| `2A` | `#154` | `-+->` (*while-plus*) under `--tlcrs-ext` | Brute-force finite-lasso prefix oracle (`80` random graphs) |
| `2B` | `#155` | `\cdot` and `ENABLED Next^+ /\ P` under `--tlcrs-ext` | Boolean relation-matrix + Warshall/Floyd oracle |
| `2C` | `#160` | Sound `SYMMETRY` liveness (Emerson–Sistla) + `OrdinalSymmetry` under `--tlcrs-ext` | Unsymmetrized differential oracle (including non-abelian $S_3$) |
| `2D` | `#161` | Exact discrete domain compaction (`tla-layout` + `Conv::SparseInt` + `jit/`) | Metamorphic parity (`0` fallbacks) and A/B report ([`V070-DISCRETE-COMPACTION-BENCH.md`](../03-Performance/V070-DISCRETE-COMPACTION-BENCH.md): `1.99x–2.02x` `flat-interp`, `2.06x–2.73x` `flat-jit`) |
| `2E` | `#158` | Static pre-proof auditor (`--tlcrs-audit` + MCP `tlcrs_spec_audit`) | Synthetic defect corpus (`4` finding codes, `5W2H` + `tlcrs.trace.v1`) |
| `3P0` | `#176` | Isolated `ext/` and `ontology/` workspaces, `deny.toml` pins, and core ports | `cargo deny check` (`4/4` workspaces) and `0` external core crates |
| `3B` | `#177` | Exact `Reals` arithmetic (`CoreI128Exact` in `tlc-rs`; `BigRational` in `tlc-rs-ext`) | Ring/field algebraic property suite and `0` IEEE 754 rounding drift |
| `GOV` | `#178` | Deterministic governance hard gates (`#![forbid(unsafe_code)]`, `governance-check.py`, hooks, `CODEOWNERS`, CI) | `GOVERNANCE_CHECK_OK (0 violations)` enforced locally and in CI |
| `3C` | `#179` | Ontology alignment and Lean 4 export (`--tlcrs-ontology`, `tlc-rs-ontology`) | RDF/Turtle round-trip, negative gap corpus, and `lean v4.37.1` exit `0` |
| `3A` | `#180` | Temporal existential `\EE` refinement witnesses via native `CdclOracle` | `240`-graph brute-force differential oracle and `ext_temporal_exists_test` (`9/9`) |

## 3. Release Artifacts

| Target | Archives |
| :--- | :--- |
| `x86_64-unknown-linux-gnu` | `tlc-rs`, `tlc-rs-jit` (`.tar.gz`) |
| `aarch64-unknown-linux-gnu` | `tlc-rs`, `tlc-rs-jit` (`.tar.gz`) |
| `aarch64-apple-darwin` | `tlc-rs`, `tlc-rs-jit` (`.tar.gz`) |
| `x86_64-apple-darwin` | `tlc-rs`, `tlc-rs-jit` (`.tar.gz`) |
| `x86_64-pc-windows-msvc` | `tlc-rs`, `tlc-rs-jit` (`.zip`) |

## 4. Verification Runbooks

### 4.1 Pre-RC Full Gate

Run the automated six-gate release script before cutting a Release Candidate:

```sh
scripts/pre-rc-gate.sh
```

### 4.2 Tier 1 Pre-Push Gate

Run these commands without Java or `.refs/`:

```sh
python3 scripts/governance-check.py
cargo +1.97.1 fmt --all -- --check
cargo +1.97.1 clippy --workspace --all-targets -- -D warnings
cargo +1.97.1 test --workspace --locked
for ws in jit ext ontology; do
  (cd "$ws" && cargo +1.97.1 fmt --all -- --check && cargo +1.97.1 clippy --workspace --all-targets -- -D warnings && cargo +1.97.1 test --workspace --locked)
done
cargo deny check
cargo deny --manifest-path jit/Cargo.toml --all-features --locked --config jit/deny.toml check
cargo deny --manifest-path ext/Cargo.toml --all-features --locked --config ext/deny.toml check
cargo deny --manifest-path ontology/Cargo.toml --all-features --locked --config ontology/deny.toml check
```

### 4.3 Tier 2 Oracle Gate

Fetch pinned oracle jars and run each differential ruler:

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
