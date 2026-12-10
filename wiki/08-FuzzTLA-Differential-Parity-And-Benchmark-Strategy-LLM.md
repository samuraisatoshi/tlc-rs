# Chapter 8 — FuzzTLA Differential Parity and Benchmark Strategy (`08-FuzzTLA-Differential-Parity-And-Benchmark-Strategy-LLM`)
> **Human Edition**: [`08-FuzzTLA-Differential-Parity-And-Benchmark-Strategy`](./08-FuzzTLA-Differential-Parity-And-Benchmark-Strategy)
## 1. `5W2H` Context Header
```text
WHO=llm-agent
WHAT=FUZZTLA_DIFFERENTIAL_PARITY_AND_BENCHMARK_STRATEGY
WHEN=planning-checker-hardening-or-performance-validation
WHERE=wiki,FuzzTLA,generic-checker,target/release/tlc-rs
WHY=separate-semantic-parity-from-performance-evidence
HOW=run-generic-fuzztla-and-a-fixed-time-rss-harness
HOW_MUCH=official_cases=293,cli_pairs=295,parameter_headers=103,fuzztla_entries=100,fuzztla_disagreements=0,performance_runs=8
```
## 2. Evidence Boundary
| Evidence | Result | Limit |
| :--- | :--- | :--- |
| `cli-check` | `295/295` equal | Pinned Jar `v1.7.4`, commit `5a47802` |
| Action-parameter corpus | `293/293` equal | Option off versus on |
| Worker corpus | `293/293` equal | Four workers versus one |
| Parameterized trace headers | `103` exercised | Header parity only |
| Workspace tests | `exit=0` | Serial execution |
| FuzzTLA PBT pilot | `100/100` agree: `8` pass, `26` cex, `66` fail | One generation, safety only |
| FuzzTLA TLC reference | `1.8.0-SNAPSHOT` | Bundled checkout build |
| Pilot quality | `2` keep, `98` drop, `23` filtered | Smoke test only |
| Separate Jar 1.8.0, private 45M model | Not measured | No official 1.8.0 or private-model claim |
Pilot seeds: generator `7797994337480988312`, `tlc_fp` `110`, `tlc_seed` `-6540868126806750272`. FuzzTLA commit `ae70e39`; `tlc-rs` commit `511cb64`. The triager reported `0` `NEW`, `0` `STATE_COUNT`, and no timeouts.
PR `#32` contains commit `511cb64`. Its fixes cover worker replay, global stop, queue accounting, and initial diameter.
## 3. FuzzTLA Adapter Contract
FuzzTLA generates typed IR and TLA+ modules. SANY gates execution. TLC, Apalache, and one generic checker produce verdicts.
The existing `tla-rs` preset targets `fabracht/tla-rs`. It does not target this `tlc-rs` repository.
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
`max_heap_mb = 0` is required on macOS. Start with safety invariants. Enable fairness and temporal properties after triage.
## 4. Pilot and Triage
1. Build FuzzTLA with JDK 25 and Maven 3.9.10 or newer.
2. Initialize a fresh corpus, reproduce every candidate with pinned Java TLC, and publish reduced public cases.
| Observation | Classification |
| :--- | :--- |
| Verdict mismatch | Candidate semantic defect |
| Crash or fatal signal | Candidate robustness defect |
| Timeout | Performance or termination issue |
| Parse rejection | Unsupported construct or parser gap |
| State-count mismatch | Candidate search defect |
Do not classify unsupported constructs as soundness failures. Do not publish private specifications or configurations.
## 5. Performance Harness
Method: two repetitions, alternating order, one process at a time, `/usr/bin/time -l`.
| Workers | Metric | `tlc-rs` | FuzzTLA TLC | Result |
| :---: | :--- | :---: | :---: | :--- |
| `4` | Wall time | `10.775 s` | `49.005 s` | `4.55x` faster |
| `4` | CPU time | `40.150 s` | `210.125 s` | `5.23x` less CPU |
| `4` | Peak RSS | `1313.8 MiB` | `3439.5 MiB` | `2.62x` less RAM |
| `8` | Wall time | `7.825 s` | `37.090 s` | `4.74x` faster |
| `8` | CPU time | `55.325 s` | `294.960 s` | `5.33x` less CPU |
| `8` | Peak RSS | `1314.3 MiB` | `4132.6 MiB` | `3.14x` less RAM |
CPU utilization: `tlc-rs` `372.6%` / `707.0%`; TLC `428.8%` / `795.3%` for four / eight workers.
All runs exited `0` with `8,964,432` generated and `6,186,240` distinct states. Values are means of two runs. Do not combine hosts or infer private-model performance.
## 6. Mandatory Publication Invariants
1. Identify the exact binaries and Java reference. Publish public corpus, options, verdicts, and state counts.
2. Separate time and RSS evidence from verdict evidence. State unsupported features and incomplete runs. Keep private model data outside the report.