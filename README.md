# tlc-rs (`tla-rs`)

A high-performance Rust port and architectural redesign of the **TLC** model checker, **SANY** semantic analyzer, and **PlusCal** translator derived from [**TLA+ Tools 2.19** (`v1.7.4`, commit `5a47802`)](https://github.com/tlaplus/tlaplus), originally created by **Leslie Lamport**, **Yuan Yu**, and the TLA+ Tools team.

`tlc-rs` guarantees **byte-for-byte result parity** with the pinned `tla2tools.jar` oracle while outperforming the Java implementation in both **single-core (`1,24×` faster)** and **multi-core (`1,87×` faster wall-clock, `1,19×` less total CPU time, `98,8%` 8-core cycle efficiency)** execution, and starting **`10,8×` faster** on interactive debugging specs.

---

## Why This Project Exists: A Real-World Benchmark for Deterministic AI Software Engineering (`Agent-C` + `ACVC`)

This repository was created specifically as a **benchmark to prove the viability of [`MCP Agent-C` (`samuraisatoshi/agent-c`)](https://github.com/samuraisatoshi/agent-c)** and [**`ACVC` (`samuraisatoshi/acvc`)**](https://github.com/samuraisatoshi/acvc) — both authored by [`@samuraisatoshi`](https://github.com/samuraisatoshi).

Porting a 25-year-old industrial formal verification engine (lexer, indentation-sensitive parser, semantic analyzer, PlusCal translator, 64-bit Rabin fingerprinting, BFS/DFID state-space explorer, and tableau/SCC temporal liveness checker) with **zero silent behavioral divergence** is a task where unconstrained LLM coding fails: agents hallucinate semantics, lose context across sessions, accept plausible-sounding code reviews that contradict the runtime, and introduce regressions while optimizing.

In `tlc-rs`, LLM models were governed end to end by **deterministic software engineering methods**:

1. **Deterministic Agent Control & Contract-First Governance ([`samuraisatoshi/agent-c`](https://github.com/samuraisatoshi/agent-c))**:
   - Work is decomposed into a strict hierarchy (**Epic $\to$ Sprint $\to$ Card $\to$ Cardtask**) with explicit scope boundaries and testable acceptance criteria before a single line of code is written.
   - Code navigation follows a mandatory static/semantic **domain map** (`domainmap.query`, `rag.search`, `impact`) before touching files, preventing duplicate abstractions and blind grep loops.
   - Persistent **sprint context sessions** record structured root-cause notes (`Problem / Cause / Effect / Solution / Result` citing `file:line` and before/after measurements) so subsequent agent sessions inherit verified engineering memory instead of chat transcripts.
2. **Executable Oracle Gates Instead of Subjective Review (`cargo xtask` vs. `tla2tools.jar`)**:
   - The pinned `.refs/tla2tools.jar` (`v1.7.4`, SHA-256 `936a2620...`) is the **only oracle**.
   - **Prediction-First Adversarial Falsification**: External reviewer models are treated as falsification generators, never as authorities. During liveness verification, two rounds of conventional LLM "code review" produced **16 findings of which 15 were false positives** (misidentifying which Java overload or graph class ran at runtime). Under the deterministic rule adopted here, **any claim without an executed command and pasted output is discarded without triage**.
3. **Content-Addressed Hypothesis & Variant Control ([`samuraisatoshi/acvc`](https://github.com/samuraisatoshi/acvc))**:
   - Every architectural and performance experiment is tracked as a BLAKE3 content-addressed variant (`seed`, `record`) with explicit premises, scored against hardware counters (`score`), falsified with recorded reasons when a premise fails (`reject`), and selected via a multi-metric **Pareto frontier** (`frontier`).

### Software Engineering Approach Comparison

| Engineering Dimension | Unconstrained / Ad-Hoc LLM Coding | Deterministic Engineering (`Agent-C` + `ACVC` in `tlc-rs`) | Measured Impact in `tlc-rs` |
|---|---|---|---|
| **Task & Scope Control** | Free-form chat prompts; scope drift; unrequested refactors across files. | [**MCP Agent-C**](https://github.com/samuraisatoshi/agent-c) enforces `Epic -> Sprint -> Card -> Cardtask` contracts and testable acceptance criteria before editing. | `129` cards delivered from parser to multi-core engine with zero orphan branches. |
| **Codebase Discovery** | Blind `grep` and repeated file reads; duplicate helpers invented per session. | Mandatory domain-map lookup (`symbol -> file:line`) and index verification at every release tag. | Zero duplicate subsystems across `11` workspace crates. |
| **Correctness Oracle** | Agent writes shallow unit tests that mirror its own assumptions. | **12 automated `xtask` rulers** comparing ASTs, evaluations, state graphs, CLI flags, and counterexamples byte-for-byte against `tla2tools.jar`. | `267/267` safety, `297/297` eval, `295/295` CLI, `27/27` liveness, `699` robustness cases (`0` diffs, `0` panics). |
| **Code Review & QA** | "Second-opinion" LLM prose review treated as a merge gate (high false-positive rate). | **Prediction-first falsification**: reviewer must provide `command + expected output if true/false`; unexecuted prose is discarded. | Eliminated `15/16` false-positive review findings in liveness; caught 2 real edge cases via `check-check`. |
| **Performance Optimization** | Trial-and-error edits committed directly to Git; dead ends lost or left in history. | [**ACVC**](https://github.com/samuraisatoshi/acvc) records a Merkle tree per hypothesis, appends hardware counter trials (`inst`, `cycles`, `CPU`, `wall`, `RSS`), and keeps only the Pareto frontier. | `13` variants tested in `cpu-scaling`; rejected dead ends (`H2`, mimalloc, value arena) preserved with numbers; **`-65%` wall / `-74%` 8W cycles**. |
| **Cross-Session Memory** | Context window truncation; next session repeats the same failed ideas. | Persistent `Agent-C` checkpoints + `ACVC` `context`/`why`/`recall` graph + vault scope docs (`obsidian-vault/`). | Zero repeated dead-end experiments across multi-day sessions. |

---

## Architecture, Premises, and Equivalence Guarantees

Full documentation of the port design and verification lives in the repository vault:

- **Operating premises, port premises, architectural differences from Java TLC, and equivalence guarantees**:
  [`obsidian-vault/00-Governanca/PREMISSAS-E-EQUIVALENCIA.md`](obsidian-vault/00-Governanca/PREMISSAS-E-EQUIVALENCIA.md)
- **Engineering contract and governance rules**:
  [`obsidian-vault/00-Governanca/DNA-TLA-RS.md`](obsidian-vault/00-Governanca/DNA-TLA-RS.md)
- **Declared oracle limits and measured exclusions**:
  [`obsidian-vault/00-Governanca/LIMITES-DECLARADOS.md`](obsidian-vault/00-Governanca/LIMITES-DECLARADOS.md)
- **CPU scaling and zero-allocation hot-path campaign (`cpu-scaling`, tracked with [ACVC](https://github.com/samuraisatoshi/acvc))**:
  [`obsidian-vault/12-Scope-Docs/ACVC-CPU-SCALING.md`](obsidian-vault/12-Scope-Docs/ACVC-CPU-SCALING.md)
- **Performance census (34 techniques measured with verdicts)**:
  [`obsidian-vault/12-Scope-Docs/CENSO-DESEMPENHO.md`](obsidian-vault/12-Scope-Docs/CENSO-DESEMPENHO.md)
- **Project state dashboard and procedures**:
  [`obsidian-vault/09-Dashboards/Estado-do-Projeto.md`](obsidian-vault/09-Dashboards/Estado-do-Projeto.md)

### Summary of Premises and Architectural Differences from Java TLC

| Dimension | Java TLC (`v1.7.4` / `tla2tools.jar`) | `tlc-rs` (`v0.4.0`) | Reference |
|---|---|---|---|
| **Port premise** | Reference implementation in Java (`5a47802`). | `.refs/tla2tools.jar` is the sole oracle; zero silent fallbacks; unsupported option combinations exit with code `2`; evaluation errors map to `EC` codes, never `panic!`. | [`DNA-TLA-RS.md`](obsidian-vault/00-Governanca/DNA-TLA-RS.md) |
| **Runtime & Startup** | JVM JIT warmup + classloading (`0,702 s` on `DieHard`). | Native AOT binary (`0,065 s` on `DieHard` — **`10,8×` faster** interactive loop). | [`PREMISSAS-E-EQUIVALENCIA.md`](obsidian-vault/00-Governanca/PREMISSAS-E-EQUIVALENCIA.md) |
| **Value Representation** | Heap-allocated polymorphic Java objects (`Value` hierarchy) with object headers and GC references. | **`16-byte` register-sized `enum Value`** (`Option<Value>` is also `16 B` via niche); `Bool`, `Int`, `Str(Tok)`, `Interval`, and `ModelValue` (`8 B` `Copy`) live inline on the stack with zero heap allocation. | [`PREMISSAS-E-EQUIVALENCIA.md`](obsidian-vault/00-Governanca/PREMISSAS-E-EQUIVALENCIA.md) |
| **Hot-Path Evaluator** | Heap-allocated `ActionItemList` nodes on every `/\` and `UNCHANGED`; `ContextEnumerator` allocations on `\A`/`\E`; `ValueExcept` allocations on `EXCEPT`. | Stack `NextActs<'a>` (`Copy`, `32 B`), direct 1/2-var quantifier loops, borrowed `eval_borrowed` + `FcnRcd::select_ref`, pre-resolved `NodeInfo` opcodes/slots, and zero-allocation 1/2-level `EXCEPT`. | [`ACVC-CPU-SCALING.md`](obsidian-vault/12-Scope-Docs/ACVC-CPU-SCALING.md) |
| **Fingerprinting (`Fp64`)** | Two-pass UTF-16 char iteration for strings and record field names; temporary value array per state. | 8-byte single-step ASCII string fingerprinting (`Fp64::extend_ascii_str` packing `STRINGVALUE` + length + 3 chars) and zero-allocation `StateMut::fingerprint_plain`. | [`ACVC-CPU-SCALING.md`](obsidian-vault/12-Scope-Docs/ACVC-CPU-SCALING.md) |
| **Multi-Core Scaling** | Shared `FPSet` and state queues managed under JVM locks/GC. | Per-worker unshared `ToolInner` & `Action.con`, `StateMut::unshared_copy` on work-stealing, `64` lock-free `AtomicU64` range-partitioned (`fp >> 58`) fingerprint shards, and `128 B`-aligned per-worker queues with adaptive 32-state batch trace commits (**`98,8%` 8-core cycle efficiency**). | [`ACVC-CPU-SCALING.md`](obsidian-vault/12-Scope-Docs/ACVC-CPU-SCALING.md) |
| **Result Equivalence** | Baseline oracle. | Identical `Fp64` irreducible polynomials and global `UniqueString` (`Tok`) numbering, main-thread deterministic fault replay (`fault::replay`), normalized MD5 gate on `-workers 1`, `tests/pool.rs` across `1..8` workers, and 12 automated `xtask` parity rulers. | [`PREMISSAS-E-EQUIVALENCIA.md`](obsidian-vault/00-Governanca/PREMISSAS-E-EQUIVALENCIA.md) |

---

## Hypothesis-Driven Optimization with ACVC (`samuraisatoshi/acvc`)

Every architectural and performance decision in `tlc-rs` was recorded, measured, and selected as a content-addressed hypothesis graph using [**ACVC** (`https://github.com/samuraisatoshi/acvc`)](https://github.com/samuraisatoshi/acvc).
Instead of losing failed experiments in chat logs or polluting Git with dead-end commits, ACVC stores a BLAKE3 Merkle tree per variant (`seed`, `record`), appends hardware counter trials (`score`), preserves rejected premises with their falsifying measurements (`reject`), and computes the Pareto frontier (`frontier`).

In the `cpu-scaling` campaign ([`obsidian-vault/12-Scope-Docs/ACVC-CPU-SCALING.md`](obsidian-vault/12-Scope-Docs/ACVC-CPU-SCALING.md)), four metrics (all `lower`) governed every step on `MCLamportMutex` (`724,274` distinct states, `2,729,079` generated): `inst_b` (instructions retired), `cycles_8w_b` (8-worker CPU cycles), `cpu_8w_s` (8-worker total CPU seconds), and `wall_8w_s` (8-worker wall-clock seconds).

| Stage | Status in ACVC | 1W Inst (`B`) | 1W Cycles (`B`) | 8W Cycles (`B`) | 8W CPU (`s`) | 8W Wall (`s`) | Architectural Premise Tested |
|---|---|---:|---:|---:|---:|---:|---|
| **Seed (`v0.3.0`)** | `superseded` | `276,57` | `69,31` | `148,07` | `45,84` | `5,88` | Baseline (`2,3×` more CPU than Java; `+114%` multi-core cycle inflation) |
| **H1** | `superseded` | `262,34` | `64,74` | `141,66` | `44,21` | `5,72` | Borrow `Tuple.elems` in `Sequences`, in-place domain comparisons (`SetEnum::with_elem`) |
| **H2** | **`rejected`** | `261,96` | `64,70` | `140,48` | `44,62` | `5,80` | Unconditional 32-state delayed `enqueue_all` starved worker threads (`+0,27 s` median wall, `+8 MB` RSS) |
| **H3** | `superseded` | `216,67` | `51,04` | `97,49` | `30,80` | `4,10` | Stack 1/2-var quantifier loops (`for_each_range_value`), borrowed `lookup_ref`, `FastOp::DotDot`, reuse `s1` |
| **H4** | `superseded` | `183,11` | `40,66` | `87,39` | `26,99` | `3,52` | Stack `NextActs` (`Copy`, `32 B`), `eval_borrowed` + `FcnRcd::select_ref`, `enqueue_and_finish` |
| **H5** | `superseded` | `184,20` | `40,24` | `66,37` | `27,63` | `3,59` | Inline `8-byte` `Copy` `ModelValue`, per-worker `ToolInner::worker_copy`, bounded `SharedList` refcount splitting |
| **H6** | `superseded` | `172,31` | `38,51` | `66,38` | `27,64` | `3,60` | 8-byte ASCII fingerprint step (`extend_ascii_str`), pre-resolved `NodeInfo` slots/opcodes, 1/2-level `EXCEPT` |
| **H7** | `superseded` | `172,31` | `38,51` | `65,73` | `27,38` | `3,47` | Lock-free `AtomicU64` range-partitioned (`fp >> 58`) fingerprint shards (`64` shards) + parallel worker sort |
| **H8** | `superseded` | `172,06` | `38,51` | `54,25` | `22,59` | `2,86` | `128 B`-aligned per-worker queues (`WorkerQueue`) with level-ordered work stealing + adaptive batch `trace` commit |
| **H9 (`v0.4.0`)** | **`on_frontier`** | **`171,62`** | **`38,51`** | **`38,96`** | **`16,22`** | **`2,05`** | Unshare `StateMut` on work-stealing + unshare `Action.con` per worker + borrow `&action.con` + batch counters (**`98,8%` 8-core cycle efficiency**) |

---

## Measured Performance (`tlc-rs v0.4.0` vs. Java `tla2tools.jar v1.7.4`)

Measured on 2026-12-04 on an Apple M2 Max (8 performance cores and 4 efficiency cores):

| Axis | `tlc-rs` (`v0.3.0` Seed) | `tlc-rs` (`v0.4.0` / `H9`) | Java `tla2tools.jar` (`v1.7.4`) | `tlc-rs v0.4.0` vs. Java / Seed |
|---|---:|---:|---:|---|
| **Wall, `MCLamportMutex` (1 worker)** | `20,77 s` | **`12,14 s`** | `~15,0 s` | **`1,24× faster than jar` (`-41,6%` vs `v0.3.0`)** |
| **Wall, `MCLamportMutex` (multi-worker)** | `5,88 s` (8W) | **`2,05 s`** (8W) | `3,84 s` (12W) | **`1,87× faster than jar` (`-65,1%` vs `v0.3.0`)** |
| **CPU per run, `MCLamportMutex` (8 workers)** | `45,84 s` | **`16,22 s`** (`0,04 s` sys) | `19,37 s` (4W) | **`1,19× less CPU than jar` (`-64,6%` vs `v0.3.0`)** |
| **CPU cycles, `MCLamportMutex` (8 workers)** | `148,07 B` | **`38,96 B`** (`38,51 B` at 1W) | — | **`-73,7%` cycles · `98,8%` 8-core cycle efficiency** |
| **Instructions retired, `MCLamportMutex`** | `277,07 B` | **`171,62 B`** (`IPC 4,41`) | — | **`-38,1%` (`-105,5 B` instructions)** |
| **Wall, `DieHard` (252 states, interactive)** | `0,065 s` | **`0,065 s`** | `0,702 s` | **`10,8× faster than jar` (zero JVM startup)** |
| **Peak RSS, `MCLamportMutex`** | `134 MB` | **`129 MB`** | `167 MB` (`-Xmx48m`) | **`1,29× less memory than jar`** |

### Parallel Scaling (`-workers N`)

`-workers N` with `N > 1` runs the breadth-first search across `N` worker threads (capped at `MAX_USEFUL_THREADS = 8`). The default is 1 worker.

| Workers | Wall on `MCLamportMutex` | Total CPU on `MCLamportMutex` | Cycles (`B`) | Speedup vs. 1 Worker |
|---|---:|---:|---:|---|
| 1 | `12,14 s` | `12,14 s` | `38,51 B` | `1,00×` |
| **8** | **`2,05 s`** | **`16,22 s`** | **`38,96 B`** | **`5,92× faster wall` (`98,8%` cycle efficiency)** |

The output of `-workers 1` is byte-identical to the sequential build (`md5 a5873b981361887050cf2b804d6c18a3`).

---

## Parity Status, Measured on 2026-12-04 at `v0.4.0` (`CD-TLARS-129`)

Each number is the output of a versioned command. The denominator and the reason of each exclusion are in `golden/`.

| Ruler | Result | What it compares |
|---|---|---|
| `check-check` | **267 / 267** | safety search against the jar |
| `eval-check` | **297 / 297**, 1 excluded | evaluator, operator by operator |
| `cli-check` | **295 / 295**, decisions **294 / 294**, directed **87 / 0** | command line and output |
| `liveness-check` | **27 / 27**, 1 excluded | temporal properties and fairness |
| `help-check` | **242 / 242** | help text, request by request |
| `limits-check` | **18** scenarios, **0** differences | memory, disk, deadline and signal limits |
| `robust-check` | **699** cases, **671** equal, **0** different, 0 panics | malformed input, 29 recipes, 18 concurrent cases |
| `pcal-port` | **89 / 89** comparable | `pcal.trans` AST |
| `pcal-labels` | **93 / 93** | label report and rename |
| `pcal-ast-raw` | **89 / 89** | `AST.toString`, byte for byte |
| `pcal-gen` | **88 / 88** | TLA+ module written by `pcal.trans` |
| `pcal-crc` | **10 / 10** | CRC warnings of the SANY validator |

The `CodePlexBug08` spec group is not in the manifests. The corpus is filtered before the rulers run, by naming decision of the owner. No exclusion is silent: the filter is `SKIPPED_GROUPS` in `xtask/src/domain/spec_case.rs`, and the manifests show what remains.

The rulers cover the whole chain: lexer, parser, semantic analysis, evaluator, breadth-first search, liveness and fairness, the full command line, and the complete PlusCal cycle (read, validate labels and rename, translate, check the CRC).

## What the Binary Refuses

The port refuses no TLC 2.19 option. The 17 that were missing have a directed case and pass (`cli-check` 87 / 0).

The binary refuses, in writing and with exit code 2, the forms and combinations that it does not reproduce:

- `-simulate file=` (one file per trace), and `-simulate` with a temporal property;
- `-dfid` combined with `-dump`, `-checkpoint`, `-recover`, `-coverage`, `-continue` or `-tool`.

A refusal never falls back in silence.

## Declared Limits

These are cases where the jar gives no oracle, or the platform blocks the port. Each one has a command and a number in [`obsidian-vault/00-Governanca/LIMITES-DECLARADOS.md`](obsidian-vault/00-Governanca/LIMITES-DECLARADOS.md).

- `UserModuleOverride`: the override of an operator by a Java class needs a JVM. One declared exclusion in `eval-check`.
- `EWD840/MC` in liveness, and `checkpoint/InfiniteStateSpace`: the jar does not finish in the deadline.
- `EWD840/MC06`: the jar changes its own verdict with the speed of the machine.
- `-generateSpecTE` with an error: the jar identifier uses `currentTimeMillis`, so the jar does not reproduce its own file.
- `-debug` with an error: the id is the worker thread. Binary checkpoint: Java format. `-dfid` with branching: the order is drawn.

---

## Build, Test, and Format

Run these four commands before any push. They are the same commands the CI runs.

```sh
cargo build --release
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

The binary lands in `target/release/tlc-rs`.

## Rulers

### Rulers that need no jar

These compare against versioned goldens.

```sh
cargo run --release -q -p xtask -- check-check
cargo run --release -q -p xtask -- eval-check
cargo run --release -q -p xtask -- pcal-port
cargo run --release -q -p xtask -- pcal-labels
cargo run --release -q -p xtask -- pcal-ast-raw
cargo run --release -q -p xtask -- pcal-gen
cargo run --release -q -p xtask -- pcal-crc --corpus corpus/pcal-examples
```

### Rulers that need Java and the pinned jar

Run `cargo xtask doctor` first. It names what is missing and the command that fixes it.
Run `cargo xtask fetch-oracle` to download the jar and the corpus. Both are checked by SHA-256.

```sh
cargo run --release -q -p xtask -- cli-check --binary target/release/tlc-rs --work <new folder>
cargo run --release -q -p xtask -- liveness-check --jar <tla2tools.jar> --binary target/release/tlc-rs --work <new folder>
cargo run --release -q -p xtask -- help-check --binary target/release/tlc-rs --work <new folder>
cargo run --release -q -p xtask -- robust-check --jar <tla2tools.jar> --binary target/release/tlc-rs --work <new folder>
cargo run --release -q -p xtask -- limits-check --jar <tla2tools.jar> --binary target/release/tlc-rs
cargo run --release -q -p xtask -- bench-check --jar <tla2tools.jar> --binary target/release/tlc-rs --timeout-secs 600 --work <new folder>
```

`robust-check` accepts `--specs N` and `--concurrent-specs M`. The default gives 303 cases. The wide run gives 699 cases:

```sh
cargo run --release -q -p xtask -- robust-check --jar <tla2tools.jar> --binary target/release/tlc-rs \
  --specs 27 --concurrent-specs 18 --work <new folder>
```

## Use

```sh
target/release/tlc-rs -config MySpec.cfg MySpec.tla
target/release/tlc-rs -workers 8 -config MySpec.cfg MySpec.tla
```

The command line is the command line of TLC: the same options and the same messages.
Documented `--tlcrs-*` options add memory, priority, history and limits.
`--help-llm <words>` prints the help written for LLM agents. `-h` and `<option> -h` work as in the jar.

## Structure

| Crate | Role |
|---|---|
| `tla-intern` | interned names, one table per process |
| `tla-msg` | message catalogue, exit codes, limits |
| `tla-syntax` | lexer and parser |
| `tla-sema` | semantic analysis |
| `tla-value` | TLC values, fingerprints, ordering |
| `tla-eval` | evaluator |
| `tla-check` | checker, liveness, DFID, store |
| `tla-pcal` | PlusCal: parser, labels, rename, translation, CRC |
| `tla-cli` | the `tlc-rs` program |
| `tla-seal` | SHA-256 seals of the help text |
| `xtask` | oracle, rulers and generators |

`golden/` holds the versioned manifest of every ruler, with its floor and the reason of each exclusion. `obsidian-vault/` holds the contract, the decisions, one scope note per card, the declared limits and the lessons.

## Platforms

Only measured platforms are listed, each with its machine.

| Platform | `rustc` | What ran |
|---|---|---|
| macOS 26.6.2 aarch64, 12 cores | 1.97.1 (Homebrew) | `cargo test --workspace`, `clippy -D warnings`, `cargo fmt --all --check`, and every ruler against the jar |
| Linux aarch64, Debian 12 container, kernel 7.1.8, 6 vCPU | 1.97.1 | `cargo build --release --workspace`, `cargo test --workspace` (1147 tests, 0 failed), `clippy -D warnings`, `fmt --all --check`, the five PlusCal rulers, and `limits-check` with the pinned jar on Java 17 |

Raspberry Pi 8 GB: **not measured**. This project does not promise what it did not measure.

Outside macOS, the disk-full scenario of `limits-check` stops with a printed reason: the volume comes from `hdiutil`, which exists only on macOS. With `--volume` pointing at a small volume, the scenario runs on any system.

---

## Repository Policy (Public Read & Fork Only)

This repository is published as a **public benchmark artifact** of the [**MCP Agent-C**](https://github.com/samuraisatoshi/agent-c) and [**ACVC**](https://github.com/samuraisatoshi/acvc) engineering methodology:

- **Unrestricted Use & Forking**: Anyone is free to read, clone, fork, use, and build derivative works from this repository under the terms of the open-source license below.
- **No Third-Party Direct Modifications**: To preserve the integrity of the benchmark history, direct pushes, issues, and pull requests from third parties are disabled/closed on this upstream repository. If you wish to customize or extend `tlc-rs`, please create a **fork** and retain the required attributions.

---

## License and Attribution

This project is open-source software released under the **MIT License** — see [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE) for the full text and file-by-file provenance.

- **Rust Implementation & Architectural Redesign (`tlc-rs` / `tla-rs`)**:
  Copyright (c) 2026 **Julio Cesar ([`@samuraisatoshi`](https://github.com/samuraisatoshi))** — [`https://github.com/samuraisatoshi/tlc-rs`](https://github.com/samuraisatoshi/tlc-rs)
  Engineered with [**MCP Agent-C**](https://github.com/samuraisatoshi/agent-c) and [**ACVC**](https://github.com/samuraisatoshi/acvc).
- **Original TLA+ Tools (`tla2tools.jar`, SANY, PlusCal, TLC — `v1.7.4`, commit `5a47802`)**:
  [`https://github.com/tlaplus/tlaplus`](https://github.com/tlaplus/tlaplus) (MIT License)
  - Copyright (c) 2003 **Compaq Corporation**. All rights reserved.
  - Portions Copyright (c) 2003, 2017 **Microsoft Corporation**. All rights reserved.
  - Copyright (c) 2019 **Microsoft Research**. All rights reserved.
  - Created and authored by **Leslie Lamport** (creator of TLA+ and PlusCal), **Yuan Yu** (original author of TLC), **Markus Alexander Kuppe**, and the **TLA+ Tools contributors**.

Unrestricted use, copying, modification, distribution, and derivative works are permitted under the MIT License, **provided that any copy, fork, redistribution, or derivative work retains explicit attribution and copyright notices for both**:
1. This project and its author (**Julio Cesar / `@samuraisatoshi`**, [`samuraisatoshi/tlc-rs`](https://github.com/samuraisatoshi/tlc-rs)); and
2. The original **TLA+ Tools** ([`tlaplus/tlaplus`](https://github.com/tlaplus/tlaplus)), **Leslie Lamport**, **Yuan Yu**, **Compaq Corporation**, and **Microsoft Corporation / Microsoft Research**.

The pinned `tla2tools.jar` is used strictly as an external verification oracle and is not redistributed in this repository.
