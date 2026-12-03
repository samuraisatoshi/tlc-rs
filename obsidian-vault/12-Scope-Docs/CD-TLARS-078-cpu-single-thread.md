# CD-TLARS-078: the single-thread CPU gap on graph loads

Card CD-TLARS-078, cardtask T01, sprint SP-TLARS-063. Branch `perf/CD-TLARS-078-single-thread`.
This note records one profile, three ranked proposals, and one change with its A/B.

## Problem

With one worker the port uses 1.36x the CPU of the jar on MCLamportMutex (2.7 M states) and 1.39x
on UploadPipeline (3.0 M states). On Goldbach N=600 it uses 0.86x. The gap is in the graph path.

## Profile (MCLamportMutex, N=3, 2,729,079 generated / 724,274 distinct, depth 61)

Build with debug symbols, start the load, attach `sample` to the worker:

```sh
CARGO_PROFILE_RELEASE_DEBUG=true cargo build --release -p tla-cli
./tlc-rs-debug -workers 1 -fp 0 -seed 1 -metadir states -config MCLamportMutex.cfg MCLamportMutex.tla &
/usr/bin/sample $PID 15 -file .oracle-out/prof-078/sample.txt
```

Run: 24.99 s wall, 22.64 s user, 0.07 s sys; output identical to the jar (724274 / depth 61).
`sample` took 21,152 samples: 10,633 are the main thread inside `__ulock_wait` (it waits in
`pthread_join`), and 10,519 are the search thread. The share is of those 10,519.

| entity (self time) | samples | share |
|---|---|---|
| `ToolInner::eval` | 2458 | 23.4% |
| `<Value as Clone>::clone` | 1231 | 11.7% |
| `Value::fingerprint_unguarded` | 1215 | 11.6% |
| `apply::select_one` closure | 928 | 8.8% |
| `ToolInner::lookup` | 661 | 6.3% |
| `Value::equals_unguarded` | 628 | 6.0% |
| `drop_glue<Value>` (tla-eval) | 562 | 5.3% |
| `_tlv_get_addr` (TLS lookup) | 533 | 5.1% |
| `drop_glue<Value>` (tla-value) | 396 | 3.8% |
| `eval_appl::apply_op_value` | 383 | 3.6% |
| `get_next_states_node` | 353 | 3.4% |
| `State::value_at` | 305 | 2.9% |
| `fingerprint::extend_string_value` | 293 | 2.8% |
| `lookup_in_state` | 292 | 2.8% |
| `apply_with` closure | 246 | 2.3% |

By subtree, `state_fingerprint` at the successor site is 1526 samples (14.5%): the per-successor
fingerprint is the largest single named unit. Clone plus drop of `Value` together are 2,189
samples (20.8%).

## The three proposals, ranked by gain and risk

1. **One recording check per eval node.** `ToolInner::eval` calls `callstack::guard`, `enter`
   and `refresh`; outside the re-execution each of the three reads `RECORDING_THREADS` (an atomic)
   and does nothing. Expected gain 2-4%, risk low: with a zero counter the path is identical.
   **Taken.**
2. **The liveness successor vector.** `NextAdapter::process` clones each in-model successor into
   `Vec<(Rc<StateMut>, u64)>` even when the model has no temporal property; the jar adds the state
   to `setOfStates` only with `checkLiveness` (`Worker.isSeenState:394`). Measured 0.994x median
   (0.997x minimum) against the baseline, below the 1.2% floor of that window: refused.
3. **The successor fingerprint's string path.** `extend_string_value` calls
   `tla_intern::with_text` (thread-local + `RefCell` + UTF-16 count) once per record field name and
   once per string value. Expected gain 3-5%, risk medium: it touches the interner and the error
   stack of a fingerprint failure. Not taken in this cardtask.

Measured and discarded: the linear `select_one` over list domains (8.8%) is the jar's own
algorithm (`FcnRcdValue.select:291`), so it is not a gap.

## The change

`tla-eval/src/tool/eval.rs`: one read of `callstack::recording_threads()` per node. When no thread
records (the normal search), `eval` goes straight to `eval_impl`; the frame, the error note and the
refresh stay for the recorded path only.

## A/B (5 repetitions, pattern `jar, base, novo, novo, base, jar`)

```sh
python3 xtask/generators/perf_parallel.py --only MCLamportMutex --workers 1 --runs 5 \
  --baseline tlc-rs-before --binary tlc-rs-guard --allow-load --json ab-guard-5.json
```

| engine | CPU s (median / min / spread) | wall s (median / min) | RSS MB | CPU/wall |
|---|---|---|---|---|
| jar | 16.85 / 16.58 / 3.16 | 12.02 / 11.71 | 995 | 1.40 |
| base | 23.64 / 23.05 / 2.22 | 23.77 / 23.15 | 109 | 0.99 |
| new | 22.77 / 22.30 / 3.14 | 22.84 / 22.38 | 109 | 1.00 |

- Load of the window: 3.9 to 29.0 on 12 cores (`uptime` 5.08 at the start). Intruders:
  BTLEServer ~99%, node, top, ollama.
- Noise floor of the cell (the two runs of the same binary in the same repetition): CPU 1.2%,
  wall 1.4%.
- **A/B new/base: CPU 0.963x by median, 0.967x by minimum** (−3.7% / −3.3%). Measurable: the
  effect is above 2x the floor.
- port/jar: CPU 1.35x (was 1.36x); wall 1.90x; distinct 724274 and depth 61 equal, full text equal.

## Gates at this HEAD

| ruler | result |
|---|---|
| `check-check` | 267/267 |
| `eval-check` | 297/297 + 1 excluded |
| `cli-check` | 295/295 + 87/0 directed cases + 294/294 decisions |
| `pcal-port` / `labels` / `ast-raw` / `gen` / `crc` | 89/89, 93/93, 89/89, 88/88, 10/10 |
| `robust-check` (27 specs, 29 recipes, 18 concurrent) | 699 cases, 668 equal, 3 different, 27 jar-fail, 1 timeout, 0 panics |
| `limits-check` | 18 scenarios, 12 equal, 6 port-only, 0 differences |
| `cargo test` / clippy `-D warnings` / `cargo fmt --all --check` | green |

The 3 robust differences are pre-existing: the before binary gives the same 3
(`DepthFirstTerminate#drop-token`, `DieHard#duplicate-line`,
`BidirectionalTransitions1#workers-4`), all outside the eval path.
