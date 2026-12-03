# CD-TLARS-077: the process partition cannot be exact

Card CD-TLARS-077, cardtask T01, sprint SP-TLARS-062. Branch `perf/CD-TLARS-077-processes`.
This note records one measurement and one decision: the design of the card does not work as written.

## Problem

The port runs on one core for any worker count. Measured: `CPU/wall` is 1.00 in all 9 cells
(CD-TLARS-076, and again below). The card asks for N child processes. Each child owns one
fingerprint partition `fp % N == i`. A successor in another partition is counted as generated and
is not explored. The parent sums the totals.

## Measurement 1: what the partition rule explores

Ruler: `xtask/generators/partition_loss.py`. It reads the `-dump dot` file of a complete one-worker
run of the port. For each N it computes the reachability of each partition: child `i` starts at the
initial states with `fp % N == i` and enters only states with `fp % N == i`. It also counts the
edges that cross a partition.

```sh
tlc-rs -workers 1 -fp 0 -seed 1 -dump dot graph -config <cfg> <module>
python3 xtask/generators/partition_loss.py graph.dot --workers 4 12
```

The dump counts depth from 0; the run summary counts from 1.

| load | states | N=4 sum of distinct | N=12 sum of distinct | depth N=4 | depth N=12 | cross edges N=4 |
|---|---|---|---|---|---|---|
| Goldbach (N=600) | 6.945 | 1 (0,0%) | 1 (0,0%) | 0 | 0 | 132.538 |
| UploadPipeline (4) | 608.256 | 2 (0,0%) | 1 (0,0%) | 1 | 0 | 2.216.360 |
| MCLamportMutex (3) | 724.274 | 1 (0,0%) | 1 (0,0%) | 0 | 0 | 1.828.663 |

The three loads have one initial state. Its successors belong to other partitions. No child
receives them, so each search stops at level 0 or 1. The merge would print 1 to 2 states where the
jar prints 6.945 to 724.274. This is not a small difference: the rule loses the whole graph.

The general case is the same. Child `i` reaches only the states whose path from the start stays
inside partition `i`. With a hash partition that path is short.

## Measurement 2: `fp % N` is not stable across processes

`Value::Model` enters the fingerprint by its interning number
(`tla-value/src/fingerprint.rs:39-42`). The table is `thread_local!`
(`tla-intern/src/lib.rs:41-43`). Two processes that intern the same names in different orders give
different fingerprints for the same state. The test
`a_model_value_enters_by_its_interning_number_and_not_by_its_name`
(`tla-value/src/fingerprint.rs:230`) proves this. So `fp % N` names different partitions in
different children. A child can drop a state that another child also drops. UploadPipeline has
model values (`Uploads = {u1, u2, u3, u4}`).

A partitioned run needs a canonical interner first: a server in the parent, or a table on disk. The
thread design of CD-TLARS-076 met the same wall (`tla-intern`, decision D20). The process route does
not remove the wall; it moves it.

## Measurement 3: the cost of an exact design

The same ruler counts the states that a correct exchange must move: the edge that discovers each
state, when it crosses a partition.

| load | N=4 states to transfer | N=4 text volume | N=12 states to transfer |
|---|---|---|---|
| Goldbach | 5.226 | 0,2 MB | 6.396 |
| UploadPipeline | 443.035 | 135,3 MB | 553.405 |
| MCLamportMutex | 542.698 | 222,8 MB | 663.673 |

The port has no binary form for `Value`. Text is too slow to re-parse (millions of states). The
trace `predecessor` is a `loc` in one log; across processes it must become a fingerprint.

## The baseline, measured today

`perf_parallel.py`, 5 repetitions, interleaved `jar, port, port, jar`, load 3,7..12,3. CPU in
seconds (median, minimum, spread), wall in seconds (median). Noise floor: CPU 0,3..0,9%, wall
0,4..1,4%.

| load | w | port CPU | port wall | port CPU/wall | jar CPU/wall | port/jar CPU | port/jar wall |
|---|---|---|---|---|---|---|---|
| MCLamportMutex | 1 | 22,77 (22,70/0,23) | 22,81 | 1,00 | 1,41 | 1,35x | 1,91x |
| MCLamportMutex | 4 | 23,02 (22,80/0,43) | 23,07 | 1,00 | 4,31 | 1,21x | 5,23x |
| MCLamportMutex | 12 | 23,16 (22,93/0,52) | 23,20 | 1,00 | 5,72 | 0,89x | 5,10x |
| UploadPipeline | 1 | 16,24 (16,20/0,21) | 16,28 | 1,00 | 1,34 | 1,38x | 1,85x |
| UploadPipeline | 4 | 16,21 (16,17/0,11) | 16,25 | 1,00 | 3,88 | 1,22x | 4,73x |
| UploadPipeline | 12 | 16,24 (16,20/0,11) | 16,27 | 1,00 | 4,83 | 0,89x | 4,31x |
| Goldbach | 1 | 19,06 (19,01/0,21) | 19,11 | 1,00 | 1,04 | 0,86x | 0,90x |
| Goldbach | 4 | 18,98 (18,93/0,14) | 19,02 | 1,00 | 3,74 | 0,84x | 3,16x |
| Goldbach | 12 | 19,02 (18,94/0,26) | 19,06 | 1,00 | 7,81 | 0,69x | 5,41x |

The port gives 1,00 CPU/wall in all 9 cells. The wall clock of the port does not move from w=1 to
w=12 (22,81 to 23,20 s; 16,28 to 16,27 s; 19,11 to 19,06 s). The effect of `-workers` on the port is
zero, and it is larger than the noise floor.

## Decision

The card, as written, cannot meet its own acceptance ("N workers match the jar on verdict, totals
and depth"). Cause 1 loses the graph. Cause 2 breaks the partition. Both must be fixed first.

Recommended route: the thread design of CD-TLARS-076 (`Rc`→`Arc`, design points A to E). One
address space keeps the graph, the queue, the trace and the interner. No state codec, no exchange.
Cost: 478 `Rc` sites and 3-6% CPU at w=1, gated by `perf_ruler.py` at 3%.

Process route, if it must be processes: add (a) a canonical interner, (b) a binary `Value` codec,
(c) a per-owner exchange with a termination protocol, (d) a trace chain by fingerprint. Measured
volume above. That is two to three cards, not one.

## Refused flags (proposed, not implemented)

A partitioned run cannot keep the flags below. Refuse each one with code 2 and a clear message.

| flag | reason |
|---|---|
| `-dfid N` | the jar refuses N>1 already (`run.rs:302`); depth-first has no level frontier |
| `-simulate` | another engine, no state space to partition |
| `-recover <dir>` | a point is a full-run trace; a child cannot resume another partition |
| `-checkpoint N` | one point file in trace order; N children would write partial points |
| `-dump` | one file in trace order; N children interleave it |
| `-userFile` | `TLC.Print` order across processes is not deterministic |
| `-coverage` | the table is per action over the whole run and has no merge yet |
| `-continue` | the error trace comes from one child; no order for N traces |
| `--tlcrs-history` | one recorder per run |
| liveness (`SPECIFICATION` with temporals) | the graph must be in one place |
| `--tlcrs-max-memory` | the limit is per process; the sum is not the limit |

## What stays green

No product code changed. `cargo fmt --all --check`, clippy and the tests are the ones of v0.1.7
(`cf113ec`). The only new files are the ruler and this note.

## Next step

1. Decide the route. Recommendation: threads (CD-TLARS-076 design), not processes.
2. Open a card for the canonical interner. It blocks both routes, and it has its own measurement:
   the `tla-intern` snapshot against the jar.
3. After that, the parallel search, with `perf_parallel.py` and `perf_ruler.py` as the rulers.
