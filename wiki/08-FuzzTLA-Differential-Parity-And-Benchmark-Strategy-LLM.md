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
HOW_MUCH=official_cases=293,cli_pairs=295,parameter_headers=103,fuzztla_entries=100,fuzztla_disagreements=0,performance_runs=0
```
## 2. Evidence Boundary
| Evidence | Result | Limit |
| :--- | :--- | :--- |
| `cli-check` | `295/295` equal | Pinned Jar `v1.7.4`, commit `5a47802` |
| Action-parameter corpus | `293/293` equal | Option off versus on |
| Worker corpus | `293/293` equal | Four workers versus one |
| Parameterized trace headers | `103` exercised | Header parity only |
| Workspace tests | `exit=0` | Serial execution |
| FuzzTLA PBT pilot | `100/100` agree, `0` crashes | One generation, safety only |
| FuzzTLA TLC reference | `1.8.0-SNAPSHOT` | Bundled checkout build |
| Pilot verdicts | `8` pass, `26` cex, `66` fail | Both checkers identical |
| Pilot quality | `2` keep, `98` drop, `23` filtered | Smoke test only |
| Separate Jar 1.8.0, time, RSS | Not measured | No official 1.8.0 or performance claim |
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
2. Initialize a fresh corpus with the generic adapter and a fixed seed.
3. Reproduce every candidate with pinned Java TLC.
4. Publish only reduced public cases and commands.
| Observation | Classification |
| :--- | :--- |
| Verdict mismatch | Candidate semantic defect |
| Crash or fatal signal | Candidate robustness defect |
| Timeout | Performance or termination issue |
| Parse rejection | Unsupported construct or parser gap |
| State-count mismatch | Candidate search defect |
Do not classify unsupported constructs as soundness failures. Do not publish private specifications or configurations.
## 5. Performance Harness
1. Record public specifications, binary, commit, configuration, and host details.
2. Run four and eight workers with alternating binary order.
3. Record time, peak RSS, state counts, and exit status after verdict parity.
4. Use `/usr/bin/time -l` on macOS and repeat noisy workloads.
Do not infer performance from FuzzTLA verdicts. Do not combine hosts. Obtain authorization before private measurements.
## 6. Mandatory Publication Invariants
1. Identify the exact `tlc-rs` binary and Java reference.
2. Publish the public corpus, checker options, verdicts, and state counts.
3. Separate time and RSS evidence from verdict evidence.
4. State unsupported features and incomplete runs. Keep private model data outside the report.