---
title: Ontology of the hot path
card: CD-TLARS-112
status: implemented
updated: 2026-12-03
---

# Ontology of the hot path: where to adjust for speed

## 1. The technique

Ontology-based impact analysis (OIA), the market practice for agent-assisted code work. Three layers.
Each layer has classes, relations and **axioms**. An axiom is a rule the system must satisfy. A
measured cost that violates an axiom names the adjustment.

| Layer | Classes | Relations |
|---|---|---|
| Domain | State, Value, Action, Spec, Invariant | holds, transitions-to, satisfies |
| Implementation | crate, module, type, function | calls, owns, aliases |
| Execution | thread, work item, lock, cache line | reads, writes, blocks-on |

The domainmap supplies the first two layers, partly. The third layer exists only in measurements.

**The gap, measured:** `domainmap_impact` on `tla-eval/src/tool/eval.eval_impl` returns
`impacted: []` with the notice *"no call edges"*. The Rust extractor emits no `calls` relation, so
the Implementation layer has no reachability graph. OIA on this workspace is blind on that axis.

## 2. The axiom that fails

> **A1. A work item touches only immutable-shared state or private-mutable state.**
> Mutable-shared state must be partitioned or eliminated before N threads run.

The port violates A1 in one class: **`Value`**. `SetEnum`, `Record` and `FcnRcd` carry a `Spin`
field and a `norm` flag. A value is built **open**, published to the queue inside a state, and
normalized later, on demand.

| Evidence | Number |
|---|---|
| Spin waits at 4 threads | 12 168 696, that is 16,8 per distinct state |
| Value Spin share of blocked time | 21% to 42% |
| Intern table share of blocked time | 12% to 13% |
| Side task ST-0077 | two threads normalizing one open domain panicked and lost elements |

## 3. What the measurements already refuted

An ontology that only proposes is useless. These four were tested and failed:

| Hypothesis | Result |
|---|---|
| Read contention on the value lock is the cost | removing read locks cost **+4,5% CPU**, wall flat |
| Materialising values as arena indices is cheaper | **2,13× CPU**, 59× RSS |
| The compiled IR is the dispatch cost | 12 539 583 attempts, **0 hits** |
| The evaluator is 1,35× slower than the jar | **CPU per run is at parity**: 20,35 s against 19,37 s |

The fourth one matters most. The port does not lose on evaluator speed. It loses because it cannot
spread the work.

## 4. The adjustment the ontology supports

**Freeze on publish.** Normalize every value before it enters the queue. A published value then
belongs to *immutable-shared*, `Spin` leaves the read and write paths, and A1 holds without a lock.

Unknown: the sorting cost of freezing values that would never be read again. That is why the card
`CD-TLARS-112` counts, at enqueue time, the share of values that are still open, and the normalize
work they would add. No rewrite before that number exists.

## 5. The ceiling, stated before the work

Suppose freezing removes the waits and the pool then scales like the jar, 6,4× on 12 threads:

| Case | Wall | Against jar 3,84 s |
|---|---|---|
| Today, best pool 4 threads | 7,4 s | 1,93× slower |
| Perfect scaling of 20,35 s over 9,4 cores | 2,17 s | 1,77× faster |
| Realistic 6,4× | 3,2 s | 1,20× faster |

**Perfect parallelism ties the jar or beats it by 1,8×, never 2×.** The 2× needs two things at once:
A1 satisfied, and single thread at or below 13,5 s. The dossier says how far that is: 20,35 s today,
17,2 s with PGO.

## 6. Order of work

1. `CD-TLARS-112`: count the open values at enqueue. Hours, no rewrite.
2. If the share is small: freeze on publish behind a flag, then measure. Two cards.
3. If the share is large: the packed-state road (`105`–`107`), with a kill criterion written first.
4. Independent of both: give the Implementation layer a `calls` relation, or OIA stays blind.

## 7. What not to do

Do not reopen the arena, the IR, or the read-lock removal. Do not claim 2× from parallelism alone:
section 5 says it is arithmetically out of reach.

## 8. Review of the enqueue step, 2026-12-03

Sequence for one successor today: evaluate, bind into a working state, emit, `Arc::clone`, fingerprint,
insert into a fingerprint shard, push to the queue. Six steps, three of them shared.

### Finding 1: the fingerprint already freezes the value

`tla-value/src/fingerprint.rs:48`, `:75` and `:90` call `normalize()` in place before hashing a set,
a record and a function, and the test `fingerprinting_a_set_normalizes_it_in_place` proves the side
effect. **Every value the fingerprint walks is frozen when it enters the seen-set.**

So "freeze on publish" is not new work for those values. It is making an existing side effect an
explicit invariant, with a debug assertion behind it. The only values that stay open are the ones the
fingerprint does not force: lazy values not enumerated, and values that live only in the trace.

### Finding 2: first touch takes the same lock twice

`normalize` takes the write lock, then the hash walk takes it again. Merging the two, normalize and
hash under one acquisition, removes one acquisition per value at first touch.

### Finding 3: the wait counter overstates contention

The counter increments per failed compare-exchange. A spin loop fails many times before it acquires.
The figure of 16,8 waits per state is spin iterations, not blocked acquisitions. The counter must
report three numbers, not one: acquisitions, acquisitions that waited, and iterations spent waiting.
Until then, the contention figures of section 2 are an upper bound.

### Finding 4: shared constants are the likely contention

A constant set, or a value from the `.cfg`, is normalized once. Before that first normalization, every
worker that fingerprints a state containing it contends on the same `Spin`. Pre-normalizing constants
and configuration values before the pool starts removes that window with no structural change. That is
step D4.1 of the card note, and it costs one card.

### Finding 5: publication is not batched

Dequeue takes 32 states per acquisition. Enqueue pushes one state per acquisition. Batching the commit
to 32 pushes per acquisition is the same trick on the other side of the queue.

### Finding 6: the fingerprint cannot be memoized

FP64 is a chained CRC: the hash of a child depends on the running state, so a child hash cannot be
reused by the parent. Changing the scheme breaks parity. The 11,5% of CPU that the fingerprint costs
is irreducible with the jar's algorithm.

### Order of the adjustments

| # | Adjustment | Size | Effect |
|---|---|---|---|
| 2 | normalize and hash under one lock | small | one acquisition less per value |
| 5 | batch the enqueue commit | small | one acquisition per 32 states |
| 4 | pre-normalize constants and cfg | one card | removes the first-touch window |
| 3 | count acquisitions, waited acquisitions, iterations | one card | decides finding 1 |
| 1 | freeze on publish as an invariant | two cards | makes A1 hold by construction |

