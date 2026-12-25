---
title: v0.7.0 Exact Discrete Domain Compaction A/B Benchmark
project: tlc-rs
version: v0.7.0-draft
updated: 2026-12-24
---

# `v0.7.0` Exact Discrete Domain Compaction A/B Benchmark

This report measures the throughput, wall time, and Peak RSS impact of Wave 2D (`tla-layout/src/compact_domain.rs` and `Conv::SparseInt`).
All runs executed on the same host with identical specifications, configurations, and `-workers 1`.

## 1. Environment and Methodology

| Parameter | Value |
| :--- | :--- |
| Host CPU | Apple M5 (`arm64`) |
| OS | `macOS-27.2.1-arm64-arm-64bit-Mach-O` |
| Toolchain | `rustc 1.97.1` (`--release --locked`) |
| Core binary | `target/release/tlc-rs` |
| JIT binary | `jit/target/release/tlc-rs-jit` |
| Samples per cell | `3` runs (median reported) |
| Timing and RAM | Python `time.perf_counter()` + `/usr/bin/time -l` (`maximum resident set size`) |

## 2. Compaction Policy

`tla-layout/src/compact_domain.rs` compacts a finite sorted integer domain into `Kind::Enum(Universe)` when all three conditions hold:

1. Cardinality is between `2` and `1024`.
2. Numeric span (`high - low + 1`) is at least `64`.
3. Sparsity ratio (`span / cardinality`) is at least `4`.

Dense intervals remain `Kind::Int`.
`tla-layout/src/fp_plan.rs` hashes the original `Value::Int` bytes via `Op::Enum`, preserving bit-identical `Fp64` fingerprints.
`tla-eval/src/flat/convert.rs` adds `Conv::SparseInt` using `Eq` and `Select` instructions for exact lookup with `ABSENT` trapping.

## 3. A/B Results

### 3.1 `SparseEpochNet` (`Epochs = {0, 100000, 1000000, 10000000, 100000000}`, `Nodes = 1..7`)

| Engine | Exit | Generated | Distinct | Median Wall (s) | Throughput (states/s) | Speedup vs `interp` | Peak RSS (MiB) | Flat Coverage |
| :--- | :---: | ---: | ---: | ---: | ---: | :---: | ---: | :--- |
| `interp` (`tlc-rs`) | `0` | `2,448,986` | `154,722` | `0.6777` | `3,613,702` | `1.00x` | `25.69` | N/A |
| `flat-interp` (`tlc-rs`) | `0` | `2,448,986` | `154,722` | `0.3403` | `7,196,222` | `1.99x` | `32.05` | `154,722 / 154,722` (`0` fallback) |
| `flat-jit` (`tlc-rs-jit`) | `0` | `2,448,986` | `154,722` | `0.2480` | `9,874,781` | `2.73x` | `43.97` | `154,722 / 154,722` (`0` fallback) |

### 3.2 `SparsePortRouter` (`Ports = {80, 443, 8080, 30000, 65000}`, `Slots = 1..6`)

| Engine | Exit | Generated | Distinct | Median Wall (s) | Throughput (states/s) | Speedup vs `interp` | Peak RSS (MiB) | Flat Coverage |
| :--- | :---: | ---: | ---: | ---: | ---: | :---: | ---: | :--- |
| `interp` (`tlc-rs`) | `0` | `1,383,481` | `57,645` | `0.2533` | `5,462,362` | `1.00x` | `22.59` | N/A |
| `flat-interp` (`tlc-rs`) | `0` | `1,383,481` | `57,645` | `0.1251` | `11,055,900` | `2.02x` | `27.36` | `57,645 / 57,645` (`0` fallback) |
| `flat-jit` (`tlc-rs-jit`) | `0` | `1,383,481` | `57,645` | `0.1227` | `11,272,056` | `2.06x` | `38.73` | `57,645 / 57,645` (`0` fallback) |

## 4. Analysis

1. Both sparse-integer models achieved `100%` flat and JIT state coverage with `0` interpreted fallbacks and `0` layout traps.
2. Exact generated and distinct state counts matched `interp` in every run (`100%` parity).
3. `flat-interp` delivered `1.99x–2.02x` higher throughput than `interp` with `~5–6 MiB` additional RSS from flat buffers and lookup tables.
4. `flat-jit` delivered `2.06x–2.73x` higher throughput than `interp` with `~16–18 MiB` additional RSS from Cranelift compilation.
5. Without compaction, dense integer lookup tables over spans exceeding `65,536` failed lowering and forced interpreter fallback.
