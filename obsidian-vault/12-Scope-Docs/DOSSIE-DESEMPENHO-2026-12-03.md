---
title: Performance, measured state at the end of the speed axis
card: CD-TLARS-108
status: implemented
updated: 2026-12-03
---

# Performance: what the port is, and what it is not

This note closes the speed axis. It states the measured state of the product and the cost of the
attempts. Every number below comes from a command that ran on this machine, with the jar pinned at
`.refs/tla2tools.jar`.

## 1. The objective, and the arithmetic that stops it

The objective was 2x faster than the jar, with lower RAM and disk, and real core scaling.

| Item | Value |
|---|---|
| Port, 1 thread, release | 20,35 s CPU, 110 MB RSS, 0 KB on disk |
| Port, 1 thread, PGO | about 17,2 s CPU (-16,3% measured) |
| Port, best pool, 4 threads | 7,38 / 7,76 s wall |
| Jar, 4 workers | 19,37 s CPU, 1069 MB RSS, 0 KB on disk |
| Jar, 12 workers | 3,84 s wall |
| Target for 2x | 1,92 s |

The machine has **8 performance cores and 4 efficiency cores**, about 9,4 effective cores. Perfect
scaling of 20,35 s over 9,4 gives 2,17 s. The target of 1,92 s therefore needs single thread at or
below **13,5 s**, which is -34% of the release build.

## 2. What that means

**The port is at CPU parity with the jar, and loses only on threads.**

- One thread of the port: 20,35 s CPU. Four workers of the jar: 19,37 s CPU. Ratio **1,05**.
- The jar reaches 3,84 s wall because it spreads that work over 12 threads. The port cannot.
- The pool caps at 4 threads. At 8 and 12 the wall rises, and before the cap the CPU was
  `workers x wall` — a livelock from a busy-wait flag, not lock contention.

**Memory is the real win.** 110 MB against 1069 MB, **9,7x less**, on the same load and the same
state count (2729079 generated, 724274 distinct).

**Disk is not a win on this load.** Both engines write 0 KB with `-metadir` on `MCLamportMutex`. The
earlier claim that the port writes nothing and the jar writes gigabytes was never measured on this
spec, and it is not repeated here.

## 3. The attempts and their numbers

| Attempt | Result | Kept as |
|---|---|---|
| Arena for state values (087) | 2,13x CPU, 59x RSS | note only |
| Compiled IR (088) | 12 539 583 attempts, 0 hits, 0,0000% | note only |
| Rc to Arc, Send + Sync (090) | +5,6% single thread, the price of threads | `v0.1.17` |
| PGO as the reference build (093) | **-16,3%** | `v0.1.18` |
| State as one Arc snapshot (099) | -0,56%, below the floor | `v0.1.20` |
| Pool v2 on immutable values (108) | best 7,4 s at 4 threads; stage B and C cost 4,5% CPU and move the wall not at all | tag `record/cd-108-pool` |

## 4. What the port is

| Property | State |
|---|---|
| Parity, check ruler | 267 of 267 |
| Parity, eval ruler | 297 of 297, 1 excluded |
| Parity, cli ruler | 295 of 295, decisions 294 of 294, directed 87 of 0 |
| Parity, PlusCal rulers | 89/89, 93/93, 89/89, 88/88, 10/10 |
| Parity, help | 242 of 242 |
| Robustness | 699 cases, 671 equal, 0 different, 0 panics |
| Limits | 18 scenarios, 0 differences |
| Liveness | 27 equal, 0 different, 1 excluded |
| Memory | 9,7x less than the jar |
| CPU per run, one thread | parity with the jar at 4 workers |

## 5. What it is not

- Not 2x faster. Measured: 1,93x **slower** at its best pool against the jar at 12 workers.
- Not core-scaling. Four threads is the ceiling on this machine.
- Not a disk saver on graph loads: both write 0 KB.

## 6. What would change it

Only a single-thread cut of 34% or more. The profile of the graph loads says where: `eval` 23,9%,
clone plus drop 19,5%, fingerprint 11,5%, `select_one` 8,6%. The two attempts that aimed at that
block — the arena and the lock removal — both failed on measurement. A third would be a change of
value representation, with its own spike and its own kill criterion.

Do not open that road without the owner's word, and do not reopen the three above: their numbers
are in this note.
