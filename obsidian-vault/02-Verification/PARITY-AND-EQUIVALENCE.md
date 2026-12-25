---
title: Operating Premises and Equivalence Guarantees
project: tlc-rs
version: v0.7.0-next
updated: 2026-12-24
---

# Operating Premises and Equivalence Guarantees

`tlc-rs` enforces byte-for-byte result parity against the pinned `TLA+ Tools 2.19` (`v1.7.4`) Java implementation.
Speed optimizations do not alter verdicts, exit codes, state counts, fingerprints, or counterexamples.

## 1. Reference Oracle Pin

| Property | Value |
|---|---|
| Upstream repository | `https://github.com/tlaplus/tlaplus` |
| Tag and commit | `v1.7.4`, commit `5a47802b5c391f59ecdd44117981f4ff8c0656ba` |
| Banner string | `TLC2 Version 2.19 of 08 August 2024 (rev: 5a47802)` |
| Local oracle path | `.refs/tla2tools.jar` (`2,274,532 B`) |
| Oracle SHA-256 | `936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88` |
| Benchmark corpus commit | `tlaplus/Examples` at `334c3983a2f44ac78fce89d1d20aa79ceb3e6987` (`xtask/src/domain/fetch_oracle.rs:22`) |

Run `cargo xtask fetch-oracle` to download pinned artifacts and `cargo xtask doctor` to verify all hashes before running jar rulers.

| TLC `v1.8.0` jar (opt-in) | Value |
|---|---|
| Fetch command | `cargo xtask fetch-oracle --with-tlc18` |
| Local path | `.refs/tla2tools-1.8.0.jar` (`4,515,162 B`) |
| Release commit | `865079098ff49444e6e0b814adf9f88699db9d61` (`rev 8650790`) |
| Immutable mirror URL | `https://github.com/samuraisatoshi/tlc-rs/releases/download/oracle-tlc18-8650790/tla2tools-1.8.0-8650790.jar` |
| SHA-256 | `146093074e502bcb04763af8c32bb70d29f7ce7bc1a0f1107b139725385dcf89` |
| `doctor` line | `jar 1.8`: advisory only; it does not change the exit status |

Do not use the `v1.8.0` jar as the oracle of the `v1.7.4` rulers. The single source of truth for them stays `.refs/tla2tools.jar`. Only `tlc18-oracle` (section 5.3) reads the `v1.8.0` jar.

## 2. Core Port Premises

1. **Single source of truth**: `.refs/tla2tools.jar` decides every semantic, formatting, and error-reporting detail.
2. **Byte-for-byte parity**: Normalized stdout/stderr, exit codes, generated/distinct state counts, search depth, outdegree statistics, and error traces match the jar.
3. **Zero silent fallback**: Unsupported option combinations terminate immediately with exit code `2` (`tla-cli/src/refusal.rs:6`) and do not emit the completion banner.
4. **Errors as values**: Specification evaluation faults map to `EC` codes and `ValueError`; unhandled panics classify as `EXIT_DEFECT` (`3`).

### 2.1 Four-Level Divergence Arbitration Contract

Neither `TLC 1.8.0` nor agreement between `1.7.4` and `1.8.0` is blind ground truth.
Upstream builds can carry inherited `1.7.4` bugs or new rolling regressions.
Use this table to arbitrate every divergence (`tlc-rs != TLC 1.8.0`).

| Level | Arbiter | Scope | Rule |
| :---: | :--- | :--- | :--- |
| `1` | Pure TLA+ semantics (*Specifying Systems* + independent oracles) | Logic, sets, functions, actions, invariants, liveness | Independent mathematics decides correctness. Do not copy upstream mathematical bugs. |
| `2` | Operational contracts (`StandardModules/*.tla` + commit provenance) | `TLC`, `TLCExt`, CLI behavior, exit codes | Check the formal contract and upstream commit to separate defects from intentional changes. |
| `3` | `1.7.4` vs `1.8.0` triangulation | Origin triage only | Triangulation classifies whether a behavior is inherited or new. It does not prove correctness. |
| `4` | Explicit divergence class | Every tracked exception | Label each exception `tlc-rs-defect`, `intentional-1.8-change`, `upstream-bug` (with reproducer and proof), or `--tlcrs-ext`. |

## 3. Mathematical Equivalence Mechanisms

- **`Fp64` polynomial identity**: `tla-value/src/generated/fp64_polys.rs` embeds the exact `131` irreducible polynomials (`-fp 0..130`) from `tlc2.util.FP64`.
- **Algebraic wide steps**: Multi-byte `Fp64` steps (`4 B`, `5 B`, `8 B`) match single-byte stepping across all lengths and seeds.
- **Global `Tok` numbering**: `tla-intern` assigns sequential `Tok` IDs (`1..N`) matching SANY builtin, module, and `.cfg` load order.
- **Sequential determinism**: `-workers 1` executes `tla-check/src/checker/worker.rs` exclusively (`MCLamportMutex` normalized MD5 `a5873b981361887050cf2b804d6c18a3`).
- **Multi-worker invariance**: `tla-cli/tests/pool.rs` checks `1, 2, 4, 8` workers for identical exit codes, state totals, depths, and trace lengths.

## 4. Output Normalization Contract

`xtask/src/domain/normalizer.rs:40` (`normalize`) masks only machine-dependent or clock-dependent fields on both sides:

- **Startup banner**: `normalize` replaces `fp <n>`, `seed <n>`, core count, heap/offheap MB, `pid`, `<ENV>`, and queue/FPSet class names.
- **Timestamps and durations**: `normalize` masks wall-clock timestamps, `Finished in <duration>`, and periodic `Progress(...)` lines.
- **Filesystem paths**: `normalize` replaces sandbox paths with `<SPECDIR>`, standard-module temp paths with `<STDLIB>`, and jar URLs with `<JAR>`.
- **Collision probability values**: `normalize` masks floating-point `val = <p>` numbers only on the `2` TLC collision-probability lines.
- **Multi-worker robustness comparison**: `concurrent_text` (`xtask/src/domain/robust.rs:276`) compares exit codes, verdicts, and state totals while omitting race-dependent depth.

## 5. Automated Parity Rulers (`cargo xtask`)

### 5.1 Primary Release Rulers (`12` Rulers)

| Ruler | Mode | Measured Result | What `xtask` Verifies |
|---|---|---|---|
| `check-check` | Golden + `.refs/` (`golden/check-corpus.tsv`) | `267 / 267` | Safety BFS state totals, depths, exit codes, and error traces |
| `eval-check` | Golden + `.refs/` (`golden/eval-corpus.tsv`) | `297 / 297` (`1` excluded) | Bounded BFS (`1,000` states) fingerprints and successor order |
| `cli-check` | Golden + `.refs/` (`golden/cli-corpus.tsv`, `0` JVMs) | `295 / 295`, decisions `294 / 294`, directed `98 / 0` | Full `tlc-rs` process CLI output and exit codes |
| `pcal-port` | Golden (`corpus/pcal-test-model`) | `89 / 89` comparable | PlusCal parser AST parity |
| `pcal-labels` | Golden (`corpus/pcal-test-model`) | `93 / 93` | `-reportLabels` output and symbol rename reports |
| `pcal-ast-raw` | Golden (`corpus/pcal-test-model`) | `89 / 89` | `AST.toString()` byte-for-byte comparison |
| `pcal-gen` | Golden (`corpus/pcal-test-model`) | `88 / 88` | Generated TLA+ `BEGIN TRANSLATION` module byte-for-byte |
| `pcal-crc` | Golden (`corpus/pcal-examples`) | `10 / 10` | `pcal.Validator` warning windows in SANY output |
| `help-check` | Binary vs `golden/help-seals.tsv` | `341 / 341` | Sealed LLM help topics, aliases, and `--help-llm` queries |
| `liveness-check` | Live jar (`-lncheck final`, `-fp 0,3,12,46`) | `108 / 108` runs (`1` spec excluded) | Temporal properties, `WF`/`SF` fairness, and lasso traces |
| `limits-check` | Live jar (`xtask/limit-fixtures`) | `18 / 18` (`0` diffs) | Memory, time, output, disk, invalid-option, and signal limits |
| `robust-check` | Live jar (`--specs 27 --concurrent-specs 18`) | `699` cases (`671` equal, `0` diffs, `0` panics) | `29` deterministic mutation recipes plus multi-worker runs |

### 5.2 Layer and Corpus Rulers

| Command | Verified Target |
|---|---|
| `lexer-check` | Token stream parity across `test-model` (`golden/lexer-corpus.tsv`) and `83` edge fixtures |
| `config-check` | `ModelConfig` `.cfg` parity across `golden/config-corpus.tsv` and `110` edge fixtures |
| `parser-check` | Syntax tree parity across `golden/parser-corpus.tsv`, `10` standard modules, and `110` fixtures |
| `sema-check` | Canonical SANY semantic graph across `golden/sema-corpus.tsv` (`382 / 382`) and `601` fixtures |
| `intern-check` | `UniqueString` `Tok` table order across `golden/intern-corpus.tsv` and `601` fixtures |
| `value-check` | `Value` operations and `Values.ppr` formatting across `964 / 964` `.vscript` cases |
| `bench-check` | `tlaplus/Examples` parity (`140` comparable specs in `8` shards against `golden/bench-baseline.tsv`) |

### 5.3 Additive TLC `v1.8.0` Fixture Ruler (`tlc18-check`)

TLC `1.8` is the target reference. The `tlc18-check` ruler measures the distance to it. It does not change any `v1.7.4` ruler, golden file, or normalizer.

| Item | Value |
|---|---|
| Cases | `xtask/tlc18-fixtures/cases.tsv` (`id`, `spec`, `cfg`, `args`), `26` cases |
| Default arguments | `-workers 1 -fp 0 -seed 1 -noTE`, unless the case tests these options |
| Expected text | `xtask/tlc18-fixtures/expected/<id>.out`: the `1.8` stdout, stderr, and `status exit:N` |
| Ledger | `xtask/tlc18-fixtures/known.tsv` (`id`, short reason, SHA-256 of the masked `tlc-rs` text) |
| Normalization | `canonical_text_tlc18` (`xtask/src/domain/tlc18.rs`): the `1.8` masks, then the section 4 normalizer |
| CI | Not wired yet. Add `fetch-oracle --with-tlc18` and `tlc18-check` to `.github/workflows/oracle.yml`. |

The `1.8` masks apply on this path only:

1. The version banner (`1.8` CalVer and rev, or the `v1.7.4` banner of `tlc-rs`) becomes `TLC2 Version <VERSION>`.
2. The temporary folder of a `1.8` standard-module line becomes `<STDLIB>`. The jar URL suffix stays.
3. The program name of the `1.8` usage line becomes `<TLC>`. The `[-help]` text stays.
4. The epoch of the trace-exploration spec path becomes `<EPOCH>`.

| Status | Text | In `known.tsv` | Result |
|---|---|---|---|
| `equal` | Same | No | Pass |
| `known` | Different, same SHA-256 | Yes | Pass |
| `changed` | Different, other SHA-256 | Yes | Fail |
| `new` | Different | No | Fail |
| `stale` | Same | Yes | Fail |

A signal or a timeout of `tlc-rs` fails the check, also for a case in `known.tsv`.

`tlc-rs` accepts `-noTE`, `-noGenerateSpecTEBin`, and `-noTEBin` as TLC `1.8` reads them. No case stops at a refused `-noTE` now. 24 cases measure startup or model checking. The `6` `lazy-arg-*` cases measure the order of strict arguments (`STRICT-ARGUMENTS.md`). The `unknown-option` and `workers-zero` cases measure the usage error on purpose. No case is `equal` yet. Each `known.tsv` row names the remaining differences of its case.

Regenerate `expected/` only by hand with `tlc18-oracle --jar .refs/tla2tools-1.8.0.jar [--java <java>]`. It checks the `1.8` SHA-256 pin, runs each case two times, and refuses an unstable case.

### 5.4 Independent Beyond-TLC Verification Oracles

Wave 2 features exceed Java TLC capabilities. Each feature uses an independent verification oracle with zero Java TLC dependency.

| Wave | Feature | Test Suites | Independent Oracle Method |
| :--- | :--- | :--- | :--- |
| `2A` | `-+->` (*while-plus*) | `tla-check/src/liveness/while_plus_tests.rs`, `tla-cli/tests/wave2_while_plus.rs` | Brute-force prefix oracle over `80` random finite graphs |
| `2B` | `\cdot` and `ENABLED Next^+` | `tla-eval/src/tool/action_comp_tests.rs`, `tla-cli/tests/wave2_action_comp.rs` | Boolean relation-matrix + Warshall/Floyd oracle |
| `2C` | Sound `SYMMETRY` liveness & `OrdinalSymmetry` | `tla-check/tests/liveness_symmetry.rs`, `tla-cli/tests/wave2_symmetry_liveness.rs` | Differential oracle vs unsymmetrized model + non-abelian $S_3$ |
| `2D` | Exact discrete compaction | `tla-layout/src/compact_domain_tests.rs`, `tla-cli/tests/wave2_discrete_compaction.rs` | Metamorphic equivalence vs uncompacted interpreter + A/B benchmark |
| `2E` | Static pre-proof auditor | `tla-sema/src/audit_tests.rs`, `tla-cli/tests/wave2_static_audit.rs` | Synthetic defect corpus (`4` finding codes) + MCP round-trip |
