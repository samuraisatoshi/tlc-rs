---
title: Supply-Chain and Static Analysis Posture
project: tlc-rs
version: v0.4.0
updated: 2026-12-04
---

# Security Posture

`tlc-rs` ships a zero-dependency Rust binary and isolates all `38` Python and `8` Java offline scripts inside `xtask/`.

## 1. Supply-Chain Baseline (`Cargo.lock` at `v0.4.0`)

| Metric | Measured Value | Verification Command |
|---|---:|---|
| Workspace packages in `Cargo.lock` | `11` | `rg '^name = ' Cargo.lock` |
| External registry or Git crates (`source =`) | `0` | `rg '^source = ' Cargo.lock` |
| Custom `build.rs` scripts | `0` | `find tla-* xtask -name build.rs` |
| Shipped binary dependencies (`tlc-rs`) | `0` external (`std` only) | `tla-cli/Cargo.toml:17-20` |

Adding any third-party crate requires explicit owner approval, a pinned version, and a fresh dependency vulnerability scan.

## 2. Static Code Analysis Baseline (Snyk Code `v1.1305.1`, `2026-10-30`)

Recorded at tree `62c6ac1` (`9` `tla-*` crates + `xtask`):

| Target Scope | Critical / High | Medium | Low | Notes |
|---|---:|---:|---:|---|
| Rust crates (`tla-*` and `xtask/src/`) | `0` | `0` | `0` | `0` SAST findings in Rust code |
| `xtask/generators/*.py` (`19` files flagged) | `0` | `1` (`CWE-78`) | `43` (`CWE-23`) | Local developer corpus generators only |
| `xtask/oracle-tools/*.java` (`8` files flagged) | `0` | `0` | `13` (`CWE-23`) | Local JVM probes run against `.refs/tla2tools.jar` |

## 3. Triage of Development-Tool Findings

- **Medium finding (`xtask/generators/run_eval_batch.py:30`, `CWE-78`)**: `run_eval_batch.py` calls `subprocess.Popen([xtask, "eval-run", tla, cfg])` (`shell=False`) on local corpus paths.
- **Low findings (`43` Python + `13` Java, `CWE-23`)**: These offline scripts open developer-supplied local corpus and output paths by design.
- **No `.snyk` suppression file**: The repository omits `.snyk` path exclusions on `xtask/` so future scans audit all generator changes.
- **Help seal guard**: `tla-seal` (`tla-seal/src/lib.rs:13`) verifies SHA-256 help digests, and `--help-llm` truncates unknown tokens at `40` characters.
