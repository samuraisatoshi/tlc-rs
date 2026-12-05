# HANDOFF — `tlc-rs` (`v0.4.0`)

`tlc-rs` operates as a self-contained Rust workspace with `0` MCP server dependencies.

## 1. Project Identity

`tlc-rs` ports **TLC 2.19**, **SANY**, and **PlusCal** (`TLA+ Tools v1.7.4`, commit `5a47802`) to Rust.
The pinned `.refs/tla2tools.jar` (`SHA-256 936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`) is the sole behavioral oracle.

Read [`obsidian-vault/`](obsidian-vault/README.md) in this order:

1. [`obsidian-vault/04-Operations/PROJECT-STATUS.md`](obsidian-vault/04-Operations/PROJECT-STATUS.md) — `v0.4.0` parity, benchmarks, platforms, and CI gates.
2. [`obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) — oracle contract, normalization, and `12` rulers.
3. [`obsidian-vault/01-Architecture/ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md) — `11` crates, data layouts, and lock-free search.
4. [`obsidian-vault/01-Architecture/CLI-REFERENCE.md`](obsidian-vault/01-Architecture/CLI-REFERENCE.md) — flags, exit codes, `--tlcrs-*` limits, and `tla-seal`.
5. [`obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md`](obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md) and [`PERFORMANCE-CENSUS.md`](obsidian-vault/03-Performance/PERFORMANCE-CENSUS.md) — `H1`..`H9` frontier and dead ends.

## 2. Build, Test, and Run

```sh
cargo build --release
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Run sequential or `8`-worker BFS model checking:

```sh
target/release/tlc-rs -config MySpec.cfg MySpec.tla
target/release/tlc-rs -workers 8 -config MySpec.cfg MySpec.tla
```

Standard benchmark command (`724,274` distinct states, `2,729,079` generated):

```sh
target/release/tlc-rs -workers 8 -fp 0 -seed 1 -metadir /tmp/md \
  -config benchmark/tlaplus-examples/specifications/lamport_mutex/MCLamportMutex.cfg \
  benchmark/tlaplus-examples/specifications/lamport_mutex/MCLamportMutex.tla
```

## 3. Measured Baseline at `v0.4.0` (`2026-12-04`)

All `12` `xtask` parity rulers pass with `0` regressions (see [`PROJECT-STATUS.md`](obsidian-vault/04-Operations/PROJECT-STATUS.md) for full counts).

| Workload & Metric (Apple M2 Max) | `v0.3.0` | `v0.4.0` (`H9`) | `tla2tools.jar` | `v0.4.0` vs Jar |
|---|---:|---:|---:|---|
| `DieHard` (`252` states, `1`W wall) | `0.065 s` | `0.065 s` | `0.702 s` | `10.8x` faster (`0` JVM startup) |
| `MCLamportMutex` (`1`W wall) | `20.77 s` | **`12.14 s`** | `~15.0 s` | **`1.24x` faster** (`-41.6%` vs `v0.3.0`) |
| `MCLamportMutex` (`8`W wall) | `5.88 s` | **`2.05 s`** | `3.84 s` (`12`W) | **`1.87x` faster** (`-65.1%` vs `v0.3.0`) |
| `MCLamportMutex` (`8`W total CPU) | `45.84 s` | **`16.22 s`** | `19.37 s` (`4`W) | **`1.19x` less CPU** (`98.8%` cycle efficiency) |
| `MCLamportMutex` (instructions) | `277.07 B` | **`171.62 B`** | — | **`-38.1%`** (`IPC 4.41`) |
| `MCLamportMutex` (peak RSS) | `134 MB` | **`129 MB`** | `167 MB` (`-Xmx48m`) | **`1.29x` less RAM** |

## 4. Hot-Path Code Map (`v0.4.0`)

| # | File | Symbol | Design Invariant |
|---:|---|---|---|
| `1` | `tla-value/src/value.rs:27` | `enum Value` | `16 B` inline (`Option<Value>` = `16 B` niche); scalar and `ModelValue` (`8 B` `Copy`) allocate `0 B` |
| `2` | `tla-value/src/shared.rs:11` | `SharedList<T>` | `48 B` inline (`Spin<Box<[T]>>` + `OnceLock<Box<[T]>>`); lock-free reads after `seal()`, splits above `256` refs |
| `3` | `tla-value/src/fp64.rs:161` | `Fp64::extend_ascii_str` | Packs `STRINGVALUE` + `4 B` length + `3` ASCII bytes into `1` `8 B` polynomial step |
| `4` | `tla-eval/src/tool/resolved.rs:69` | `Resolved` / `NodeInfo` | Pre-resolves builtin opcodes, state slots, constants, and pure integer IR once before search |
| `5` | `tla-eval/src/tool/next.rs:28` | `NextActs<'a>` | `40 B` `Copy` stack continuation slice replacing heap `ActionItemList` nodes |
| `6` | `tla-eval/src/state.rs:26` | `StateMut` | `Arc<[Option<Value>]>`; calls `unshared_copy` (`:120`) on cross-worker steal and `fingerprint_plain` (`:151`) |
| `7` | `tla-check/src/checker/pool.rs:40` | `WorkerQueue` / `Shared` | `128 B`-aligned per-worker queues (`MAX_USEFUL_THREADS = 8`, `BATCH = 32`) with level-ordered stealing |
| `8` | `tla-check/src/store/fingerprints.rs:194` | `AtomicFpShard` | `64` lock-free `AtomicU64` open-addressed shards (`fp >> 58`) sorted in parallel at completion |
| `9` | `tla-check/src/checker/fault.rs:48` | `fault::replay` | Reconstructs error messages, call stacks, and counterexample traces sequentially on the main thread |
| `10` | `tla-cli/src/allocator.rs` | `Counting` | Thread-local `32 KiB` slab allocator with live-byte accounting for `--tlcrs-max-memory` |

## 5. Falsified Dead Ends

Do not reopen any row below without a new falsifiable premise:

| Rejected Idea | Measured Result |
|---|---|
| Value index arena replacing `Arc` trees | `2.13x` CPU, `59x` RSS |
| Bitmask replacing `Option<Value>` | `0 B` saved (`Option<Value>` already uses niche) |
| Compiled IR on stateful graph models | `12,539,583` attempts, `0` hits |
| Unconditional `32`-state delayed `enqueue_all` (`H2`) | `+0.27 s` wall, `+8 MB` RSS (worker starvation) |
| `mimalloc` replacing `tla-cli` slab allocator | `+21%` wall, `+7%` RSS |
| Returning slab free lists above `256` blocks to OS | `-2.3%` RSS, `+13.0%` CPU |
| Comparing memory against `-Xmx1g` jar | Invalid baseline; jar completes `MCLamportMutex` at `-Xmx48m` (`167 MB` RSS) |

## 6. Verification Protocol

1. Run `fmt --check`, `clippy -D warnings`, `test --workspace`, and the `5` Tier 1 PlusCal rulers before pushing.
2. Never hardcode host CPU core counts in tests; CI runners expose fewer cores than `12`-core workstations.
3. Run `>= 5` interleaved A/B pairs (`base, new, new, base`) on an idle machine and report median, minimum, and spread.
4. Verify `-workers 1` output invariance (`md5 a5873b981361887050cf2b804d6c18a3` on `MCLamportMutex`) after any evaluator or checker edit.
5. Measure PGO speedups with `xtask/generators/build_pgo.sh` (`-16.3%` CPU).
