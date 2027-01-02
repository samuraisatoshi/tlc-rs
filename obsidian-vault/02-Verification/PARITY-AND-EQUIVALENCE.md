---
title: Operating Premises and Equivalence Guarantees
project: tlc-rs
version: v0.11.0
updated: 2026-12-30
---

# Operating Premises and Equivalence Guarantees

`tlc-rs` enforces parity against the single frozen **Java TLC `v1.8.0`** oracle (`oracle-tlc18-8650790`, `rev 8650790`).
Pass `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` with `TLCRS_ENGINE=interp` for classic `TLC 1.8.0` parity in the unified `v0.11.0` binary.
Speed optimizations do not alter verdicts, exit codes, state counts, fingerprints, or counterexamples.

## 1. Reference Oracle Pin

| Property | Value |
|---|---|
| Upstream repository | `https://github.com/tlaplus/tlaplus` |
| Release commit | `865079098ff49444e6e0b814adf9f88699db9d61` (`rev 8650790`) |
| Banner string | `TLC2 Version 2026.12.24.010009 (rev: 8650790)` |
| Local oracle path | `.refs/tla2tools-1.8.0.jar` (`4,515,162 B`) |
| Immutable mirror URL | `https://github.com/samuraisatoshi/tlc-rs/releases/download/oracle-tlc18-8650790/tla2tools-1.8.0-8650790.jar` |
| Oracle SHA-256 | `146093074e502bcb04763af8c32bb70d29f7ce7bc1a0f1107b139725385dcf89` |
| Test-model corpus pin | `tlaplus` `v1.7.4` (`5a47802b5c391f59ecdd44117981f4ff8c0656ba`) in `.refs/tlaplus-v1.7.4` |
| Benchmark corpus commit | `tlaplus/Examples` at `334c3983a2f44ac78fce89d1d20aa79ceb3e6987` (`xtask/src/domain/fetch_oracle.rs:22`) |

Run `cargo xtask fetch-oracle` to download the pinned `TLC 1.8.0` oracle jar and `cargo xtask doctor` to verify all hashes before running jar rulers.
`--with-tlc18` remains accepted as a backwards-compatible no-op.

## 2. Core Port Premises

1. **Single source of truth**: `.refs/tla2tools-1.8.0.jar` (`oracle-tlc18-8650790`) is the single pinned Java TLC reference jar.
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

### 5.1 Primary Release Rulers (`13` Rulers)

| Ruler | Mode | Measured Result | What `xtask` Verifies |
|---|---|---|---|
| `check-check` | Golden + `.refs/` (`golden/check-corpus.tsv`, `TLC 1.8.0`) | `267 / 268` (`1` `jvm-artifact`: `TLCGetNamedUndefined`) | Safety BFS state totals, depths, exit codes, and error traces |
| `eval-check` | Golden + `.refs/` (`golden/eval-corpus.tsv`, `v1.7.4` manifest) | `290 / 297` (`1` excluded; `7` intentional `1.8.0` diffs) | Bounded BFS (`1,000` states) fingerprints and successor order |
| `cli-check` | Golden + `.refs/` (`golden/cli-corpus.tsv`, `TLC 1.8.0`, `0` JVMs) | `corpus 254 / 295`, decisions `295 / 295`, directed `98 / 0`, help `10 / 10` | Full `tlc-rs` process CLI output and exit codes (`41` non-semantic `1.8.0`/SANY wording/lint/timing diffs) |
| `tlc18-check` | Binary vs `xtask/tlc18-fixtures/expected/` (`TLC 1.8.0`) | `equal 22 \| known 4 \| changed 0 \| new 0 \| stale 0` | Strict `TLC 1.8.0` fixture parity and known-ledger tracking |
| `pcal-port` | Golden (`corpus/pcal-test-model`) | `89 / 89` comparable | PlusCal parser AST parity |
| `pcal-labels` | Golden (`corpus/pcal-test-model`) | `93 / 93` | `-reportLabels` output and symbol rename reports |
| `pcal-ast-raw` | Golden (`corpus/pcal-test-model`) | `89 / 89` | `AST.toString()` byte-for-byte comparison |
| `pcal-gen` | Golden (`corpus/pcal-test-model`) | `88 / 88` | Generated TLA+ `BEGIN TRANSLATION` module byte-for-byte |
| `pcal-crc` | Golden (`corpus/pcal-examples`) | `10 / 10` | `pcal.Validator` warning windows in SANY output |
| `help-check` | Binary vs `golden/help-seals.tsv` | `413 / 413` | Sealed LLM help topics, aliases, and `--help-llm` queries |
| `liveness-check` | Live `TLC 1.8.0` jar (`-lncheck final`, `-fp 0,3,12,46`) | `104 / 104` (`0` diffs, `0` excluded) | Temporal properties, `WF`/`SF` fairness, and lasso traces |
| `limits-check` | Live `TLC 1.8.0` jar (`xtask/limit-fixtures`) | `18 / 18` (`0` diffs) | Memory, time, output, disk, invalid-option, and signal limits |
| `robust-check` | Live `TLC 1.8.0` jar (`--specs 27 --concurrent-specs 18`) | `699` cases (`671` equal, `0` diffs, `0` panics) | `29` deterministic mutation recipes plus multi-worker runs |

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

### 5.3 Primary TLC `v1.8.0` Fixture Ruler (`tlc18-check`)

TLC `1.8.0` (`oracle-tlc18-8650790`) is the single pinned primary oracle. The `tlc18-check` ruler tracks exact fixture parity against it.

| Item | Value |
|---|---|
| Cases | `xtask/tlc18-fixtures/cases.tsv` (`id`, `spec`, `cfg`, `args`), `26` cases |
| Default arguments | `-workers 1 -fp 0 -seed 1 -noTE`, unless the case tests these options |
| Expected text | `xtask/tlc18-fixtures/expected/<id>.out`: the `1.8.0` stdout, stderr, and `status exit:N` |
| Ledger | `xtask/tlc18-fixtures/known.tsv` (`4` justified rows: `2` `upstream-bug`, `1` `packaging-artifact`, `1` `jvm-artifact`) |
| Normalization | `canonical_text_tlc18` (`xtask/src/domain/tlc18.rs`): the `1.8` masks, then the section 4 normalizer |
| CI | Wired into `.github/workflows/oracle.yml` and `scripts/pre-rc-gate.sh` |

The `1.8` masks apply on this path only:

1. The version banner (`TLC2 Version 2026.12.24.010009 (rev: 8650790)`) becomes `TLC2 Version <VERSION>`.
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

Current result: `equal 22 | known 4 | changed 0 | new 0 | stale 0`.

Regenerate `expected/` only by hand with `tlc18-oracle --jar .refs/tla2tools-1.8.0.jar [--java <java>]`. It checks the `1.8.0` SHA-256 pin, runs each case two times, and refuses an unstable case.

### 5.4 Independent Beyond-TLC Verification Oracles

Beyond-TLC features (`Waves 1–3`) exceed Java TLC capabilities. Each feature uses an independent verification oracle with zero Java TLC dependency.
See [`BEYOND-TLC-SCORECARD.md`](BEYOND-TLC-SCORECARD.md) for the live head-to-head `10 / 10` scorecard against frozen `TLC 1.8.0`.

| Wave | Feature | Test Suites | Independent Oracle and Bounds |
| :--- | :--- | :--- | :--- |
| `1A` | Def-use conjunct reordering | `tla-cli/tests/ext_conjunct_reorder*.rs` | Metamorphic parity vs canonical order (`top-level conjuncts`) |
| `1B` | Fairness machine-closure linter | `tla-check/tests/ext_machine_closure_oracle.rs`, `tla-cli/tests/ext_machine_closure.rs` | Brute-force finite-graph reachability oracle |
| `1C` | `<><<A>>_v` and `P => [][A]_v` | `tla-check/tests/ext_temporal_actions_oracle.rs`, `tla-cli/tests/ext_temporal_actions.rs` | Exhaustive finite-lasso oracle (`P` level `<= 1`) |
| `2A` | `-+->` (*while-plus*) | `tla-check/src/liveness/while_plus_tests.rs`, `tla-cli/tests/wave2_while_plus.rs` | Brute-force prefix oracle over `80` random finite graphs |
| `2B` | `\cdot` and `ENABLED Next^+` | `tla-eval/src/tool/action_comp_tests.rs`, `tla-cli/tests/wave2_action_comp.rs` | Boolean relation-matrix + Warshall/Floyd oracle (`<= 100k` states) |
| `2C` | Sound `SYMMETRY` liveness & `OrdinalSymmetry` | `tla-check/tests/liveness_symmetry.rs`, `tla-cli/tests/wave2_symmetry_liveness.rs` | Differential oracle vs unsymmetrized model + non-abelian $S_3$ (`<= 2M` states) |
| `2D` | Exact discrete compaction | `tla-layout/src/compact_domain_tests.rs`, `tla-cli/tests/wave2_discrete_compaction.rs` | Metamorphic equivalence vs uncompacted interpreter + A/B benchmark |
| `2E` | Static pre-proof auditor | `tla-sema/src/audit_tests.rs`, `tla-cli/tests/wave2_static_audit.rs` | Synthetic defect corpus (`4` finding codes, `proof=no`) + MCP round-trip |
| `3A` | Temporal `\EE` refinement witnesses | `tla-check/tests/ext_temporal_exists_fuzz.rs`, `tla-cli/tests/wave3_temporal_exists_cli.rs` | `1,000`-graph brute-force fuzz, `500` CNF fuzz, `TwoPhase` → `TCommit` (`<= 512` tuples) |
| `3B` | Exact `Reals` rationals | `ext/tla-ext/tests/exact_reals_fuzz.rs`, `tla-cli/tests/ext_reals_cli.rs` | `1,500` `CoreI128Exact` vs `BigRationalAdapter` pairs, `300` chains `> i128::MAX` ($\mathbb{Q}$ only) |
| `3C` | Ontology alignment & Lean 4 export | `ontology/tla-ontology/tests/ontology_fuzz.rs`, `tla-cli/tests/ontology_cli.rs` | `300`-graph `oxttl` round-trip fuzz + `lean` exit `0` (skeletons, `proof=no`) |
| `FUZZ` | Front-end mutation fuzz | `tla-sema/tests/parser_sany_fuzz.rs` | `500` mutated TLA+ and `.cfg` inputs (`0` panics) |

### 5.5 Verified `v0.10.1` Wave 4 Campaign Summary

| Suite / Ruler | Measured Result (`v0.10.1`) | Notes |
| :--- | :--- | :--- |
| `formal/tla/*.cfg` (`tlc-rs 0.10.1`) | `54 / 54` (`17` `Ok` exit `0`, `37` `Bug` non-zero) | Dogfooded TLA+ specs for checker invariants and Wave 4 |
| `spock check --no-cache formal/spock/` | `234 / 234` (`0` failed) | Formal state-machine and concurrency models |
| `verify-beyond-tlc.py` / `beyond-tlc-scorecard.py` | `10 / 10` (`lean exit 0`) | `1A`, `1C`, `2B` ran on `flat-jit` (`0` interpreted states) |
| `examples-parity.py` (`245` `tlaplus/Examples`, `timeout=60s`, `jobs=4`) | **`0` semantic / verdict / state mismatches** | Classic (`=off`): `244/245` (`1.94x` agg / `12.02x` med, `214.25s` vs `415.01s`). Unified (zero flags): `242/245` (`1.38x` agg / `10.98x` med, `301.66s`). `APbcastFolklore` with `--tlcrs-check-machine-closure=off` finished in `18.02s` vs classic `18.46s`. |
