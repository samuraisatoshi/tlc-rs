# The 2x target: measured verdict

Problema: the goal is at least 2x faster than the jar with lower RAM and disk, and real core scaling.
Three changes were built for it. None of them beats the baseline. This note records the numbers so
that the next session starts from the measurement, not from the intention.

Causa: the machine has **8 performance cores and 4 efficiency cores** (Apple M2 Max), not 12 equal
cores. The port needs 1,92 s against the jar's 3,84 s on `MCLamportMutex`. From 18,9 s of
single-thread work that is **9,83x**, i.e. 105% of the 9,4 effective cores. The target cannot come
from threads. It needs single thread at or below **13,5 s** plus a pool at 7x.

Efeito: each change was measured against `v0.1.18` and each fell short.

| Change | Branch | Measured | Verdict |
|---|---|---|---|
| CD-TLARS-091, thread pool | `perf/CD-TLARS-091-threads`, `0e8a2af` | 1 w 19,04 s; 2 w 11,98 s; 4 w 8,88 s (CPU/wall 3,89); 8 w 19,26 s at 147,5 s CPU; 12 w 29,61 s at 297,2 s CPU. Jar at 12: 3,56 s | not merged |
| CD-TLARS-094, intern table | `perf/CD-TLARS-094-interner`, `e69d0e1` | one clean pair: base 32,06 / new 32,28 s. Later pairs contaminated by a `llama-server` at 254% CPU | not merged, unproven |
| CD-TLARS-099, state snapshot | `perf/CD-TLARS-099-state`, `39d910d` | median 31,86 s against 32,04 s = **-0,56%**; 8 of 8 pairs favour it, but the spread is 0,7% | not merged, below the floor |

The thread curve showed a livelock: `CPU = workers x wall` at 8 and 12 workers. Twelve threads burned
297 s of CPU for 29 s of work. Cause: a `yield_now` idle loop plus `Spin`, a busy-wait flag that is
right for one thread and wrong when threads exceed performance cores. The parking fix removed the
catastrophe — `0e8a2af` caps the pool at 4 and makes 8 and 12 cost what 4 costs — but it also made
the useful case slower: **4 workers went from 8,88 s to 12,90 s**, because at 4 threads on 8
performance cores spinning is cheap and parking only adds wake-up latency.

Solução: nothing merged. `main` stays at `v0.1.18`. The three branches stay as records, each with
the number that stopped it. The one real win of this round is already in `v0.1.18`: the reference
build is the PGO build (`xtask/generators/build_pgo.sh`), **-16,3%** against `cargo build --release`
with the graded load held out of the training set.

Resultado: the port stands at 18,9 s single thread and 12,8 s at 4 threads, against the jar's 3,84 s.
RAM is 113 MB against 994 MB. The 2x is **not reached**, and the arithmetic says what would reach
it: single thread at 13,5 s or below, then a pool at 7x.

What the next attempt must not repeat:
- A spin lock measured uncontended is not a thread-safe choice.
- Parked threads cost latency; spin, then park, and only past the number of performance cores.
- A pool that cannot beat its own sequential run does not ship, even if its curve looks tidy.
- Judge a window by foreign CPU. A `llama-server` at 254% made two pairs in this round useless.
