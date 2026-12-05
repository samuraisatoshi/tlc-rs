# HANDOFF

You are taking over a Rust port of the TLC model checker. This file has everything you need. It does not assume any MCP server.

Repository root: `/Users/jfoc/Documents/DevLabs/rea/tla-rs`
Release: `v0.3.0`, commit `ab37fbf`. Branches `main` and `staging`. CI green. Working tree clean.

## 1. What the project is

A byte-for-byte Rust port of **TLC** (TLA+ Tools 2.19 / v1.7.4, commit `5a47802`).
The pinned jar at `.refs/tla2tools.jar` is the only oracle. **Parity is the acceptance criterion.**
Speed is not. The port is independent of any other system.

Read first, in this order:

1. `obsidian-vault/09-Dashboards/Estado-do-Projeto.md` — state, numbers, procedures.
2. `obsidian-vault/12-Scope-Docs/CENSO-DESEMPENHO.md` — 34 techniques, each with a verdict.
3. `obsidian-vault/12-Scope-Docs/ONTOLOGIA-CAMINHO-QUENTE.md` — the axiom the hot path breaks.
4. `obsidian-vault/12-Scope-Docs/DOSSIE-DESEMPENHO-2026-12-03.md` — what the port is, with numbers.
5. `obsidian-vault/12-Scope-Docs/PARALELO-PLANO.md` — the open plan, sprint by sprint.

Inspiration that matters: Lamport, *Specifying Systems*. TLC is a debugging tool. The real loop is many
small checks while the spec is written, not one large graph.

## 2. Build, test, run

```sh
cargo build --release            # target/release/tlc-rs
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Run a spec:

```sh
target/release/tlc-rs -config MySpec.cfg MySpec.tla
target/release/tlc-rs -workers 8 -config MySpec.cfg MySpec.tla   # parallel search
```

Load used for every number below:

```sh
cd benchmark/tlaplus-examples/specifications/lamport_mutex
/usr/bin/time -l target/release/tlc-rs -workers 8 -fp 0 -seed 1 -metadir /tmp/md \
  -config MCLamportMutex.cfg MCLamportMutex.tla
```
Expected: `724274 distinct states found`. Wall 5.74 s, CPU 44.9 s, RSS 107 MB on 8 threads.

## 3. State, measured on 2026-12-04

Parity, all green: `check` 267/267 · `eval` 297/297 plus 1 excluded (`UserModuleOverride`) ·
`cli` 295/295, decisions 294/294, directed 87/0 · `liveness` 27/27 plus 1 excluded · `help` 242/242 ·
`limits` 18 scenarios, 0 differences · `robust` 699 cases, 671 equal, 0 different, 0 panics ·
`pcal` 89/89, 93/93, 89/89, 88/88, 10/10.

Performance, on an Apple M2 Max (8 performance cores, 4 efficiency cores):

| Axis | Port (`v0.3.0`) | Port (`CD-TLARS-129` / `H9`) | Jar | Note |
|---|---|---|---|---|
| Small model, `DieHard`, 252 states | 0.065 s | 0.065 s | 0.702 s | 10.8x faster, no JVM |
| Graph load, `MCLamportMutex` (8W) | 5.74 s | **2.05 s** (`2.20 s` med) | 3.84 s at 12W | **1.87x faster than jar** (`-64%` wall vs `v0.3.0`) |
| Graph load, `MCLamportMutex` (1W) | 20.77 s | **12.14 s** | ~15.0 s at 1W | **1.24x faster than jar** (`-42%` wall vs `v0.3.0`) |
| CPU per run, `MCLamportMutex` (8W) | 44.9 s | **16.22 s** (`0.04 s` sys) | 19.4 s at 4W | **1.19x less CPU than jar** (`38.96B` cycles vs `148.1B`, `-74%`) |
| Instructions retired, `MCLamportMutex` | 277.1B | **171.6B** | — | **`-105.5B` instructions (`-38.1%`)** |
| Peak RSS | 107 MB | **128.8 MB** | 167 MB (jar at `-Xmx48m`) | Below jar |

See `obsidian-vault/12-Scope-Docs/ACVC-CPU-SCALING.md` for the full ACVC `cpu-scaling` campaign ledger (`H1`..`H9`) and `obsidian-vault/00-Governanca/PREMISSAS-E-EQUIVALENCIA.md` for operating premises and equivalence guarantees.

## 4. Code map and what to verify

| # | File | Entity | Suspect |
|---|---|---|---|
| 1 | `tla-value/src/value.rs` | `enum Value` | 16 bytes by design. `Option<Value>` is also 16 (niche). A bitmask saves 0 bytes: measured, do not try |
| 2 | `tla-value/src/spin.rs` | `Spin::lock`, `Drop` | lines 78-84 spin 64 times then call `yield_now()`; lines 143-147 release the flag without waking anyone. Prime suspect for the CPU burn |
| 3 | `tla-check/src/checker/pool.rs` | `Shared`, `take`, `enqueue_all`, `finish`, `fail` | one `Mutex<Work>` plus `Condvar`, batch of 32, sharded fingerprint set, trace under one `Mutex`. `MAX_USEFUL_THREADS` is 8 |
| 4 | `tla-check/src/checker/parallel.rs` | the worker loop | one trace write and one fingerprint `put` per state; both take a lock |
| 5 | `tla-check/src/store/trace.rs` | `TraceRecord` | fingerprint, `u32` predecessor, `u32` level, in one `Vec` behind a `Mutex`. A per-worker trace was proposed, never built |
| 6 | `tla-intern/src/lib.rs` | the intern table | one process-wide `RwLock` table, read for every string in every fingerprint |
| 7 | `tla-eval/src/state.rs` | `StateMut` | `Arc<[Option<Value>]>`, copy-on-write; reads borrow |
| 8 | `tla-cli/src/allocator.rs` | slab free lists | 32 KiB chunks per thread, never returned to the system |

## 5. Dead ends, with the number

Do not reopen any of these without a new measurement that contradicts the number.

| Idea | Result |
|---|---|
| Arena of value indices | 2.13x CPU, 59x RSS |
| Compiled IR | 12,539,583 attempts, 0 hits |
| Skip the value lock on normalized reads | +4.5% CPU at 4 threads, wall flat |
| Pad the four shared atomics to 128-byte lines | +7% CPU, +9.5% wall |
| Spin budget on the queue before parking | +9% wall |
| mimalloc instead of the project slab | 21% slower, 7% more memory |
| Give the jar `-Xmx1g` and compare memory | the jar completes at `-Xmx48m`; the real ratio is 1.55x, not 9.7x |

## 6. Measurement protocol

1. Run `fmt`, `clippy -D warnings`, `test --workspace` and the five PlusCal rulers before any push.
   The CI runner has fewer cores than this machine. Two tests broke CI by comparing against a constant
   core count.
2. Interleaved A/B: `base, new, new, base`, at least 5 repetitions. Report median, minimum, spread and
   `uptime`. If the dispersion exceeds the effect, the effect is **unmeasurable**. Say so.
3. `-workers 1` output must stay byte-identical. Prove it with an md5 of the normalized output.
4. When the question is speed, measure the PGO build: `xtask/generators/build_pgo.sh` gives -16.3%.
   The default build is not the shipped one.
5. A golden must come from the pinned jar, in the mode the ruler compares: `cli-check` uses
   `-lncheck final` for the `compare` class, so `oracle-run` must be told `--lncheck final` too.

## 7. Open plan

Sprint order, each card with its falsifier:

1. One deque per worker with stealing. Falsifier: 8 workers not below 5.74 s.
2. Value wait rescoped: a per-value parking lot is the untried path.
3. Trace per worker. Falsifier: 4-worker CPU falls less than 3.5 s.
4. Intern names per thread. Falsifier: 4-worker CPU falls less than 1.0 s.
5. Freeze the value before publication. Falsifier: 1-worker CPU falls less than 5%.

## 8. Your first question

Why does the port need **44.9 s of CPU** where the jar needs **19.4 s**?

Profile at **4 threads**, not 1. Start from `Spin::lock` (`spin.rs:78-84`): a thread that cannot get the
flag calls `yield_now()` and stays runnable, so it keeps burning CPU while the holder is descheduled.
The `Drop` at `spin.rs:143-147` does not wake anyone, so a real park needs a waiting path first.

Write down the number before and after. A claim without a command and its output does not count.
