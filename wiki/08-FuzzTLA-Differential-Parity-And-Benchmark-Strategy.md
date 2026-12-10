# Chapter 8 — FuzzTLA Differential Parity and Benchmark Strategy

> **LLM Edition**: Read [`08-FuzzTLA-Differential-Parity-And-Benchmark-Strategy-LLM`](./08-FuzzTLA-Differential-Parity-And-Benchmark-Strategy-LLM) for the compact campaign contract.

> **Report status**: This page separates completed validation from planned work.
> It contains no private model data and no new performance measurements.

`tlc-rs` needs two independent evidence tracks. Differential fuzzing must test semantic parity. Fixed workloads must measure execution time and memory.

| Track | Primary question | Method | Public output |
| :--- | :--- | :--- | :--- |
| Differential parity | Do the checkers reach the same verdict? | FuzzTLA with a generic `tlc-rs` adapter | Triaged corpus and reduced cases |
| Performance | How much time and memory does each binary need? | Fixed specifications and repeated measurements | Time, peak RSS, and state counts |

---

## 1. Completed Validation

The completed evidence covers correctness, concurrency, and one public performance workload. The FuzzTLA pilot used a bundled TLC 1.8.0-SNAPSHOT. It did not use the separate Jar 1.8.0 reference. The performance evidence does not cover private models or energy use.

| Evidence | Scope | Result |
| :--- | :--- | :--- |
| `cli-check` | `295` corpus pairs against pinned `tla2tools.jar v1.7.4` | `295/295` equal |
| Official corpus action-parameter check | `293` cases with the option off and on | `293/293` equal |
| Action-parameter trace headers | Parameterized actions in the official corpus | `103` headers exercised |
| Official corpus worker check | Four workers against one worker | `293/293` equal |
| Workspace test suite | Serial execution | `exit=0` |
| Bounded FuzzTLA PBT pilot | `100` safety modules, one generation, generic adapter | `100/100` agreed, `0` crashes |
| Public performance pilot | `8` runs, two worker counts, two repetitions | `8/8` state-count parity |

The pinned reference for the `xtask` rulers remains `tla2tools.jar v1.7.4`, commit `5a47802`. FuzzTLA used its bundled `tla2tools 1.8.0-SNAPSHOT`. Treat these references separately.

PR `#32` contains the worker fixes. Commit `511cb64` fixes trace replay, global stop propagation, queue accounting, and initial diameter reporting.

---

## 2. What FuzzTLA Adds

[FuzzTLA](https://github.com/tlaplus/model-checker-hardening) generates typed intermediate representations and renders TLA+ modules. SANY must accept each module before checker execution.

The framework runs TLC and Apalache on the same input. It compares their verdicts. It can also run one additional generic checker. Campaigns mutate productive inputs and retain a resumable corpus.

FuzzTLA serves hardening, not controlled timing. A verdict corpus cannot establish a performance ratio.

The project already provides a preset for `tla-rs`. That project differs from `tlc-rs`. The `tlc-rs` integration needs its own generic configuration.

---

## 3. Generic `tlc-rs` Adapter

The [generic checker contract](https://tlaplus.github.io/model-checker-hardening/user/generic-checker/) accepts a command template and a compatibility mode. This configuration is a starting point for a pilot.

```toml
[generic]
name = "tlc-rs"
compatibility = "tlc"
executable = "/absolute/path/to/tlc-rs"
arguments = ["-workers", "1", "-config", "{config}", "{module}"]
fairness = false
properties = false
apalache = false

[workflow]
checkers = ["tlc", "generic"]

[workflow.generic]
timeout_sec = 30
max_heap_mb = 0
workers = 2
```

`compatibility = "tlc"` selects TLC verdict interpretation. FuzzTLA reads the standard state totals when the checker completes.

`max_heap_mb = 0` disables the systemd memory scope. macOS needs this setting because it has no systemd user manager.

The pilot starts with state invariants. A later phase can enable fairness and temporal properties.

Update the executable path for the local checkout. Initialize a new corpus after each FuzzTLA upgrade.

---

## 4. Pilot Campaign Plan

1. Build FuzzTLA with JDK 25 and Maven 3.9.10 or newer.
2. Configure the generic `tlc-rs` adapter and a fresh corpus.
3. Run a bounded pilot with a fixed seed and a short timeout.
4. Inspect every disagreement before increasing the campaign size.
5. Reproduce each candidate defect with the pinned Java reference.
6. Publish only reduced public specifications and complete commands.

Use this triage table for every candidate.

| Observation | Classification | Required action |
| :--- | :--- | :--- |
| Verdict mismatch | Candidate semantic defect | Reproduce with both checkers |
| Crash or fatal signal | Candidate robustness defect | Preserve the input and diagnostics |
| Timeout | Candidate performance or termination issue | Measure the reduced case separately |
| Parse rejection | Unsupported construct or parser gap | Classify the unsupported feature |
| State-count mismatch | Candidate search defect | Compare exit status and final totals |

Do not classify unsupported TLA+ constructs as soundness failures. Do not publish private specifications or private configurations.

---

## 5. Performance Benchmark Contract

Performance measurements need a separate harness. Use fixed inputs and one process at a time.

1. Select public specifications with stable state spaces.
2. Record the binary version, commit, configuration, and host details.
3. Run each candidate with four and eight workers.
4. Alternate the binary order across repeated executions.
5. Record wall time, peak RSS, generated states, distinct states, and exit status.
6. Confirm verdict parity before comparing performance.
7. Publish raw summaries and normalized results.

On macOS, `/usr/bin/time -l` reports wall time and peak RSS. Run at least two executions per configuration. Use more executions for noisy workloads.

Do not infer performance from FuzzTLA verdicts. Do not combine results from different hosts. Obtain authorization before measuring a private model.

---

## 6. Publication Gate

A public report must identify the measured artifact and the reference checker.

| Item | Required value |
| :--- | :--- |
| `tlc-rs` version and commit | Exact binary under test |
| Java reference | Exact JAR version and commit |
| Corpus | Public source and revision |
| Configuration | Worker count, timeout, and checker options |
| Results | Verdicts, state counts, time, and peak RSS |
| Limitations | Unsupported features and incomplete runs |

The report limits performance claims to the measured public workload. A larger temporal FuzzTLA campaign remains future work.

---

## 7. Bounded FuzzTLA Pilot Results

The pilot ran on 2026-12-10. It used FuzzTLA commit `ae70e39`, JDK 25.0.5.1, Maven 3.9.10, and `tlc-rs` commit `511cb64`.

| Setting | Value |
| :--- | :--- |
| Technique | Property-based testing, one generation |
| Checkers | FuzzTLA TLC and generic `tlc-rs` |
| TLC reference | `tla2tools 1.8.0-SNAPSHOT` from the FuzzTLA checkout |
| Entries | `100` admitted and `100` aggregated |
| Seeds | generator `7797994337480988312`, `tlc_fp` `110`, `tlc_seed` `-6540868126806750272` |
| Scope | State invariants only; `fairness = false`, `properties = false`, `apalache = false` |
| Generic invocation | One worker, `30 s` timeout, no memory limit |
| Campaign limit | Two concurrent jobs, generation size `100` |

The generic adapter used `compatibility = "tlc"` and `errors = "exact"`.

| Verdict | TLC | `tlc-rs` generic |
| :--- | :---: | :---: |
| Pass | `8` | `8` |
| Counterexample | `26` | `26` |
| Fail | `66` | `66` |
| Crash | `0` | `0` |

The `fail` rows are checker verdicts, not process crashes.

| Outcome | Result |
| :--- | :--- |
| Aggregated verdicts | `100` agree, `0` differ |
| Crashes and timeouts | `0` crashes, `0` timeouts |
| Triage | `0` `NEW`, `0` `STATE_COUNT` |
| Quality selection | `2` keep, `98` drop |
| Candidates filtered before checking | `23` |
| Elapsed run time | `13 s` |

The quality gate selected only two entries. Treat this pilot as a smoke test, not exhaustive coverage. FuzzTLA filtered 23 candidates before checking. The run did not check those candidates.

FuzzTLA's report records the checkout versions, not tool versions stored in the corpus. The same checkout generated this report after the run.

The campaign artifacts remain in the ignored workspace. They contain no private model data.

---

## 8. Public Performance Results

The performance pilot used `SapPricingBr27UfStCnae.tla` with `SapPricingBr27UfStCnae.cfg`. The model generated `8,964,432` states and `6,186,240` distinct states in every run.

The `tlc-rs` binary came from commit `511cb64`. Its SHA-256 is `5d130c1b46a5662a9ef7b01c13006bfc9ff71aa07c47836af7e14ff6353bcbef`.

The TLC artifact is FuzzTLA's `tla2tools 1.8.0-SNAPSHOT`, git revision `ee917f66ce5cd75fe18845f5fdd9aa0dbdf41e9c`. Java used Temurin 25.0.5.1 on AArch64. The Java classpath includes `apalache.jar` to supply `javax.mail`.

Each configuration ran twice. The binary order alternated. One process ran at a time. `/usr/bin/time -l` supplied wall time, CPU time, and peak RSS.

| Workers | Metric | `tlc-rs` | FuzzTLA TLC | Result |
| :---: | :--- | :---: | :---: | :--- |
| `4` | Wall time | `10.775 s` | `49.005 s` | `4.55x` faster |
| `4` | CPU time | `40.150 s` | `210.125 s` | `5.23x` less CPU |
| `4` | CPU utilization | `372.6%` | `428.8%` | Multi-core use |
| `4` | Peak RSS | `1313.8 MiB` | `3439.5 MiB` | `2.62x` less RAM |
| `8` | Wall time | `7.825 s` | `37.090 s` | `4.74x` faster |
| `8` | CPU time | `55.325 s` | `294.960 s` | `5.33x` less CPU |
| `8` | CPU utilization | `707.0%` | `795.3%` | Multi-core use |
| `8` | Peak RSS | `1314.3 MiB` | `4132.6 MiB` | `3.14x` less RAM |

Each value is the mean of two runs. CPU time is user plus system time. CPU utilization can exceed `100%` on multiple cores.

All eight runs exited `0`. Every run generated `8,964,432` states and found `6,186,240` distinct states. Every run left `0` states in the queue.

These results cover one public workload on one host. They do not establish performance for the private 45 M state model.