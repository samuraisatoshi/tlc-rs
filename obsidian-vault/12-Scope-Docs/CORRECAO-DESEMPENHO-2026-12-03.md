---
title: Correction of the performance figures
card: CD-TLARS-112
status: implemented
updated: 2026-12-03
---

# Correction of the performance figures

## 1. What was wrong

The dossier of `v0.1.24` reports "best pool, 4 threads: 7,38 s" next to the jar. That pool is **not in
`main`**. The tag `record/cd-108-pool` holds it, and the shipped binary is sequential.

Measured again on the shipped binary, `MCLamportMutex`, 724 274 distinct states:

| Engine | Wall |
|---|---|
| Port, shipped (`main`, sequential) | **20,47 s** |
| Port, pool branch, 4 threads | 8,34 s |
| Jar, 12 workers | 3,84 s |

So the shipped port is **5,3x slower** than the jar on this load, not 1,93x. The 1,93x belongs to the
pool branch, which is a record and not a release.

## 2. The memory figure was also wrong

The dossier says 9,7x less memory. That compared the port against a jar given `-Xmx1g`. The jar does
not need 1 GB: it completes the same model at **`-Xmx48m`**, with peak RSS **167 MB**. The port uses
**107 MB**.

| Engine | Minimum that completes | Peak RSS |
|---|---|---|
| Port | 107 MB | 107 MB |
| Jar | `-Xmx48m` | 167 MB |

**1,55x less memory**, not 9,7x. The larger figure was an artefact of a generous heap.

## 3. What is true and measured

| Axis | Port | Jar | Ratio |
|---|---|---|---|
| Small model, time to verdict (`DieHard`, 252 states, 5 reps, both complete) | **0,065 s** | 0,702 s | **10,8x faster** |
| Graph load, wall (`MCLamportMutex`) | 20,47 s | 3,84 s | 5,3x slower |
| Memory floor (`MCLamportMutex`) | 107 MB | 167 MB | 1,55x less |
| CPU per run (`MCLamportMutex`) | 20,35 s | 19,37 s | parity |

The small-model figure is the one that matches the product: TLC is used to check a specification while
it is written, and that loop is dozens of small checks, not one large graph.

## 4. Method notes, so the next reader does not repeat the mistakes

- The jar's RSS follows the heap ceiling it is given. A memory comparison must use the **minimum heap
  that completes**, never a generous one.
- `target/release/tlc-rs` can be stale relative to `main`: it was built while the tree was on a feature
  branch, and it carried the pool. Rebuild before any measurement, and record the binary hash.
- A pool that is not merged must not appear in a product figure.
