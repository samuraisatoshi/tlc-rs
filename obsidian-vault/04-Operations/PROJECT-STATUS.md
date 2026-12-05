---
title: Project Status and Verification Runbook
project: tlc-rs
version: v0.4.0
updated: 2026-12-04
---

# Project Status (`v0.4.0`)

Tag `v0.4.0` passes all `12` parity rulers and outperforms `tla2tools.jar` (`v1.7.4`, commit `5a47802`) at `1` and `8` workers.

## 1. Parity Summary (`12 / 12` Rulers Green)

| Ruler | Measured Result | Reference Manifest / Mode |
|---|---|---|
| `check-check` | `267 / 267` | `golden/check-corpus.tsv` + `.refs/` corpus (`0` JVMs) |
| `eval-check` | `297 / 297` (`1` excluded: `UserModuleOverride`) | `golden/eval-corpus.tsv` + `.refs/` corpus (`0` JVMs) |
| `cli-check` | `295 / 295`, decisions `294 / 294`, directed `87 / 0` | `golden/cli-corpus.tsv` + `.refs/` corpus (`0` JVMs) |
| `pcal-port` | `89 / 89` comparable | `golden/pcal/port-baseline.tsv` (`corpus/pcal-test-model`) |
| `pcal-labels` | `93 / 93` | `golden/pcal/labels-baseline.tsv` (`corpus/pcal-test-model`) |
| `pcal-ast-raw` | `89 / 89` | `golden/pcal/ast-raw-baseline.tsv` (`corpus/pcal-test-model`) |
| `pcal-gen` | `88 / 88` | `golden/pcal/gen-baseline.tsv` (`corpus/pcal-test-model`) |
| `pcal-crc` | `10 / 10` | `golden/pcal-crc/` (`corpus/pcal-examples`) |
| `help-check` | `242 / 242` | `golden/help-seals.tsv` (`0` JVMs) |
| `liveness-check` | `27 / 27` (`1` excluded: `EWD840/MC`) | `golden/liveness-excluded.tsv` + live jar |
| `limits-check` | `18 / 18` scenarios (`0` diffs) | `xtask/limit-fixtures` + live jar |
| `robust-check` | `699` cases (`671` equal, `0` diffs, `0` panics) | `golden/robust-baseline.tsv` + live jar |

## 2. Performance Summary (`Apple M2 Max`, `8` P-Cores + `4` E-Cores)

| Workload & Metric | `tlc-rs v0.4.0` | `tla2tools.jar v1.7.4` | Ratio |
|---|---:|---:|---|
| `DieHard` (`252` states, `1` worker wall) | `0.065 s` | `0.702 s` | `10.8x` faster (`0` JVM startup) |
| `MCLamportMutex` (`1` worker wall) | `12.14 s` | `~15.0 s` | `1.24x` faster |
| `MCLamportMutex` (multi-worker wall) | `2.05 s` (`8` workers) | `3.84 s` (`12` workers) | `1.87x` faster |
| `MCLamportMutex` (total CPU time) | `16.22 s` (`8` workers) | `19.37 s` (`4` workers) | `1.19x` less CPU (`98.8%` 8-core cycle efficiency) |
| `MCLamportMutex` (peak RSS) | `129 MB` | `167 MB` (`-Xmx48m`) | `1.29x` less memory |

## 3. Verified Platforms

| Platform | Compiler | Verified Gates |
|---|---|---|
| macOS `26.6.2` `aarch64` (`12` cores) | `rustc 1.97.1` | `build`, `test`, `clippy -D warnings`, `fmt --check`, and all `12` rulers |
| Linux `aarch64` (Debian `12`, kernel `7.1.8`, `6` vCPU) | `rustc 1.97.1` | `build`, `test` (`1,147` tests, `0` failed), `clippy -D warnings`, `fmt --check`, `5` PlusCal rulers, `limits-check` |
| Ubuntu `latest` `x86_64` (GitHub Actions) | `rustc 1.97.1` | Tier 1 push gates (`ci.yml`) and Tier 2 scheduled/manual oracle + `bench-check` (`oracle.yml`) |

## 4. Verification Runbooks

### 4.1 Tier 1 Pre-Push Gate (No Java or `.refs/` Required)

Run these commands in sequence and stop on any non-zero exit code:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release --workspace
./target/release/xtask pcal-port --corpus corpus/pcal-test-model
./target/release/xtask pcal-labels --corpus corpus/pcal-test-model
./target/release/xtask pcal-ast-raw --corpus corpus/pcal-test-model
./target/release/xtask pcal-gen --corpus corpus/pcal-test-model
./target/release/xtask pcal-crc --corpus corpus/pcal-examples
./target/release/xtask help-check --binary target/release/tlc-rs --work .oracle-out/help-run
```

### 4.2 Tier 2 Corpus and Live-Oracle Gate (Requires `.refs/` and Java)

Fetch and verify pinned oracle artifacts first, then run each ruler in a fresh `--work` directory:

```sh
./target/release/xtask fetch-oracle
./target/release/xtask doctor
./target/release/xtask check-check
./target/release/xtask eval-check
./target/release/xtask cli-check --binary target/release/tlc-rs --work .oracle-out/cli-run
./target/release/xtask liveness-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs --work .oracle-out/live-run
./target/release/xtask limits-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs
./target/release/xtask robust-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs --specs 27 --concurrent-specs 18 --work .oracle-out/robust-run
```
