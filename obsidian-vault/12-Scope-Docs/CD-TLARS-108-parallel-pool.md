---
title: CD-TLARS-108 parallel search v2
card: CD-TLARS-108
cardtask: CD-TLARS-108-T01
status: falsification done, design next
updated: 2026-12-03
---

# CD-TLARS-108: parallel search on shared immutable values

Status: T01 (lock-wait falsification) is done. Result: TRUE. T02 (design) is next. No source file is changed by T01.

## 1. T01: lock waits of the first pool (2026-12-03)

Object: tag `record/cd-091-threads` (first pool, capped at 4 threads, based on v0.1.18). The tag and the repository are not changed.
A scratch copy of the tag counts one wait per lock call that finds the lock taken (`try_lock` fails, or the first Spin compare-exchange fails).
Second copy: it also adds the nanoseconds spent in the blocking part of the call (slow path only).

Classes counted: value `Spin` locks, queue (`work`), fingerprint shards (`fps`), trace, out-degree, and the global intern table.
Load: spec `MCLamportMutex.cfg`, `-fp 0 -seed 1`, 724274 distinct states. Runs interleaved (2, 4, 2, 4, 2, 4). The machine showed 61% to 87% idle CPU before every run.

### 1.1 Wait counts (3 runs each, median, min..max)

| Class | 2 threads | 4 threads | per state at 4 threads |
|---|---|---|---|
| Value `Spin` | 2 254 314 (2 247 572..2 263 486) | 12 168 696 (11 922 236..12 274 938) | 16.80 |
| Intern table | 262 152 (252 237..262 319) | 1 020 157 (1 018 175..1 024 445) | 1.41 |
| Trace | 1 889 (1 866..1 931) | 7 187 (6 790..7 567) | 0.010 |
| Queue | 943 (852..1 084) | 5 147 (4 940..5 359) | 0.007 |
| Fingerprint shards | 1 356 (1 277..1 556) | 1 906 (1 516..1 955) | 0.003 |
| Out-degree | 0 | 0 | 0 |
| **Total** | **2 514 321** | **13 208 022** | **18.24** |

Ratio 4 threads over 2 threads: 5.25.

### 1.2 Wait time and work per state (3 runs each, one copy with time counters)

| Threads | Wall (s) | CPU per state (us) | CPU per state vs 1 thread | Wait-time share of thread time |
|---|---|---|---|---|
| 1 (sequential path) | 23.18 | 32.0 | 1.00 | none |
| 2 | 13.90 | 38.2 | 1.19 | 1.4% (Spin 0.6, intern 0.7, other mutex 0.0) |
| 4 | 9.83 | 53.5 (52.9..56.5) | 1.67 | 8.6% (8.5..9.3): Spin 5.9, intern 2.6, other mutex 0.1 |

Wall speedup: 1.67x at 2 threads, 2.36x at 4 threads.

### 1.3 Decision (rule of the card, written before the run)

- Count rule: TRUE needs total waits at 4 threads of 1 000 000 or more, and a ratio 4 over 2 above 2. Measured 13.2 million and 5.25. TRUE.
- Pre-registered time rule: TRUE with a wait-time share under 5% sends the case to the owner. Measured 8.6%. No override.
- Result: go on to T02 (design).

### 1.4 What the numbers say about the design (inputs for T02)

1. The queue, the trace, the fingerprint shards and the out-degree do not wait: 14 240 waits in all at 4 threads, 0.1% of the count, and 0.1 points of the 8.6% wait-time share (the "other mutex" column).
   The card text names "one queue lock, one trace lock" as the cause. On the tag they are not. Stealing queues, per-worker trace segments and a lock-free table would remove locks that nobody waits for.
   Criterion 5 of the card (compare the simple jar-like design first) applies in full.
2. 92% of the waits are value `Spin` locks. Card 104 measured that most of them were the shared function domain and record names (10.6 of 13.2 spin points at 4 threads). Main has no lock there now. The 4-thread count on main is not known.
3. The intern table has 8% of the waits and 2.6% of the thread time at 4 threads. It is a single global lock.
4. The waits explain 8.6 points of thread time. The CPU per state grows by 67 points (32.0 to 53.5 us). So most of the growth is not waiting.
   It is more likely cache-line traffic: the Spin lock words, the atomic reference counts of shared `Arc` cells, and the allocator. This is a hypothesis. T02 must measure it before it picks a mechanism.

### 1.5 Limits of this measurement

- The tag is v0.1.18 plus the pool. Main has more speed work (card 104 and others), so the absolute numbers are not those of main.
- The wait counts depend on timing and on the other tenants of the machine. The idle share before each run is in the run log. The counts changed by 2% or less between runs.
- The thread-time share uses the wall of the whole run. It includes the single-thread start (parse, initial states), so the true share of the parallel part is a little higher.
- The scripts are in the session scratchpad and are not committed: `patch_t091.py`, `patch2_t091.py`, `waits108.py`, `waits108b.py`. The method is in this section.

## 2. Next: T02 design

First step of T02: build the simplest pool (the tag design: one queue monitor, batch of 32, sharded fingerprint set) on a copy of main, and repeat 1.1 and 1.2 at 2 and 4 threads. That is the post-card-104 baseline.
Then choose the mechanisms from those numbers (criteria 5 and 8 of the card), and settle ST-0077.

## 2. T02: evidence after card 104 and the design (2026-12-03)

Method: the 9 commits of the tag were cherry-picked onto a scratch clone of main (they applied with no conflict and the build passed).
Order, with `git cherry-pick -x`: c92d889 344711b 94e03ac 51313b9 82a79ad be5c69c 5e02311 deb5f71 0e8a2af. The same order is the start of T04.
The clone has the wait counters of section 1. The pool code is the tag's: one queue monitor with batches of 32, fingerprint shards (4 per thread), a trace lock.
In the clone only, the cap of 4 threads was raised to 12. Nothing in the repository changed. Same spec and flags as section 1.

### 2.1 Post-card-104 baseline (counter build, cap 4, 3 runs each)

| Threads | Total waits | Spin | Intern | Queue + shards + trace | Wait-time share | CPU per state (us) | Wall (s) |
|---|---|---|---|---|---|---|---|
| 1 | none | | | | none | 29.2 | 21.30 |
| 2 | 783 550 | 490 553 | 290 114 | 4 745 | 1.2% | 33.9 (x1.16) | 12.37 |
| 4 | 3 562 528 | 2 210 904 | 1 329 102 | 15 250 | 6.1% | 44.7 (x1.53) | 8.31 |

Card 104 cut the Spin waits at 4 threads from 12.2 million to 2.2 million (-82%). The interner went up from 1.02 to 1.33 million. It is now 37% of the waits and the largest wait-time class (4.1 of 6.1 points).

### 2.2 The curve to 12 threads (counter build with wait timers, cap 12, 2 runs each)

The timers cost up to 15% of CPU at high thread counts, so these CPU numbers are upper bounds. The machine had 57% to 73% idle CPU before each run.

| Threads | Wall (s) | CPU per state (us) | Wait-time share | Spin | Intern | Other mutexes |
|---|---|---|---|---|---|---|
| 2 | 14.9 | 39 to 40 | 2.0 to 2.2% | 0.8 to 1.0 | 1.1 to 1.2 | 0.1 |
| 4 | 9.8 to 9.9 | 51 to 52 | 8.6 to 8.8% | 4.1 to 4.3 | 4.4 to 4.5 | 0.1 |
| 8 | 11.3 to 11.8 | 97 to 99 | 33 to 36% | 21 to 23 | 12 to 13 | 0.1 |
| 12 | 12.8 to 13.3 | 124 to 135 | 52 to 54% | 38 to 42 | 12 to 13 | 0.1 |

Wall at 8 and at 12 threads is worse than at 4. The queue, the shards and the trace stay at 0.1% of thread time at 12 threads.

### 2.3 What the hardware allows (share-nothing baseline)

N independent single-worker processes at the same time, each in its own folder (no shared data):

| N | CPU per state of each process (us) | Wall (s) |
|---|---|---|
| 1 | 29.4 | 21.4 to 21.5 |
| 2 | 29.3 | 21.3 |
| 4 | 29.3 (29.6 in a second run) | 21.5 |
| 8 | 34.3 (x1.17) | 27.6 |

At 4 threads the machine adds nothing. The pool's x1.53 at 4 threads is caused by the shared structures of the program. At 8 the hardware adds 17% (8 performance cores plus the efficiency cores).

### 2.4 Where the cost is at 8 threads (Time Profiler, no timers, 8 workers, one run)

Total 63 943 samples (88 us per state, x3.0 of the 1-thread cost). Samples by class, 1 thread then 8 threads: other 14 237 to 32 860 (x2.3); drop 2 789 to 6 837 (x2.5); clone 1 476 to 4 298 (x2.9); Spin lock 1 015 to 7 833 (x7.7); mutex wait 183 to 8 276 (x45); alloc 340 to 717 (x2.1).

Sites with the lock cost (share of all samples):

| Site | Share | What it is |
|---|---|---|
| `tla_intern` `table` (lib.rs:55) and `with_text` (lib.rs:115), called from the fingerprint | 12.4% | the one global intern table lock; the fingerprint of a string reads its text there |
| `Record` `with_value` in `fingerprint_unguarded` (record.rs:103, 3.4%) and `value_at` (record.rs:93, 3.9%; from `compare_to_unguarded` and `apply.rs:166`) | 7.3% | the `values` lock of a record object shared by several threads |
| function `value_at` from `select_raw` (fcn_rcd.rs:80) | 1.9% | the same for function values |
| `SetEnum` `search` from `member` (set_enum.rs:103 and 108) | 2.3% | the element lock of a constant set |
| queue, shards, trace (`parallel.rs`) | 0.4% | not a cost |

### 2.5 Decision: the simple pool stays (criterion 7)

- No stealing queues, no lock-free fingerprint table and no per-worker trace segments. The 0.1% they would address is not the cost. They add unsafe code or memory reclamation for no measured gain.
- The pool is the tag's pool: one queue monitor, batches of 32, sharded fingerprint set, workers park on a condvar. Its default worker count comes from the measured knee after the stages below (criterion 9).
- "Wake one worker": the tag calls `notify_all` after each enqueue. Queue waits are 0.1% of thread time at 12 threads, so this is not a cost now. Stage A changes it to `notify_one` only if the 12-thread profile shows wake cost.
- Why each shared structure of the pool is safe under N threads: the queue and the trace are behind one `Mutex` each, taken for one batch or one record; a shard is one `Mutex`; counters are atomics; the first error goes through one `Mutex` slot and a stop flag. No structure uses `unsafe`.

### 2.6 Mechanisms (smallest first)

D2. The intern table read path takes no lock.
- Today `with_text` and the name lookups take one global `Mutex`. The table only grows.
- Design: keep a locked map text to number for insert. Store the number to text part in chunks of `OnceLock` slots. A read of an existing number is one atomic load, with no lock and no write.
- Safe code only. Memory: one slot per token (a few hundred in a spec). Target: the 12.4% intern share at 8 threads.

D3. A read of a normalized object takes no lock, and it costs no bytes.
- `FcnRcd`, `Record` and `SetEnum` already have a `norm` flag. Fingerprint normalizes every set, record and function before it hashes them (`fingerprint.rs` lines 47, 71, 85). The queue only holds states whose objects are already fingerprinted. So every object that crosses threads in a state is normalized first.
- The only writes to `values` are inside `normalize()` (`fcn_rcd.rs` lines 201 to 232, `record.rs` lines 143 to 173) and the constructors. After `norm` is true nothing writes `values`.
- Design: `norm.store(true, Release)` at the end of `normalize()`. A read does `if norm.load(Acquire)` and then reads `values` through one new accessor of `Spin` (`peek_unlocked`, an `unsafe fn`). Otherwise it takes the lock as today.
- This is one new `unsafe` accessor. Proof to write in the code doc and to test: (1) the only writers run before the Release store; (2) a debug assertion in every write path that `norm` is false; (3) a stress test with readers and a normalizer (the 2 s timeout style of card 104).
- The safe option costs memory: a frozen cell in each object (+24 bytes per object, FcnRcd 56 to 80, Record 48 to 72). Card 104 saw +2.14% peak RSS from 16 bytes in each shared list, so this option needs a memory run and probably fails the +2% limit.
- Target: the 7.3% + 1.9% + 2.3% (11.5%) at 8 threads.

D4. `normalize()` becomes safe for two threads (settles ST-0077).
- Today the sort loops take and drop the `values` lock for each element. Two threads that normalize the same open object can interleave. The probe of the reviewer shows a panic (`j - 1` with `j = 0`).
- The pool should not hit this: an object is shared across threads only after fingerprint has normalized it. But constants and cfg values are shared from the start and may still be open.
- Design: (1) normalize every constant and cfg value before the pool starts (the tag already freezes the evaluator tables; this extends it to values); (2) `normalize()` sorts a private copy and publishes it in one step under the lock, and checks `norm` again after it takes the lock; (3) `take_except` reads `is_normalized()` once per owner.
- Test first: the probe of the reviewer (two threads, one open shared domain, 3000 runs) must fail on today's code and pass on the new code.

### 2.7 What we expect, and what we do not know

- At 8 threads D2 and D3 target about 24% of the samples (12.4 + 7.3 + 1.9 + 2.3 = 23.9). That would take the 8-thread CPU per state from about x3.0 to about x2.3.
- The rest is not lock cost: `other` code is x2.3 slower per state at 8 threads while 8 independent processes are only x1.17. Clone and drop are x2.5 to x2.9. These look like shared cache lines (atomic reference counts on shared `Arc` cells, and data next to them), but this is a hypothesis.
- Not proven: that the pool can match the jar at 12 workers (3.84 s). At x2.3 the total CPU is about 49 s (2.3 x 29.3 us x 724 274 states), so the 8-thread wall is about 6 s at best, above the jar. To tie the jar the overhead must fall to about x1.6.
- So the work goes in stages, each with a measured gate: stage A (D4 and the constants, then the pool with its default knee), stage B (D2), stage C (D3). After each stage: wait share and CPU per state at 4, 8 and 12 threads, and a profile.
  A stage that moves nothing beyond the floor stops the card and goes to the owner.
- If the shared reference counts are the rest, the next step is a design change (borrow instead of clone in the evaluator, or a private copy of the evaluator tables per worker). That is a new decision for the owner, with numbers, not part of this card.

### 2.8 Memory budget

- D2: a few hundred slots. D3 (unsafe accessor): 0 bytes. D4: 0 bytes. The pool: +25 to +30 MB at 4 threads (RSS 128 MB against 102 MB at one thread, measured) and the same order at 12.
- One-worker path: unchanged code path (`-workers 1` uses `worker.rs`). Peak RSS within 2% of main is the check of criterion 5.

### 2.9 Fixtures first (T03)

1. Two threads normalize one open shared domain (ST-0077): fails today.
2. Reader threads and a normalizer on one object: readers never see a half-sorted `values`.
3. Intern: many threads read texts while one thread interns new names.
4. Verdict, distinct count, depth and trace length equal the jar at 2, 4 and 8 workers on the specs of the robust and liveness rulers; a printed trace is a valid behavior.
5. Same fingerprint inserted by two threads at once: one wins; the first error stops all threads.

### 2.10 For the owner

- D3 adds one `unsafe` accessor with a written proof. The safe option costs memory and probably breaks the +2% limit. I recommend the accessor, with the proof and the stress test. Say if you prefer to measure the safe option first.
- The card keeps the aim of the jar at 12 workers, but section 2.7 says it is not proven. I will stop at each stage gate and report.

## 3. Stage C: the unlocked read (D3), 2026-12-03

Implementation of D3, after the owner approved one `unsafe` accessor. Code only in this stage; the gate measurement comes when the machine is quiet.

### 3.1 The accessor

`tla-value/src/spin.rs`: `Spin::peek_unlocked(&self) -> &T`, `unsafe`, private to the crate. The contract is written on it: it is valid only when the owner of the `Spin` has stopped writing, which in `tla-value` means `is_normalized()` is true. `normalize` writes and then stores the mark with `Release`; a reader that loads the mark with `Acquire` sees the final values, and no thread writes them again.

### 3.2 The four sites

| File | Function | Rule |
|---|---|---|
| `record.rs` | `value_at`, `with_value`, `read_values` | peek when normalized, lock otherwise |
| `fcn_rcd.rs` | `raw_len`, `value_at`, `with_value`, `read_values` | same |
| `set_enum.rs` | `raw_len`, `raw_at`, `read_elems` | same |
| `set_enum.rs` | `member` → `search_final` | peek when normalized, `search` with the lock otherwise |

### 3.3 Why `member` may read unlocked, and `search` may not

`search` re-takes the lock at every read because comparing one element with `elem` can normalize **this same vector** (when `elem` is the set itself) and shrink it. That hazard exists only while the set is open.

A normalized set cannot be normalized again: `normalize` returns at its first line when the mark is on. So no comparison can write, and the slice can be read without a lock. `member` therefore chooses: normalized goes to `search_final(elems, elem, true)` over the unlocked slice; open keeps `search` with the lock.

This is the one place where the first draft of the design was wrong: the rule "never read a vector that a comparison can normalize" is true for the open case and false for the normalized one. The fixture `a_normalized_set_reads_its_elements_while_the_elements_lock_is_held` caught it.

### 3.4 Status

- `tla-intern`: nested-read fixture added (`a_read_that_interns_inside_sees_the_new_name`), 12 tests pass.
- `tla-value`: `pool_tests` — the record and function fixtures pass with the unlocked read; the set fixture passes after `search_final`.
- Not done: the `debug_assert!(!norm)` in the write paths, and the T04 pool-internal fixtures.

### 3.5 Gate: stage A against B+C (2026-12-03, 13:36 to 13:38)

Binary `tlc-A1` (stage A) against `target/release/tlc-rs` at `592b3b8` (stage A + B + C), `MCLamportMutex`, `-fp 0 -seed 1`, interleaved `a1, new, new, a1`. Load 6,3 to 5,9 (one minute), 11,9 to 16,1 (five minutes): about 50% idle.

| Workers | Stage A CPU s | B+C CPU s | Delta | Wall A | Wall B+C |
|---|---|---|---|---|---|
| 1 | 20,48 / 20,67 | 20,79 / 20,47 | **+0,2%** | 20,56 / 20,75 | 23,69 / 20,54 |
| 2 | 24,76 / 24,40 | 25,95 / 25,96 | **+5,6%** | 12,63 / 12,46 | 13,07 / 13,07 |
| 4 | 27,96 / 29,29 | 29,62 / 30,18 | **+4,5%** | 7,38 / 7,76 | 7,52 / 7,63 |

Totals equal in all twelve runs (2729079 / 724274). RSS 113 to 136 MB, equal inside each worker count.

**Verdict: B and C do not pay.** The unlocked read is neutral on one thread and costs 4,5% to 5,6% more CPU at 2 and 4 threads, because the `Acquire` load of the `norm` mark plus the branch replaces an uncontended compare-exchange and lands on the cache line that `normalize` writes. The wall does not move at any worker count.

That is the same conclusion the wait counts pointed to: 76% of the 8-thread cost is not lock cost. Removing the lock moves the contention to the mark, not away from the machine.

By the card rule, a stage that moves nothing beyond the floor stops the card and goes to the owner.


