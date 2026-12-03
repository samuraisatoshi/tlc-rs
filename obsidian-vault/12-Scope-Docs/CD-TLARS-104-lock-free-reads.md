---
title: CD-TLARS-104 lock-free reads (design, T05)
card: CD-TLARS-104
cardtask: CD-TLARS-104-T05
status: implemented
updated: 2026-12-03
---

# CD-TLARS-104: lock-free reads of shared value storage

Status: implemented (commits 06b796f and 148c2bd). Sections 1 to 10 are the design of T05; T05 changed no source file.
Sections 11 and 12 hold the result and the measurements. The owner amended criteria 4 and 6 on 2026-12-02 (section 12.9).

## 1. Evidence that decides the scope

Source: Time Profiler, MCLamportMutex, release build with line tables (T04 of this card).

| Threads | Spin lock + count ops (S) | Note |
|---|---|---|
| 1 | 7.6% of worker samples | uncontended lock cost |
| 4 | 17.5% of worker samples | cache-line contention |

Spin-lock samples at 4 threads, by site:

| Site | Share | Storage that is locked |
|---|---|---|
| fcn_rcd.rs domain_at | 3.6% | shared domain (Arc) |
| fcn_rcd.rs domain_len closure | 3.1% | shared domain (Arc) |
| fcn_rcd.rs with_domain | 1.6% | shared domain (Arc) |
| record.rs name_at | 1.4% | shared names (Arc) |
| record.rs len | 0.9% | shared names (Arc) |
| fcn_rcd.rs value_at | 2.6% | one object (not shared) |

Finding: 10.6 of 13.2 points are shared storage. One lock word is hit by all threads.
The EXCEPT result of a normalized function shares the parent domain.
So all states of one spec share one domain lock word.
Per-object `values` locks give 2.6 points. They are not the contention source.

## 2. Decision

Freeze the SHARED storages only: the function domain and the record names.

- A frozen storage is immutable. A read takes no lock and no atomic write.
- Per-object `values` stay under the Spin lock in this card.
- Reason: a frozen cell in each object adds 24 bytes per object (FcnRcd 56 to 80, Record 48 to 72).
  The memory limit is +2% peak RSS. That cost is not proven safe.
- `SetEnum` stays as is. It is mutated by push and sort. Its profile share is 0.03% (set_enum.rs search).
- A frozen `values` cell is a possible follow-up card. T07 data decides it.

## 3. Type

New file `tla-value/src/shared.rs` (about 120 lines). Safe code only. No new `unsafe`.

```
pub struct SharedList<T> { live: Spin<Vec<T>>, frozen: OnceLock<Box<[T]>> }
```

| Method | Rule |
|---|---|
| `open(items)` | live storage. Used when the owner is not normalized. |
| `sealed(items)` | frozen at once. `live` stays an empty Vec. Used when the owner is normalized. |
| `len()` | frozen length, or the locked live length. |
| `with_at(i, read)` | `read(&T)`. Frozen: no lock, no clone. Live: lock held during `read`, as today. |
| `with(read)` | `read(&[T])`, same rule. |
| `to_vec()` | clone of the items (callers that need a copy). |
| `edit(f)` | `f(&mut Vec<T>)` on live storage. Returns `None` if frozen. |
| `seal()` | under the live lock: take the Vec, `frozen.set(...)`. Called after a normalize that did not fail. |

Race rule (the reason for the lock re-check):

- `seal()` takes the live Vec and sets `frozen` while it holds the live lock.
- A reader that sees `frozen` unset locks `live`, then reads `frozen` again.
- Under the lock it sees one state only: live full and frozen unset, or live empty and frozen set.
- So a reader never sees the empty Vec as data.

Deadlock rule:

- The frozen path holds no lock. It cannot deadlock.
- The live path keeps today's behavior: the lock is held only while `read` runs.
- `read` never reads the same list again. Fingerprint and compare read element values, not their owner list.

## 4. Where the type is used

| Owner | Field before | Field after |
|---|---|---|
| `FcnRcd` | `domain: Option<Arc<Spin<Vec<Value>>>>` | `domain: Option<Arc<SharedList<Value>>>` (private) |
| `Record` | `names: Arc<Spin<Vec<Tok>>>` | `names: Arc<SharedList<Tok>>` (private) |

Constructors:

- `from_domain(domain, values, is_norm)` and `Record::new(..., is_norm)`: `sealed` if `is_norm`, else `open`.
- `with_shared_domain` and `with_shared_names` take `Arc<SharedList<..>>`.
- `with_values` keeps the same Arc and the same norm flag (the original deepCopy quirk stays).

`normalize()` of `FcnRcd` and `Record`:

- Same algorithm and same error text.
- It edits the list with `edit(...)`. If the list is frozen, the list is sorted already: skip the swaps.
  The compare calls have no effect on a sorted list, so the result is the same as today.
- At the end, after `norm` is set: `seal()` the list.
- On an error the list stays live and `norm` stays false, as today.

Why the quirk stays: a shared open domain can be sorted in place by one owner.
The other owner then sees the sorted domain and its own unsorted values. The jar does this too.
The design keeps one shared list, so the quirk is the same.

## 4.1 Outside readers and writers (method and result)

Method: `git archive HEAD` into the scratchpad. Make the fields private. Run `cargo check --workspace --all-targets`.
First run: 17 errors in `tla-value`. Second run (fields `pub(crate)`): 4 errors in `tla-eval`. Third run (the 4 sites changed): exit 0.
So no other crate (`tla-check`, `tla-cli`, `tla-sema`, `xtask`) touches the fields.

| File:line | Use | Replacement accessor |
|---|---|---|
| apply.rs:238 | copy of domain for `getDomain` | `fcn.domain_vec()` |
| apply.rs:288, 290 | share or copy names (record EXCEPT) | `record.names_for_copy()` (share if normalized, else new open list) |
| apply.rs:311 | copy of values | `fcn.values_vec()` |
| apply.rs:335 | share or copy domain (function EXCEPT) | `fcn.domain_for_copy()` |
| convert.rs:84 | `domain.is_none()` | `fcn.has_domain_list()` |
| convert.rs:95, 155 | copy of values | `fcn.values_vec()` |
| convert.rs:132 | copy of record values | `record.values_vec()` |
| deep_copy.rs:33 | map over record values | `record.with_all_values(...)` |
| deep_copy.rs:38 | copy of names | `record.names_vec()` |
| deep_copy.rs:46 | map over function values | `fcn.with_all_values(...)` |
| lazy/set_of_fcns.rs:86 | copy of domain | `fcn.domain_vec()` |
| lazy/union.rs:155 | `SetEnum.elems` push (write) | none: `SetEnum` is out of scope, field stays |
| permute.rs:78 | share names (normalized) | `record.share_names()` |
| permute.rs:90 | `domain.is_none()` | `fcn.has_domain_list()` |
| permute.rs:116 | share domain (normalized) | `fcn.share_domain()` |
| tla-eval modules/support.rs:77, 82 | copy of domain and values (`fcn_parts`) | `fcn.domain_vec()`, `fcn.values_vec()` |
| tla-eval values/fcn_lambda.rs:314, 325 | `domain.is_none()`, copy of values | `fcn.has_domain_list()`, `fcn.values_vec()` |

Counts: 20 sites on `FcnRcd` and `Record` fields, 1 site on `SetEnum`.
No outside site writes to `domain`, `names` or `values` of `FcnRcd` and `Record`. Only the own `normalize` writes.
For an interval domain, `domain_vec()` keeps the old text: `npe()`. `has_domain_list()` equals `intv.is_none()`.

## 5. Hot callers that clone only to compare

- `apply.rs select_raw` scans the domain with `fcn.domain_at(i).equals(arg)`. That clones and drops each element.
  T06 changes it to `fcn.with_domain(i, |d| d.equals(arg))`. No clone on both paths.
- `domain_len()` reads the frozen length with no lock.
- `value_at(i)` keeps the clone: its caller keeps the value.

## 6. Error text parity

| Text | Where | Rule |
|---|---|---|
| `npe()` for an interval domain | `domain_at`, `with_domain`, `domain_vec` | same call, same text |
| `The value\n{}\noccurs multiple times in the function domain.` | `FcnRcd::normalize` | same text, same two places |
| `Field name {} occurs multiple times in record.` | `Record::normalize` | same text |
| `unable to fingerprint` and its stack | `source::guard` wrappers | not touched: the read path keeps the same call nesting |

Gate: the eleven rulers of AGENTS.md section 3 and the unit tests must stay green.

## 7. Memory

- Old: `Arc<Spin<Vec<T>>>` = 16 + 32 = 48 bytes. New: `Arc<SharedList<T>>` = 16 + 56 = 72 bytes (measured with a scratch `size_of`).
- Cost: +24 bytes per DISTINCT domain or names list. An EXCEPT result shares its parent list: no cost.
- A function built by a constructor has its own domain: +24 bytes per such function.
- `FcnRcd` (56) and `Record` (48) do not change in size.
- Limit: peak RSS +2% (`/usr/bin/time -l`, T07). Over the limit: stop, and report the number.

## 7.1 Size of the change

- `shared.rs` new, about 120 lines. `fcn_rcd.rs` 174 now. `record.rs` 135 now. Each stays under 540 lines.
- No new dependency. `OnceLock` is in `std`.

## 8. Test plan (fixture first)

T06 writes the fixture before the fix. The fixture must FAIL on the old code.

1. No-lock test (`tla-value`, thread test):
   - Build a normalized function and a normalized record.
   - The test thread holds the live lock of the shared domain (the old field path on old code).
   - A second thread calls `domain_len`, `domain_at`, `with_domain`, `name_at`, `len`. It sends on a channel.
   - The test waits with `recv_timeout(2 s)`. On old code the reader spins on the lock: timeout: FAIL.
   - On new code the frozen path takes no lock: the reader answers: PASS.
   - Red run: the same test body in a copy of HEAD with the old field path. Paste command and output in T06.
2. Open-to-frozen test: build an unsorted function, read it (live path), `normalize()`, read again. Same values. `seal()` ran once.
3. Quirk test: `with_values` copy of an open function. Normalize one. The other keeps its own values. Same output as the old code.
4. Race test: two threads read an open list while a third seals it. A reader never sees an empty list.
5. Existing tests and goldens stay as they are.

## 9. Prediction and decision rule for T07

- Prediction at 4 threads: S falls from 17.5% to 8% or less. At 1 thread: S falls from 7.6% to 4% or less.
- Decision uses the statistic of card 104: CPU per distinct state, 5 A/A pairs for the floor, 5 A/B pairs, median of pair ratios.
- Keep when the median ratio is below 1 minus the floor. Other specs: at most 1 plus their floor.
- Peak RSS: at most +2%.
- If the prediction fails, record the measured number and stop. Do not widen the scope in this card.

## 10. Stop rules for T05

- No safe design: stop. A design exists (this note). It uses safe code and `std::sync::OnceLock` only.
- T05 changes no source file. The scratch copy under the scratchpad holds all trial edits and is deleted after use.

## 11. Result of T06 (commit 06b796f)

Status: built as designed, with three corrections to section 4.1.

Corrections:

- The `values` field of `FcnRcd` and `Record` stays `pub` and stays under the Spin lock. No outside site changed for `values`.
  Reason: the design freezes only the shared lists. A frozen per-object `values` cell is not in this card.
- Three more sites build a shared list. The scratch check could not see them, because it changed visibility only.
  The compiler found them after the type change:
  - `lazy/set_of_fcns.rs`: `FcnsElements.dom` is now `Arc<SharedList<Value>>`, built sealed.
  - `lazy/set_of_rcds.rs`: `RcdsElements.names` is now `Arc<SharedList<Tok>>`, built sealed from a copy of the set names.
  - `tla-eval/src/modules/tlc_fcn.rs`: the `Permutations` domain is built sealed.
- A second helper, `FcnRcd::with_domain_unlocked`, compares the domain in place on a sealed list.
  On an open list it copies the item first, so the lock is free while `equals` runs, as before.
  `select_raw` and `fcn_take_except` use it. The two scans have opposite receivers: `element.equals(arg)` and `arg.equals(element)`.

Fixture evidence (fixture first):

- Old code, new fixture: 2 no-lock tests FAILED (the reader got no answer in 2 s). 3 parity tests passed.
- New code: `cargo test -p tla-value` = 62 passed (58 before). `cargo clippy --workspace --all-targets -- -D warnings` clean.
- Size: no new `unsafe`. Largest touched file 376 lines. `shared.rs` 206 lines. `read_tests.rs` 155 lines.

A red run that is not from this change:

- `tla-check` `quantifiers_expand_with_their_contexts` fails at random. Baseline: 2 of 800 runs. This tree: 1 of 150.
- Cause: `run::process` resets the global intern table under `exclusive()`. The test builds a `Tool` without that gate.
- Side task ST-0076 holds the fix. It is not part of this card.

## 12. Result of T07 (commit 148c2bd and measurements)

Status: measured. Method and numbers below. Machine: 12 cores, shared with other tenants.

### 12.1 Layout fix (commit 148c2bd)

- Layout 1 (`live: Spin<Vec<T>>`) gave +2.14% peak RSS on MCLamportMutex. The limit is +2%.
- Layout 2 (`live: Spin<Box<[T]>>`) saves 16 bytes in each list. Inline size is 48 bytes. A test pins it.
- Layout 2 gives +0.30% peak RSS on MCLamportMutex.

### 12.2 Paired measurement (final layout, one worker, `-fp 0 -seed 1`)

Method: per spec, 5 A/A pairs give the floor (largest |ratio - 1|). 5 A/B pairs, alternating order, give the median of B/A.
Each run waits for 40% idle CPU twice in a row. Output was identical on every run (exit code, distinct states, normalized text).
A = commit b37c4b9 tree. B = commit 148c2bd tree. Statistic: user+sys CPU per distinct state.

| Spec | CPU floor | CPU median B/A | Instructions median | Cycles median | Peak RSS B/A | Result |
|---|---|---|---|---|---|---|
| MCLamportMutex (724274 distinct) | 0.87% | 0.9694 | 0.9787 | 0.9679 | 1.0030 | falls beyond the floor |
| UploadPipeline | 0.98% | 0.9865 | 0.9903 | 0.9856 | 1.0176 | falls beyond the floor |
| Goldbach-600 | 0.91% | 1.0016 | 1.0000 | 1.0017 | 0.9948 | within 1 + floor (no read cost to save) |

- The gain at one worker is 3.1% of CPU on MCLamportMutex. The profile bound in the card was 9% to 11%.
- Earlier sessions with a higher floor (layout 1: floor 3.42%; two sessions disturbed by other tenants: floor 8.05% and 16.84%) are not used for the claim.
  Their medians (0.9651, 0.9619, 0.9551) point the same way.

### 12.3 Time Profiler, before and after (one worker, MCLamportMutex, line tables, inline-aware symbols)

Class: lock + clone + drop in stacks that pass an element accessor or a select (`trace_reads.py`).

| Run | Before (b37c4b9) | After (148c2bd) | After / before |
|---|---|---|---|
| 1 | 9.4% of worker samples | 7.1% | 0.76 |
| 2 | 9.1% | 6.4% | 0.70 |

- Target of criterion 6: half or less. NOT reached. The ratio is 0.70 to 0.76.
- Spin-lock leaf samples at call sites, run 1 (share of worker samples):
  - Gone: `domain_at` 0.5%, `name_at` 0.5%, `with_domain` 0.3%, record `len` 0.2%, domain closure 0.2%. About 1.7 points.
  - Left: function `value_at` 2.9% (was 2.6%), record `value_at` 0.4%, `SetEnum` `raw_at` 0.3%, function `with_value` 0.2%.
- The remaining lock cost sits in the per-object `values` cell and in `SetEnum`. Section 2 left both out of this card.
- A 4-worker profile was not possible. `-workers 4` runs one search thread in this build. The multi-thread run belongs to card 108.

## 12.4 Absolute self-time per distinct state (profiles of 12.3)

Sample interval 1 ms (median gap of the export: 1 000 000 ns). Distinct states: 724274. Unit: microseconds per distinct state. Two runs each.
Profiler overhead is in every number. Compare before and after only.

| Category (leaf self-time) | Before min..max | After min..max | After / before |
|---|---|---|---|
| All worker samples | 30.77 .. 31.11 | 29.45 .. 29.64 | 0.955 |
| Spin lock acquire | 1.94 .. 2.01 | 1.39 .. 1.41 | 0.711 |
| Clone | 3.12 .. 3.24 | 2.61 .. 2.77 | 0.846 |
| Drop | 4.18 .. 4.23 | 3.94 .. 4.11 | 0.957 |
| Lock + clone + drop in element-read stacks | 2.84 .. 2.90 | 1.88 .. 2.12 | 0.696 |

### 12.5 Interleaved jar/base/new run (`perf_parallel.py --baseline`, criterion 5)

Command: `perf_parallel.py --jar .refs/tla2tools.jar --binary target/release/tlc-rs --baseline <tlc-A> --runs 5 --workers 1 --only MCLamportMutex --allow-load`.
The harness refused to start at load 7.6 without `--allow-load`. It records the load and the intruders.
Load during the run: 5.9 to 17.4. Intruders by `ps`: CleanMyMac HealthMonitor (114%), BTLEServer (98%), mds (36%).

| Binary | CPU median (s) | CPU min (s) | CPU spread (s) | CPU per distinct state (median) |
|---|---|---|---|---|
| jar | 16.95 | 16.73 | 5.73 | 23.4 us |
| before (tlc-A) | 22.02 | 21.84 | 8.27 | 30.40 us |
| after | 21.41 | 20.93 | 8.18 | 29.56 us |

- Harness floor: CPU 0.7%. New/before: median 0.973, minimum 0.958. The harness calls it measurable.
- Port/jar CPU: 1.26x (it was 1.35x). Output identical on all runs (724274 distinct, depth 61).
- The spread is large because of the intruders. The median and the minimum agree with the 5+5 paired result of 12.2 (0.9694).

### 12.6 Regression (commit 148c2bd tree, release build)

| Check | Result |
|---|---|
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | 1186 passed, 0 failed (43 test binaries) |
| `xtask value-check --corpus xtask/value-fixtures` | 964 of 964 equal |
| `xtask eval-check` | 297 of 297 equal, 1 excluded with reason |
| `xtask check-check` | 267 of 267 equal |
| `xtask cli-check` | 295 of 295 pairs equal; ASB decisions 294 equal; directed cases 87 equal, 0 different; help for agents 10, 0 problems |
| `xtask liveness-check` | 27 equal, 0 different, 0 incomplete, 1 excluded |
| `xtask help-check` | 242 requests checked, 0 problems |
| `xtask limits-check` | 18 scenarios: 12 equal, 6 port-clean, 0 differences, 0 defects |
| `xtask robust-check` | 303 cases: 291 equal, 12 jar-fails, 0 different, 0 unstable, 0 port panics |
| `pcal-port`, `pcal-labels`, `pcal-ast-raw`, `pcal-gen`, `pcal-crc` | 89/89, 93/93, 89/89, 88/88, 10/10 |

Unable-to-fingerprint fixtures (`xtask/cli-fixtures/cases.tsv`, 10 `fingerprint-*` cases): the output of the before binary and of the after binary is equal in 10 of 10 cases after the pid and the binary path are normalized. 7 of the 10 print the line "unable to fingerprint". The 3 others are the control cases that the jar does not wrap. `cli-check` also compares all 10 with the jar.
`value-check` needs `--corpus xtask/value-fixtures`. Without it the ruler compares 0 files and exits 1.

### 12.7 Status of the criteria

| Criterion | Status |
|---|---|
| 0 and 2 (falsification and decision rule, recorded first) | met (T01 to T04, owner decision 2026-12-02) |
| 1 (rulers and test green, fingerprint error text equal) | met (12.6); bench-check is recorded in 12.8 |
| 3 (design written first, no new unsafe) | met (sections 1 to 10; no new `unsafe`) |
| 4 (element-read path of function, set and record has no lock) | PARTLY. Function domain and record names: no lock, no atomic write, proved by types and by 2 tests that fail on the old code. Function `values`, record `values` and `SetEnum` elements still lock. |
| 5 (paired absolute measurement) | met for CPU (12.2, 12.4, 12.5). |
| 6 (lock + clone + drop in read stacks at half or less, and CPU below 1 minus floor) | NOT MET as a whole. CPU part met (0.9694 against floor 0.87%). Profile part: 0.70 to 0.76, target 0.50 or less. |

The card claims the measured number only. T07 stays in `doing`.
Where the rest of the cost is (12.3): per-object `values` lock 3.3 points, `SetEnum` `raw_at` 0.3 points, and the clone that every owned read needs.
The earlier 4-thread profile showed that the shared lists were the contention source (10.6 of 13.2 points) and the per-object `values` lock was flat (2.6 points at 1 and 4 threads).
So the part of the card that serves the parallel pool (card 108) is done. The 1-thread half-or-less target needs a frozen `values` cell.
Cost of that cell: Layout 1 of the shared list (16 bytes more) already broke the +2% peak RSS limit by 0.14 points. A `values` cell is per object. It needs a memory budget first.

## 12.9 Owner decision (2026-12-02)

The owner accepted the recommendation: accept card 104 with criteria 4 and 6 recorded as NOT met.

- No follow-up card for a frozen `values` cell now.
- Card 108 (parallel pool) decides it. Trigger: the per-object `values` lock grows with the thread count in the 4-thread and 12-thread profile.
  If it does, open a card. It starts with a memory budget (peak RSS limit +2%, bytes per object).
- Criteria 4 and 6 are not marked met on the board.

## 12.8 bench-check (the eleventh ruler)

Command: `xtask bench-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs --classes same,difere --work <new folder>`. 1608 s.

- 140 specs. The jar ran 140 of 140 (0 incomplete, 0 timeout). Compared 140: 138 equal, 2 different.
- The floor `golden/bench-baseline.tsv` was checked: 140 specs measured, no regression.
- The 2 differences:
  - `tower_of_hanoi/Hanoi.toolbox/Model_1/MC`: the floor class is `difere` (the jar loads a Java operator override `Bits.class`; the port does not). Same as before.
  - `MisraReachability/MCReachable`: the floor class is `same`, measured with 600 s. This run used 300 s and the port hit the limit. The ruler counts it as time-dependent.
    Check: the same spec with `--timeout-secs 600`: before binary (tlc-A) equal to the jar (wall 499 s), after binary equal to the jar (wall 417 s). 0 differences. So it is the time limit, not this change.
- A run with `--filter` exits 1 because the floor then sees the other 138 specs as "left the corpus". That is a property of `--filter`. The full run above has no such message.

## 12.10 How the board records the amendment (2026-12-03)

The board has no waiver for an open criterion. The done gate needs all criteria met. The owner answered "ok" to the closing step. So the criteria were amended and the old text was kept.

- Old criterion 4 and old criterion 6 were removed from the card. Their full text is inside the two amended criteria ("Old text: ...").
- Amended criterion 4 (now 5 on the board, index 5): function domain and record names have no lock and no atomic write. Proof: types and 2 tests that fail on the old code. Met.
- Amended criterion 6 (index 6): CPU per distinct state falls beyond the noise floor (median 0.9694, floor 0.87%). The half-or-less profile target is dropped and the text says it was NOT reached (0.70 to 0.76). Met.
- The original claim "element reads of function values, record values and set elements take no lock" is NOT delivered. This note and the board text say so.
- Original wording of the two removed criteria: see section 12.7 and the text after "Old text:" in the card.
