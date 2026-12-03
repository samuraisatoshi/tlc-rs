---
title: Census of the performance design space
card: CD-TLARS-112
status: implemented
updated: 2026-12-03
---

# Census of the performance design space

The owner accepts a slower port. What he asks is a **guarantee of coverage**: every axis that software
engineering and optimisation offers was tried, or is listed here as untried with its cost.

Verdict codes: **tried** (has a number), **dead** (has the number that killed it), **untried**
(cost and expected range), **parity** (the jar does the same, so changing it breaks the product).

## A. Data representation

| # | Technique | Verdict | Number |
|---|---|---|---|
| A1 | `Value` 16 bytes, `Option<Value>` by niche | **dead** | `Value=16`, `Option=16`; a bitmask saves 0 bytes |
| A2 | Arena of indices instead of `Arc` trees | **dead** | 2,13× CPU, 59× RSS |
| A3 | State as one `Arc` snapshot | tried | −0,56%, merged in `v0.1.20` |
| A4 | Trace record: `(u64, Option<usize>, u32)` = 32 B | **untried** | `(u32 parent, u16 level)` = 6 B: 23 MB → ~4 MB, one card |
| A5 | Seen-set of `u64` fingerprints | **untried** | sorted `Vec<u64>` or 4-byte prints with verification: ~7 MB → ~4 MB, one card |
| A6 | Interner: `RwLock` + cached UTF-16 length | tried | unproven on one thread (+0,6%) |
| A7 | Sets, records and functions as `SharedList` | **untried** | SoA layout; large change, needs a spike |
| A8 | Lazy values cache, per worker | **untried** | the cache is per value today, shared across threads |
| A9 | Sub-hash memoisation | **dead** | FP64 chains: a child hash depends on the running state |

## B. Parameters

| # | Technique | Verdict | Number |
|---|---|---|---|
| B1 | PGO as the reference build | tried | **−16,3%**, shipped in `v0.1.18` |
| B2 | `target-cpu=native` | **dead** | +0,4%, below the floor |
| B3 | `lto=fat`, `codegen-units=1` | in place | — |
| B4 | Slab allocator against the system allocator | tried | slab wins: 20–40 ns per small object |
| B5 | Bounded free lists | **dead** | 2,3% less RSS for 13% more CPU |
| B6 | `mimalloc` or `jemalloc` as the global allocator | **untried** | one dependency plus one measurement; 3–8% is the usual range |
| B7 | Batch the enqueue (32 per acquisition) | **untried** | dequeue is batched, enqueue is not; small card |
| B8 | Shard count of the fingerprint set | in place | 4 per thread |
| B9 | Worker count (`MAX_USEFUL_THREADS = 4`) | tried | 4 is the measured knee; 8 and 12 are worse |
| B10 | Hash function of the seen-set | **untried** | `u64` keys could skip `SipHash`; small |

## C. Iteration and control flow

| # | Technique | Verdict | Number |
|---|---|---|---|
| C1 | Compiled IR | **dead** | 12 539 583 attempts, 0 hits |
| C2 | Opcode dispatch for builtins | in place | — |
| C3 | Normalize inside the fingerprint | in place | a side effect, proven by test |
| C4 | Freeze on publish as an invariant | **untried** | two cards; makes A1 of the ontology hold |
| C5 | One lock for normalize and hash | **untried** | one acquisition less per value |

## D. Exchange between entities

| # | Technique | Verdict | Number |
|---|---|---|---|
| D1 | `Rc` → `Arc`, shared interner | tried | +5,6% one thread, the price of threads; shipped |
| D2 | `Spin` instead of `Mutex` | tried | +4,9% uncontended; wrong at 12 threads |
| D3 | Read without the lock when normalized | **dead** | +4,5% CPU at 4 threads, wall flat |
| D4 | Copy-on-write state copies | in place | `Arc::make_mut` |
| D5 | Per-worker trace buffers | **untried** | the trace is one shared `Vec` |

## E. Algorithms

| # | Technique | Verdict | Number |
|---|---|---|---|
| E1 | Parallelism by processes | **dead** | loses reachability, duplicates interning |
| E2 | Thread pool | tried | cap 4; 8,34 s at 4 threads against 3,84 s jar; not shipped |
| E3 | Partial-order reduction | **parity** | changes the explored state set; the jar has none |
| E4 | Symmetry reduction | **parity** | the jar's own |
| E5 | State dedup by fingerprint | **parity** | the jar's own |

## F. Machine, runtime and build

| # | Technique | Verdict | Number |
|---|---|---|---|
| F1 | PGO | tried | −16,3% |
| F2 | E-core avoidance: quality-of-service class, thread affinity on 8 P-cores | **untried** | this machine has 8 performance and 4 efficiency cores; the pool measured 8,34 s at 4 threads, and a thread parked on an E-core costs 3× |
| F3 | `madvise` hints to return pages | **untried** | same family as B5, cheaper to try |
| F4 | Huge pages | not available | macOS does not expose them to user space |

## The order I will follow

1. **B6 mimalloc** — one line and one measurement, 3–8% expected. Cheapest untried with a real range.
2. **B7 batched enqueue** and **C5 one lock** — small, parity-safe, they show up only with threads.
3. **A4 trace** and **A5 seen-set** — the two memory items, each with a number before and after.
4. **F2 E-core policy** — the machine has the resource and nobody has used it. It only pays with the
   pool, so it pairs with re-opening E2 as a *shipping* candidate, not as a rival to the jar.
5. **A7 SoA** and **A8 lazy partition** — the two large ones; a spike each, with a kill criterion.

Everything else is **dead or parity**, with the number that decided it, in the tables above.

## What this census does not promise

It does not promise 2×. Section 5 of the ontology note says perfect parallelism gives 1,77×. The
census promises coverage: no axis is left unexamined, and every dead end carries its number.
