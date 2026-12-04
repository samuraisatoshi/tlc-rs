# tla-rs

A Rust port of the **TLC** model checker (TLA+ Tools 2.19, v1.7.4, commit `5a47802`).
The port gives **byte-for-byte parity** with the pinned jar.
The project is independent of the ASB (decision D26). Parity is the acceptance criterion, not speed.

## Status, measured on 2026-12-03 at `v0.2.2`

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

| Workers | Wall on `MCLamportMutex` | Against the port on one thread |
|---|---|---|
| 1 | 20,47 s | — |
| 4 | 6,72 s | 3,05× faster |
| **8** | **5,74 s** | **3,57× faster** |
| 12 | 5,75 s | 3,56× faster, 27% more CPU |

The pool starts at most eight workers (`MAX_USEFUL_THREADS = 8`), the number of performance cores.
Twelve lowers the wall by nothing and costs a quarter more CPU. The constant is a measurement, and
the table above is the measurement.

The output of `-workers 1` is byte-identical to the sequential build. The rulers, the checkpoints and
the liveness runs use one thread.

The pool does **not** beat the jar. The jar takes 3,84 s at 12 workers on the same spec.
The port gains over itself, not over the jar.

## Measured performance

Measured on 2026-12-03 on an Apple M2 Max: 8 performance cores and 4 efficiency cores.

| Axis | Port | Jar | Ratio |
|---|---|---|---|
| CPU per run, `MCLamportMutex` | 20,35 s one thread | 19,37 s four workers | 1,05 |
| Wall, `MCLamportMutex` | 5,74 s eight threads | 3,84 s twelve workers | 1,49× slower |
| Wall, `DieHard` (252 states) | 0,065 s | 0,702 s | **10,8× faster** |
| Peak RSS, `MCLamportMutex` | 107 MB | 167 MB | 1,55× less |

The small-model number is the one that matches the daily use: TLC is a debugging tool, and the work is
many small checks, not one large graph.

Speed is **not** an acceptance criterion of this project. Parity is.
The full analysis is in
[`obsidian-vault/12-Scope-Docs/CENSO-DESEMPENHO.md`](obsidian-vault/12-Scope-Docs/CENSO-DESEMPENHO.md).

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
