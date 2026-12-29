# v0.9.0 Unified Single-Binary Benchmark and Parity Report

---
project: tlc-rs
title: v0.9.0 Unified Single-Binary Benchmark and Parity Report
updated: "2026-12-28"
version: v0.9.0
---

# `tlc-rs v0.9.0` — Unified Single-Binary Benchmark and Parity Report

This report records verified measurements for the unified `tlc-rs` binary on `next` (`9dd81ce`).
Zero feature flags activate `Auto` (`flat-jit`), `--tlcrs-ext`, `--tlcrs-check-machine-closure`, and `--tlcrs-audit=warn`.
Classic **Java TLC `1.8.0`** parity remains available with `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` and `TLCRS_ENGINE=interp`.

## 1. Test Environment and Pinned Oracles

| Property | Value |
| :--- | :--- |
| Commit | `9dd81ce` (`next`, PR `#216` unified single binary) |
| Reference Oracle | Frozen **Java TLC `1.8.0`** (`oracle-tlc18-8650790`, `rev 8650790`) |
| Official Corpus | `245` paired specs from `tlaplus/Examples` (`334c3983`) |
| Execution Config | `-workers 1`, `timeout=60s`, `jobs=4` (reusing frozen TLC `1.8.0` baseline) |
| Wrong Verdicts / Counts | **`0` wrong verdicts, `0` wrong state counts** |

## 2. Official `tlaplus/Examples` Results (`245` Specs)

| Mode | Result vs TLC `1.8.0` | Timeout Diffs (`60s` cap, `jobs=4`) | Wall Total (`139` searched) | Aggregate Speedup | Median Speedup |
| :--- | :--- | :--- | ---: | ---: | ---: |
| **Java TLC `1.8.0`** | Baseline | Baseline | `427.52 s` | `1.00x` | `1.00x` |
| **`tlc-rs` Classic (`=off`)** | `244 / 245` ok | `1` (`BufferedRandomAccessFile`) | `284.55 s` | **`1.50x`** | **`9.91x`** |
| **`tlc-rs` Unified (zero flags)** | `240 / 245` ok | `5` (`MCNanoMedium`, `FastPaxos`, `APbcastFolklore`, `BufferedRandomAccessFile`, `TLCSailfish1`) | `400.14 s` | **`1.07x`** | **`8.88x`** |

Note: `CoffeeCan3000Beans` timed out on both TLC `1.8.0` and unified `tlc-rs` (`ok:both_timeout`), while classic finished within `60s`.
Zero semantic mismatches occurred across all `245` specifications.

## 3. Unified Engine Dispatch Breakdown (`245` Specs)

| Engine Mode | Spec Count | Notes |
| :--- | ---: | :--- |
| `interp` | `216` | Full TLA+ semantics with exact `BigRational` (`3B`) and extensions |
| `flat-jit-pure` | `24` | Compiled Cranelift native code path (`Auto`) |
| `flat-jit-hybrid` | `5` | Mixed compiled and interpreter fallback path |

## 4. Zero-Flag Validation Suites

| Suite | Result | Notes |
| :--- | :--- | :--- |
| `spock check --no-cache formal/spock/` | `209 / 209` passed (`0.16 s`) | Includes `6` joint `unified_*.spock` models |
| `xtask soundness-check` | `15 / 15` passed | Adversarial soundness invariants |
| `xtask critical-check` | `33 / 33` passed | `orbital-booster`, `fsd-aeb`, `icu-life-support` (`strict=5 default_warn=0`) |
| `examples/10-beyond-tlc/verify-beyond-tlc.py` | `10 / 10` passed | Zero-flag defaults (`1A`–`3B`), `def_warn=0(True)`, `lean=0` |
| `scripts/beyond-tlc-scorecard.py` | `10 / 10` passed | Zero-flag defaults, `lean exit 0` |
| `xtask stress-check` | `8 / 8` passed | Stress fixtures vs TLC `1.8.0` |

## 5. Reproduce Locally

```sh
cargo build --release --locked -p tla-cli -p xtask
python3 scripts/examples-parity.py --timeout 60 --jobs 4 --out /tmp/tlcrs-v090-examples.json
python3 examples/10-beyond-tlc/verify-beyond-tlc.py
python3 scripts/beyond-tlc-scorecard.py --jar .refs/tla2tools-1.8.0.jar --tlc-rs target/release/tlc-rs
```

