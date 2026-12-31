---
title: Technical Documentation Index
project: tlc-rs
version: v0.10.1-next
updated: 2026-12-30
---

# `tlc-rs` Technical Documentation

`tlc-rs` ships a unified Rust binary that implements SANY, PlusCal, and the TLC model checker.
The pinned Java TLC `v1.8.0` oracle defines classic-mode correctness.
All documents in this vault follow ASD-STE100 Simplified Technical English.

## Document Map

| Area | Document | Scope |
|---|---|---|
| **Architecture** | [`01-Architecture/ARCHITECTURE.md`](01-Architecture/ARCHITECTURE.md) | Workspace crates, execution pipeline, data layouts, and lock-free search |
| **CLI & Seals** | [`01-Architecture/CLI-REFERENCE.md`](01-Architecture/CLI-REFERENCE.md) | `tlc2.TLC` flags, exit codes, `--tlcrs-*` extensions, and `tla-seal` help |
| **Frontier Store** | [`01-Architecture/FRONTIER-STORE.md`](01-Architecture/FRONTIER-STORE.md) | Persistent frontier storage layout and invariants |
| **Wave 4 RFC** | [`01-Architecture/RFC-V010-WAVE4.md`](01-Architecture/RFC-V010-WAVE4.md) | `v0.10.x` Wave 4 tracks (`4A` through `4F`): theorem provers and symbolic expressiveness |
| **Scorecard** | [`02-Verification/BEYOND-TLC-SCORECARD.md`](02-Verification/BEYOND-TLC-SCORECARD.md) | Beyond-TLC capability matrix, bounds, and independent oracles |
| **Verification** | [`02-Verification/PARITY-AND-EQUIVALENCE.md`](02-Verification/PARITY-AND-EQUIVALENCE.md) | Oracle pin, `Fp64` and `Tok` invariants, normalization, and `xtask` rulers |
| **Strict Arguments** | [`02-Verification/STRICT-ARGUMENTS.md`](02-Verification/STRICT-ARGUMENTS.md) | Eager versus lazy argument equivalence rules and goldens |
| **Limits** | [`02-Verification/DECLARED-LIMITS.md`](02-Verification/DECLARED-LIMITS.md) | Platform boundaries, exit-`2` refusals, and corpus exclusions |
| **CPU Scaling** | [`03-Performance/CPU-SCALING-CAMPAIGN.md`](03-Performance/CPU-SCALING-CAMPAIGN.md) | Multi-core CPU scaling ledger |
| **Operator Purity** | [`03-Performance/OP-PURITY-SCC.md`](03-Performance/OP-PURITY-SCC.md) | Call-graph SCC purity analysis for recursive operators |
| **Ext Kind Tag** | [`03-Performance/EXT-KIND-TAG.md`](03-Performance/EXT-KIND-TAG.md) | Tag layout benchmark for extension value dispatch |
| **Census** | [`03-Performance/PERFORMANCE-CENSUS.md`](03-Performance/PERFORMANCE-CENSUS.md) | Measured optimizations, rejected dead ends, and benchmark rules |
| **Infrastructure** | [`03-Performance/INFRASTRUCTURE-IMPACT.md`](03-Performance/INFRASTRUCTURE-IMPACT.md) | Cloud `vCPU·s`, Peak RSS, `GiB·s`, and tier sizing |
| **Official Examples** | [`03-Performance/V050-OFFICIAL-EXAMPLES-BENCHMARK.md`](03-Performance/V050-OFFICIAL-EXAMPLES-BENCHMARK.md) | `tlaplus/Examples` parity and runtime comparison |
| **Discrete Compaction** | [`03-Performance/V070-DISCRETE-COMPACTION-BENCH.md`](03-Performance/V070-DISCRETE-COMPACTION-BENCH.md) | Exact discrete compaction A/B throughput and RSS report |
| **Unified Binary** | [`03-Performance/V090-UNIFIED-SINGLE-BINARY-BENCHMARK.md`](03-Performance/V090-UNIFIED-SINGLE-BINARY-BENCHMARK.md) | `v0.9.0` single-binary A/B benchmark across adapters |
| **Operations** | [`04-Operations/PROJECT-STATUS.md`](04-Operations/PROJECT-STATUS.md) | Current `v0.9.1` release and `v0.10.1-next` Wave 4 status |
| **Release Notes** | [`04-Operations/RELEASE-NOTES-v0.9.0.md`](04-Operations/RELEASE-NOTES-v0.9.0.md) | `v0.9.0` unified binary release notes |
| **Release Notes** | [`04-Operations/RELEASE-NOTES-v0.9.1.md`](04-Operations/RELEASE-NOTES-v0.9.1.md) | `v0.9.1` stabilization release notes |
| **Security** | [`04-Operations/SECURITY-POSTURE.md`](04-Operations/SECURITY-POSTURE.md) | Supply-chain rules, isolated `unsafe` audit, MCP confinement, and SAST baseline |

## Reading Order

1. Read [`04-Operations/PROJECT-STATUS.md`](04-Operations/PROJECT-STATUS.md) for current release status, Wave 4 progress, and CI runbooks.
2. Read [`01-Architecture/RFC-V010-WAVE4.md`](01-Architecture/RFC-V010-WAVE4.md) and [`02-Verification/BEYOND-TLC-SCORECARD.md`](02-Verification/BEYOND-TLC-SCORECARD.md) before Wave 4 work.
3. Read [`01-Architecture/ARCHITECTURE.md`](01-Architecture/ARCHITECTURE.md) and [`01-Architecture/CLI-REFERENCE.md`](01-Architecture/CLI-REFERENCE.md) before modifying code.
4. Read [`02-Verification/PARITY-AND-EQUIVALENCE.md`](02-Verification/PARITY-AND-EQUIVALENCE.md) and [`02-Verification/DECLARED-LIMITS.md`](02-Verification/DECLARED-LIMITS.md) before triaging oracle diffs.
5. Read [`04-Operations/SECURITY-POSTURE.md`](04-Operations/SECURITY-POSTURE.md) before changing dependencies or `unsafe` modules.
