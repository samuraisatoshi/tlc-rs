# tla-rs

A Rust port of the **TLC** model checker (TLA+ Tools 2.19, v1.7.4, commit `5a47802`).
The port gives **byte-for-byte parity** with the pinned jar and beats the jar in both single-core and multi-core execution.
The project is independent of the ASB (decision D26). Parity is the primary acceptance criterion.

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
- **Project state dashboard and procedures**:
  [`obsidian-vault/09-Dashboards/Estado-do-Projeto.md`](obsidian-vault/09-Dashboards/Estado-do-Projeto.md)

### Summary of Premises and Differences from Java TLC

| Dimension | Premise / Design in `tlc-rs` | Reference |
|---|---|---|
| **Port premise** | `.refs/tla2tools.jar` (`v1.7.4`) is the sole oracle; zero silent fallbacks; unsupported option combinations exit with code `2`; evaluation errors map to `EC` codes, never `panic!`. | [`DNA-TLA-RS.md`](obsidian-vault/00-Governanca/DNA-TLA-RS.md) |
| **Operating pipeline** | SANY lexer/parser/sema (`Nid` arena) -> constant pre-evaluation and frozen `Resolved` (`NodeInfo`) table -> `16-byte` `Value` evaluator -> `64-bit` Rabin `Fp64` fingerprint -> BFS / DFID / Liveness. | [`PREMISSAS-E-EQUIVALENCIA.md`](obsidian-vault/00-Governanca/PREMISSAS-E-EQUIVALENCIA.md) |
| **Differences from Java** | 1. Native AOT binary (`10.8x` faster startup on small specs).<br>2. `16-byte` `Value` with inline `8-byte` `Copy` `ModelValue` and `Interval`.<br>3. Stack `NextActs` (`Copy`, `32 B`), direct 1/2-var quantifier loops, borrowed `eval_borrowed`, and zero-allocation 1/2-level `EXCEPT`.<br>4. 8-byte ASCII string fingerprint step (`extend_ascii_str`) and in-place state fingerprinting.<br>5. Per-worker unshared `ToolInner::worker_copy`, bounded `SharedList` refcount splitting, lock-free `AtomicU64` fingerprint shards, and work-stealing queues. | [`ACVC-CPU-SCALING.md`](obsidian-vault/12-Scope-Docs/ACVC-CPU-SCALING.md) |
| **Result equivalence** | Identical `Fp64` irreducible polynomials and global `UniqueString` (`Tok`) numbering, main-thread deterministic fault replay (`fault::replay`), normalized MD5 gate on `-workers 1`, `tests/pool.rs` across `1..8` workers, and 12 automated `xtask` parity rulers. | [`PREMISSAS-E-EQUIVALENCIA.md`](obsidian-vault/00-Governanca/PREMISSAS-E-EQUIVALENCIA.md) |

## Status, measured on 2026-12-04 at `v0.4.0` (`CD-TLARS-129`)

Each number is the output of a versioned command.
The denominator and the reason of each exclusion are in `golden/`.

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

The `CodePlexBug08` spec group is not in the manifests. The corpus is filtered before the rulers run,
by naming decision of the owner. No exclusion is silent: the filter is `SKIPPED_GROUPS` in
`xtask/src/domain/spec_case.rs`, and the manifests show what remains.

The rulers cover the whole chain: lexer, parser, semantic analysis, evaluator, breadth-first search,
liveness and fairness, the full command line, and the complete PlusCal cycle (read, validate labels
and rename, translate, check the CRC).

## What the binary refuses

The port refuses no TLC 2.19 option. The 17 that were missing have a directed case and pass
(`cli-check` 87 / 0).

The binary still refuses, in writing and with exit code 2, the forms and combinations that it does not
reproduce:

- `-simulate file=` (one file per trace), and `-simulate` with a temporal property;
- `-dfid` combined with `-dump`, `-checkpoint`, `-recover`, `-coverage`, `-continue` or `-tool`.

A refusal never falls back in silence.

## Declared limits

These are cases where the jar gives no oracle, or the platform blocks the port.
Each one has a command and a number in
[`obsidian-vault/00-Governanca/LIMITES-DECLARADOS.md`](obsidian-vault/00-Governanca/LIMITES-DECLARADOS.md).

- `UserModuleOverride`: the override of an operator by a Java class needs a JVM. One declared
  exclusion in `eval-check`.
- `EWD840/MC` in liveness, and `checkpoint/InfiniteStateSpace`: the jar does not finish in the
  deadline.
- `EWD840/MC06`: the jar changes its own verdict with the speed of the machine.
- `-generateSpecTE` with an error: the jar identifier uses `currentTimeMillis`, so the jar does not
  reproduce its own file.
- `-debug` with an error: the id is the worker thread. Binary checkpoint: Java format. `-dfid` with
  branching: the order is drawn.

## Build, test and format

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

`robust-check` accepts `--specs N` and `--concurrent-specs M`. The default gives 303 cases. The wide
run gives 699 cases:

```sh
cargo run --release -q -p xtask -- robust-check --jar <tla2tools.jar> --binary target/release/tlc-rs \
  --specs 27 --concurrent-specs 18 --work <new folder>
```

## Use

```sh
target/release/tlc-rs -config MySpec.cfg MySpec.tla
```

The command line is the command line of TLC: the same options and the same messages.
Documented `--tlcrs-*` options add memory, priority, history and limits.
`--help-llm <words>` prints the help written for LLM agents. `-h` and `<option> -h` work as in the jar.

## Parallel search

`-workers N` with N above one runs the search on N threads. The default stays one thread.

| Workers | Wall on `MCLamportMutex` | CPU on `MCLamportMutex` | Against 1 worker |
|---|---:|---:|---|
| 1 | 12,14 s | 12,14 s | — |
| **8** | **2,05 s** | **16,22 s** | **5,92× faster** |

The pool starts at most eight workers (`MAX_USEFUL_THREADS = 8`), the number of performance cores.
The output of `-workers 1` is byte-identical to the sequential build (`md5 a5873b981361887050cf2b804d6c18a3`).
The rulers, the checkpoints and the liveness runs use one thread.

## Measured performance

Measured on 2026-12-04 on an Apple M2 Max: 8 performance cores and 4 efficiency cores.

| Axis | Port (`CD-TLARS-129` / `H9`) | Jar (`v1.7.4`) | Ratio |
|---|---|---|---|
| Wall, `MCLamportMutex` (1 worker) | **12,14 s** | ~15,0 s | **1,24× faster** |
| Wall, `MCLamportMutex` (multi-worker) | **2,05 s** (8 workers) | 3,84 s (12 workers) | **1,87× faster** |
| CPU per run, `MCLamportMutex` (8 workers) | **16,22 s** (`38,96B` cycles) | 19,37 s (4 workers) | **1,19× less CPU than jar** (`-65%` vs `v0.3.0`) |
| Wall, `DieHard` (252 states) | **0,065 s** | 0,702 s | **10,8× faster** |
| Peak RSS, `MCLamportMutex` | **129 MB** | 167 MB (`-Xmx48m`) | **1,29× less** |

The small-model number matches daily interactive debugging; the graph-load numbers reflect the ACVC `cpu-scaling` optimizations documented in
[`obsidian-vault/12-Scope-Docs/ACVC-CPU-SCALING.md`](obsidian-vault/12-Scope-Docs/ACVC-CPU-SCALING.md) and
[`obsidian-vault/12-Scope-Docs/CENSO-DESEMPENHO.md`](obsidian-vault/12-Scope-Docs/CENSO-DESEMPENHO.md).

## Hypothesis-Driven Optimization with ACVC

Every architectural and performance decision in `tlc-rs` is recorded, measured, and selected as a content-addressed hypothesis graph using [**ACVC** (`samuraisatoshi/acvc`)](https://github.com/samuraisatoshi/acvc).
Instead of losing failed experiments in chat history or polluting Git with dead-end commits, ACVC stores a Merkle tree per variant (`seed`, `record`), appends hardware counter trials (`score`), preserves rejected premises with their falsifying measurements (`reject`), and computes the Pareto frontier (`frontier`).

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

Repository and documentation for ACVC: [**https://github.com/samuraisatoshi/acvc**](https://github.com/samuraisatoshi/acvc).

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

`golden/` holds the versioned manifest of every ruler, with its floor and the reason of each
exclusion. `obsidian-vault/` holds the contract, the decisions, one scope note per card, the declared
limits and the lessons.

## Platforms

Only measured platforms are listed, each with its machine.

| Platform | `rustc` | What ran |
|---|---|---|
| macOS 26.6.2 aarch64, 12 cores | 1.97.1 (Homebrew) | `cargo test --workspace`, `clippy -D warnings`, `cargo fmt --all --check`, and every ruler against the jar |
| Linux aarch64, Debian 12 container, kernel 7.1.8, 6 vCPU | 1.97.1 | `cargo build --release --workspace`, `cargo test --workspace` (1147 tests, 0 failed), `clippy -D warnings`, `fmt --all --check`, the five PlusCal rulers, and `limits-check` with the pinned jar on Java 17 |

Raspberry Pi 8 GB: **not measured**. This project does not promise what it did not measure.

Outside macOS, the disk-full scenario of `limits-check` stops with a printed reason: the volume comes
from `hdiutil`, which exists only on macOS. With `--volume` pointing at a small volume, the scenario
runs on any system.

## License

A derived work of TLA+ Tools (MIT) plus new code. See `LICENSE` and `NOTICE`.
The pinned jar is an oracle only. This repository does not redistribute it.
