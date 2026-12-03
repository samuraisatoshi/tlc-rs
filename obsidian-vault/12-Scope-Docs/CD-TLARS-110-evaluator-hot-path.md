---
card: CD-TLARS-110
epic: EP-TLARS-PERF2
sprint: SP-TLARS-081
status: stopped
tags:
    - desempenho
    - avaliador
    - medicao
---
# CD-TLARS-110: evaluator hot path, temporary value clones and drops

## Problem
- Card CD-TLARS-104 T01 falsified the read-borrow idea (note 2c2e5f7c). The value-read path is at most 13.2% of worker CPU.
- The same samples show where the CPU goes. The evaluator main function has 14.7-15.5% self time.
- Value drops outside value reads are 8.1-8.7%. Value clones outside value reads are 4.4-4.9%.
- Fingerprint is 5.3%. State lookup is 4.9-5.2%.

## Definitions (these fix the measurement)
- Run: MCLamportMutex, `-workers 1 -fp 0 -seed 1`, one binary, one run per sample.
- Sample: macOS `sample <pid> 17 1` taken 3 s after the start. The 1 means one stack read per millisecond. The window is 17 s.
- Worker samples: the count on the worker thread. The main thread waits in join and is not counted.
- Self time of a site: samples where the top frame of the worker thread is in the site. A site is one source line range in one function. The line comes from the call graph of `sample`.
- Share of worker CPU: site samples divided by worker samples.
- Run CPU: user plus sys seconds from `/usr/bin/time -p` of the same run.
- Distinct states: the count that the run prints (724,274 for this spec). Microseconds per distinct state = share x run CPU x 1,000,000 / distinct states.
- Change candidate: an edit with one reason, in one function or in one family of helpers. T01 lists at most 3 candidates, each with its sites, before any code is written.
- Removable sum of a candidate in one sample: the worker samples whose top frame is in its sites, plus the samples in the clone, drop, reference-count and allocator frames called from those sites (call-path attribution from the call graph of `sample`).
- CPU statistic: CPU per distinct state = process user+sys seconds of one run (`/usr/bin/time -p`) over the distinct states that the run prints. With `-workers 1` the main thread only waits in join, so process CPU is worker CPU. A ratio is new over old of this statistic.
- Noise floor (one estimator, one floor per spec): exactly 5 A/A pairs per spec, interleaved, never extended. The floor is the largest absolute deviation from 1 of the 5 pair ratios. It bounds one pair, so it is conservative for the median that is gated.
- A/B result: exactly 5 A/B pairs per spec, the order of old and new alternating. The result is the median of the 5 pair ratios. A change is kept on MCLamportMutex when the median is below 1 minus the floor of that spec.

- Ratio 1.29x: port user plus sys CPU (21.7-22.1 s in the T01 samples) divided by jar CPU (16.9 s, earlier run) on the same spec and options. Paired runs in T03 measure it again before and after.

## Toolchain
- rustc 1.97.1 (Homebrew) and rustfmt 1.9.0, as in AGENTS.md section 8.
- Profiling build: release profile with `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only` and `CARGO_PROFILE_RELEASE_STRIP=none`, in a target directory outside the repository. The shipped profile does not change.
- Samples are macOS only. The rulers run on macOS. A Linux check is out of scope.

## Boundaries
- In scope: the expression walk and the next-state walk of the tla-eval crate, and the Value helpers they call.
- Out of scope: value reads under select, the fingerprint algorithm, the state store layout (CD-TLARS-105), any compiled tier (CD-TLARS-107).
- Parity is the goal of the project (AGENTS.md section 1). The error text must be equal to the jar byte for byte. The rulers compare it.
- No new unsafe. The check: the diff has no added line with the word unsafe.
- Source files: the files that the diff touches stay at 540 lines or fewer. The check is `wc -l` on each of them.

## Tasks
- T01 line-level attribution: three samples, top 5 sites, note, verdict against the thresholds. No repository change.

- T02 hot-site change: only if the T01 verdict is go. One candidate at a time. Fixture first.
- T03 paired measurement and regression: at least 5 pairs, noise floor, the eleven rulers of staging, lesson note.

## Stop rules
- Step 1: for each candidate, take its smallest removable sum over the 3 samples. Drop the candidate when it is under 3% of worker samples.
- Step 2: for each sample, add the removable sums of the surviving candidates.
- Step 3: take the smallest of the three totals. It alone decides (no average).
- Total 10% or more: go to T02. Take the candidates one at a time, each with its own paired measurement.
- Total from 5% up to 10%: no code. Send the numbers to the owner.
- Total under 5%, or no candidate left: stop the card. Write the lesson.
- CPU guard on other specs: the paired runs cover MCLamportMutex and two more specs from the bench slices of perf_parallel.py, written in the note before the first code change. On each of the two, the median A/B ratio is at most 1 plus the floor of that spec. A ratio from 1 up to 1 plus the floor is noise and passes. A ratio above 1 plus the floor slows the spec: revert or restrict the change.


- Toolchain proof: `rustc --version` prints `rustc 1.97.1 (8bab26f4f 2026-07-14) (Homebrew)` and `rustfmt --version` prints `rustfmt 1.9.0` on this machine (2026-12-02).


## Parity and memory checks

- A characterization fixture passes on the unchanged binary and passes again after the change. It is not a fixture that fails first.
- A mutation run breaks the text on purpose. The fixture must fail. Then the break is reverted.
- The differential set is the eleven rulers of AGENTS.md section 3. They compare the output with the jar byte for byte. Each command and number goes into cardtask.validate.
- A drop is removed only by removing the temporary value. No arena keeps values. No leak. No mem::forget.
- Peak resident memory of a full MCLamportMutex run is read with `/usr/bin/time -l` (maximum resident set size). The after value is at most 2% above the before value.
- Self time is the time of a site without its callees. Share of worker CPU is that time over all worker samples. The two are not mixed: a site list gives the share.

## Result of T01 (2026-12-02): the card stops

- Three Time Profiler traces, one worker, MCLamportMutex. Worker samples 15346, 10369 and 12825.
- Outside value reads, the leaf cost is drop 12.1-12.9%, clone 5.8-6.2% and lock 1.6-1.9%. The total is 19.9-20.5%. It is spread over more than 100 call sites.
- The largest site is the end of eval_appl_impl (drop) at 1.62-1.66%, which is 0.50-0.51 us per distinct state.
- Step 1 of the rule: operator application (3.71-3.84%) survives. The next-state walk (2.92-3.19%) and the lookups (1.47-1.53%) are dropped. The Value helpers are not one mechanism.
- The removable total in the minimum sample is 3.71%. It is under 5%. By the rule the card stops. No code was written.
- Lesson: the clone and drop tax is a property of the Value ownership model. Local edits cannot remove it. Flat state (CD-TLARS-105) and a compiled tier (CD-TLARS-107) remove temporaries by design.
- Method: the `sample` tool shows an inlined body as one line. Use Instruments Time Profiler (xctrace), dsymutil and llvm-symbolizer with inlining. A one-worker profile cannot see cost that grows with threads: see the notes of CD-TLARS-104 (b679836e and a077c0bd).
- Session note of the result: bc199ba4-4467-4d59-a095-eb2c7e5b71cf.
