---
title: CLI, Exit Codes, Extensions, and Help Seals
project: tlc-rs
version: v0.10.1
updated: 2026-12-30
---

# CLI Reference and Extensions

`tla-cli` builds the `tlc-rs` executable (`tla-cli/Cargo.toml:13`) and reproduces the `tlc2.TLC` 2.19 command-line interface.
Opt-in limits, priority, and history use `--tlcrs-*` flags (`TLCRS_*` variables), while worker bounds use `-workers-min`/`-max` (`TLARS_WORKERS*`).

## 1. Process Exit Codes

`tlc-rs` preserves all `tlc2.output.EC` exit codes and reserves `3` disjoint codes (`2`, `3`, `4`) in `tla-cli/src/refusal.rs:6-16`.

| Exit Code | Source | Meaning |
|---:|---|---|
| `0` | `EC` | Model checking completed with `0` errors |
| `1` | `tla-cli` | Command-line usage error or invalid `--tlcrs-*` argument |
| `2` | `EXIT_REFUSED` | Explicit refusal of an unsupported option combination or foreign binary checkpoint |
| `3` | `EXIT_DEFECT` | Internal implementation defect or tampered `tla-seal` help manifest |
| `4` | `EXIT_LIMIT` | Execution stopped at a requested `--tlcrs-max-*` resource limit |
| `5` | `QUALITY_WEAK` / `VACUITY_DETECTED` / `REFINEMENT_VACUOUS` | Static pre-proof audit (`--tlcrs-audit`), strict runtime vacuity check (`--tlcrs-check-vacuity=strict`), or refinement vacuity gate failed (`proof=no`) |
| `6` | `ONTOLOGY_GAPS` | Ontology alignment (`--tlcrs-ontology`) found coverage or refinement gaps (`proof=no`) |
| `7` | `INDUCTIVE_INCONCLUSIVE` / `SYMBOLIC_INCONCLUSIVE` / `WITNESS_INCONCLUSIVE_BOUNDED` | Inductive (`4D`), symbolic (`4F`), or bounded waypoint witness search stopped before exhaustion (`proof=no`) |
| `8` | `WITNESS_UNREACHABLE_EXHAUSTIVE` | Complete product state space explored with zero truncation and ordered waypoints unreachable (`queue=0`) |
| `9` | `REFINEMENT_FAILED` | Refinement gate (`--tlcrs-check-refinement`) failed or lacked refinement targets (`proof=no`) |
| `10` | `EC` | `ASSUME` violation |
| `11` | `EC` | Deadlock reached |
| `12` | `EC` | Safety invariant or implied-action violation |
| `13` | `EC` | Temporal liveness property violation |
| `14` | `EC` | `Assert` failure during evaluation |
| `15` | `TRACE_INVALID` | Trace prefix diverges from spec or violates invariant (`--tlcrs-trace-validate`, `proof=no`) |
| `16` | `TRACE_REORDERED_LOG` | Trace log sequence decreased (`--tlcrs-trace-validate`, `proof=no`) |
| `75` | `EC` | Runtime evaluation error in `SPECIFICATION` / `INIT` / `NEXT` |
| `76` | `EC` | Runtime evaluation error in `INVARIANT` |
| `77` | `EC` | Runtime evaluation error in `PROPERTY` (liveness) |
| `150` | `EC` | TLA+ specification lexical, syntax, or semantic error |
| `151` | `EC` | `.cfg` configuration file parse or binding error |
| `255` | `tlc2.TLC` | Unclassified exception matching upstream `tlc2.TLC` behavior |

## 2. Standard `tlc2.TLC` Options

`tlc-rs` passes all `108` directed CLI cases in `xtask/cli-fixtures/cases.tsv` (`98` `same`, `7` `agent-help`, and `3` `help-refused`, `0` diffs):

- **Model and search**: `-modelcheck`, `-config <file>`, `-workers <N|auto>`, `-dfid <depth>`, `-deadlock`, `-continue`, `-cleanup`, `-metadir <dir>`.
- **Simulation**: `-simulate [num=N,file=...]`, `-depth <N>`, `-seed <N>`, `-aril <N>`.
- **Liveness and traces**: `-lncheck <default|final|...>`, `-dump [dot,...] <file>`, `-recover <id>`, `-checkpoint <minutes>`, `-difftrace`.
- **Output**: `-tool`, `-coverage <min>`, `-nowarning`, `-terse`, `-userFile <file>`, `-debug`, `-view`, `-gzip`, `-generateSpecTE [nomonolith]`, `--version` (`-V`).
- **Tuning**: `-fp <0..130>`, `-fpbits <0..30>`, `-fpmem <0..1|MB>`, `-maxSetSize <N>`.

## 3. Opt-In `--tlcrs-*` and Worker Pool Extensions

Command-line flags override matching environment variables (`tla-cli/src/limits.rs:1`, `tla-cli/src/history/request.rs:1`, `tla-cli/src/workers.rs:11-19`).

| Flag | Environment Variable | Accepted Values | Behavior |
|---|---|---|---|
| `--tlcrs-max-time` | `TLCRS_MAX_TIME` | Duration up to `365d` (`MAX_SECONDS`) | Stops search at deadline and exits with code `4` |
| `--tlcrs-max-output` | `TLCRS_MAX_OUTPUT` | Byte size up to `1 TiB` (`MAX_BYTES`) | Stops search at output cap and exits with code `4` |
| `--tlcrs-max-memory` | `TLCRS_MAX_MEMORY` | Byte size up to `1 TiB` | Tracks live heap bytes in `Counting` allocator (`tla-cli/src/main.rs:6`); exits `4` |
| `--tlcrs-max-disk` | `TLCRS_MAX_DISK` | Byte size or `1%..100%` | Caps disk writes by fixed bytes or initial free user disk space; exits `4` |
| — | `TLCRS_EVAL_NOTICE` | Seconds, `0`, or `off` (`30` default) | Prints a `tlc-rs notice:` line on `stderr` for a long set filter, set map, or quantifier. Names the place, progress, speed, and estimate. Does not stop the run |
| — | `TLCRS_ENGINE` | `auto`, `interp`, `flat`, or `metal` (`auto` default in unified `tlc-rs`) | Picks the flat engine for breadth-first searches. `auto` falls back to `interp` when the model needs symmetry, `VIEW`, action constraints, or liveness. `metal` is opt-in on macOS aarch64. Writes one `tlc-rs engine:` line on `stderr`. Pass `interp` for classic `TLC 1.8.0` parity |
| `--tlcrs-ext` | `TLCRS_EXT` | `on`, `off`, `1`, `0` (`on` default) | Enables `1A`–`3B`, `4B`, `4E`, `2B+`, and `1A+` extensions. Pass `off` for classic `TLC 1.8.0` parity |
| `--tlcrs-check-machine-closure` | `TLCRS_CHECK_MACHINE_CLOSURE` | `on`, `off`, `1`, `0` (`on` default) | Checks fairness machine closure (`1B`/`1B+` causal MUS `<= 32` conjuncts); auto-skips `-dfid`, `-simulate`, `-recover` |
| `--tlcrs-audit` | `TLCRS_AUDIT` | `warn`, `strict`, `off` (`warn` default) | Static pre-proof spec auditor (`2E`, `proof=no`). Strict exits `5` (`QUALITY_WEAK`) |
| `--tlcrs-audit-strict` | `TLCRS_AUDIT_STRICT` | `on`, `off`, `1`, `0` | Shorthand for `--tlcrs-audit=strict` (`exit 5`, `QUALITY_WEAK`) |
| `--tlcrs-check-vacuity` | `TLCRS_CHECK_VACUITY` | `warn`, `strict`, `off` (`off` default) | Runtime semantic vacuity check (`4A`). Strict exits `5` (`VACUITY_DETECTED`); refuses `-recover`, `-simulate`, `-dfid` (`exit 2`) |
| `--tlcrs-ontology` | `TLCRS_ONTOLOGY` | `on`, `off`, `1`, `0` (`off` default) | Standalone ontology alignment (`3C`, `proof=no`, `exit 0/6`); cannot combine with explicit `--tlcrs-audit` |
| `--tlcrs-ontology-turtle` | — | `<file>` | Exports RDF Turtle ontology graph via isolated `oxrdf`/`oxttl` adapter |
| `--tlcrs-ontology-lean` | — | `<file>` | Exports typed scalar Lean 4 obligations with Fourier-Motzkin and congruence proofs (`4C`, `0` `sorry`, `proof=no`) |
| `--tlcrs-inductive` | `TLCRS_INDUCTIVE` | `on`, `off`, `1`, `0` (`off` default) | Checks `Init => Inv` and `Inv /\ Next => Inv'` without BFS (`4D`, `exit 0/7/12`) |
| `--tlcrs-inductive-smt` | — | `<file>` | Exports deterministic SMT-LIB2 inductive obligations (`4D`); implies `--tlcrs-inductive` |
| `--tlcrs-proof-cert` | — | `<file>` | Writes verified `.lrat`, `.drat`, `.smt2`, or `tlcrs.proof_cert.v1` JSON certificate (`4D` / `3A`) |
| `--tlcrs-engine=symbolic` | — | `symbolic` | Hybrid `DBM`/`BMC`/`k`-ind/`IC3-PDR` engine without explicit BFS (`4F`, `exit 0/7/12`) |
| `--tlcrs-symbolic-depth` | `TLCRS_SYMBOLIC_DEPTH` | `<1..=64>` (`8` default) | Maximum unroll depth for `BMC` and *k*-induction under `--tlcrs-engine=symbolic` |
| `--tlcrs-blueprint-json` | — | `on`, `off`, `1`, `0` | Emits deterministic `tlcrs.blueprint.v1` summary (`<= 400` tokens) with transitive `evidence_hash` |
| `--tlcrs-blueprint-full` | — | `on`, `off`, `1`, `0` | Emits uncapped `tlcrs.blueprint.v1` JSON without compact truncation |
| `--tlcrs-metrics-json` | — | `on`, `off`, `1`, `0` | Emits deterministic `tlcrs.metrics.v1` counts and transitive `evidence_hash` |
| `--tlcrs-witness` | — | `<P1[,P2,...]>` (`1..=8`) | Checks ordered waypoints in `(State, stage)` product space (`exit 0/7/8`, `STEP_DELTA <= 300` tokens) |
| `--tlcrs-witness-full` | — | `on`, `off`, `1`, `0` | Disables `STEP_DELTA` truncation for `--tlcrs-witness` |
| `--tlcrs-witness-max-states` | — | Positive integer `N` | Bounds distinct product states explored by `--tlcrs-witness` (`exit 7` on truncation) |
| `--tlcrs-check-refinement` | — | `on`, `off`, `1`, `0` | Runs refinement gate checking `Impl => Abs`, history totality, vacuity, `MITIGATION_VERIFIED`, and `ONTOLOGY_DOMAIN_DRIFT` (`exit 0/5/9`) |
| `--tlcrs-trace-validate` | — | `<trace.jsonl>` | Validates JSONL or native `tlcrs.trace.v1` safety prefix fail-closed (`proof=no`, `exit 0/2/5/7/15/16`) |
| `--tlcrs-trace-map` | — | `<map.json>` | Maps fields, actions, and `@domain` concepts (`tlcrs.trace_map.v1`) for `--tlcrs-trace-validate` |
| `--tlcrs-trace-map-init` | — | `<map.json>` or `-` | Emits starter `tlcrs.trace_map.v1` skeleton from spec variables, actions, and `@domain` directives |
| `--tlcrs-inductive-gap` | — | `on`, `off`, `1`, `0` | Classifies `4D`/`4F` inductive CTIs into `INDUCTIVE_PROVED` (`0`), `REACHABLE_BUG` (`12`), `UNREACHABLE_EXHAUSTIVE` (`17`), or `UNKNOWN_BOUNDED` (`7`) |
| `--tlcrs-inductive-gap-full` | — | `on`, `off`, `1`, `0` | Disables `300`-token `step_delta` truncation for `--tlcrs-inductive-gap` |
| `--tlcrs-inductive-gap-max-states` | — | Positive integer `N` (`50000` default) | Bounds distinct BFS states explored by `--tlcrs-inductive-gap` (`exit 7` on truncation) |
| `-I` / `--lib` / `-DTLA-Library=` | `TLA_LIBRARY` | `<dir>` / `<pathlist>` | Adds external TLA+ module search directories (for example CommunityModules or `TLAPS`) |
| `--tlcrs-priority` | `TLCRS_PRIORITY` | `normal`, `low`, `background` | Sets QoS (`taskpolicy -c utility` / background on macOS; `nice 10` / `19` on Linux) |
| `--tlcrs-history` | `TLCRS_HISTORY` | `on`, `off`, `1`, `0` (flag alone = `on`) | Records runs under `<home>/runs/<sha256>/<run-id>/` |
| `--tlcrs-home` | `TLCRS_HOME` | Directory path | Overrides the managed run-history root directory |
| `--tlcrs-history-keep` | `TLCRS_HISTORY_KEEP` | Positive integer `N` | Retains at most `N` recorded runs |
| `--tlcrs-history-max-size` | `TLCRS_HISTORY_MAX_SIZE` | Byte size up to `1 TiB` | Prunes oldest recorded runs above total byte budget |
| `--tlcrs-llm` | `TLCRS_LLM` | `on`, `off`, `stdout`, `<file>` | Emits ASD-STE100 `5W2H` and `STEP_DELTA` report to stdout or `<file>` |
| `--tlcrs-explain` | `TLCRS_EXPLAIN` | `human`, `llm`, `auto`, `off`, `<file>` | Emits Junior Developer Coach or ASD-STE100 `5W2H` based on audience |
| `--tlcrs-report-html` | `TLCRS_REPORT_HTML` | `<file>` | Writes self-contained HTML report with Developer Coach, source spotlight, and delta timeline |
| `--tlcrs-trace-json` | `TLCRS_TRACE_JSON` | `on`, `off`, `stdout`, `<file>` | Writes deterministic `tlcrs.trace.v1` JSON counterexample report (`0` external crates) |
| `--tlcrs-mermaid` | `TLCRS_MERMAID` | `on`, `off`, `stdout`, `<file>` | Writes sanitized Mermaid `stateDiagram-v2` chart natively in Rust (`0` external crates) |
| `--tlcrs-dump-mermaid` | `TLCRS_DUMP_MERMAID` | `on`, `off`, `stdout`, `<file>` | Exports full reachable BFS `stateDiagram-v2` graph capped by `--tlcrs-dump-mermaid-max` (`200` default) |
| `--tlcrs-pcal` | — | `[--check \| --stdout \| --report-labels] <Spec>` | Standalone PlusCal translator and CRC-32 drift checker without JVM |
| `--tlcrs-sany` | — | `[-config <Cfg>] [-nowarning] <Spec>` | Standalone SANY syntax, semantic, and `.cfg` preflight validator (`proof=no`) |
| `--tlcrs-translate` | `TLCRS_TRANSLATE` | `on`, `off`, `1`, `0` | Translates PlusCal atomically before SANY and TLC model checking run |
| `--tlcrs-action-params` | `TLCRS_ACTION_PARAMS` | `on`, `off`, `1`, `0` | Shows action parameter values in trace headers (`<Step(p1) line ...>`); off keeps byte parity |
| `--tlcrs-mcp` | — | — | Runs standalone JSON-RPC `2.0` STDIO MCP server (`0` external runtimes) |
| `--tlcrs-mcp-root` | — | `<abs_dir>` (requires `--tlcrs-mcp`) | Confines all MCP specification, config, checkpoint, and home paths inside `<abs_dir>` |
| `--tlcrs-mcp-mode` | — | `full`, `stateless`, `readonly` (requires `--tlcrs-mcp`) | Enforces Security Proxy confinement (`0` disk writes in `readonly` mode) |
| `--tlcrs-mcp-config` | — | `claude`, `opencode`, `antigravity`, `codex`, `grok`, `hermes`, `cursor`, `all` | Prints ready-to-paste MCP host configuration snippets |
| `--tlcrs-runs` | — | `list`, `show`, `summary`, `query`, `stop`, `pause`, `watch`, `clean` | Queries live or saved runs and sends cooperative `stop` or `pause` signals |
| `-workers` | `TLARS_WORKERS` / `TLARS_WORKERS_PERCENT` | `<N\|auto>` / `<0..100>` (`25` default) | Sets pool size (`max(1, round(cores * 0.25))` default; `-workers 1` forces `1`) |
| `-workers-min` / `-workers-max` | `TLARS_WORKERS_MIN` / `TLARS_WORKERS_MAX` | Positive integer `N` | Clamps the resolved worker thread count (`tla-cli/src/workers.rs:43`) |

The search runs `min(pool, thread cap)` threads (`tla-check/src/threads.rs`). The banner and `--tlcrs-llm` show the requested `-workers` value, as TLC does.

| Machine | Thread cap |
|---|---|
| macOS with `hw.perflevelN` levels | Logical CPUs of the levels that are not named `Efficiency` (M2 Max: `8`; M5 Pro: `18`) |
| Apple silicon without levels | `8` |
| Other systems, and Intel macOS without levels | `std::thread::available_parallelism` (logical CPUs; obeys CPU affinity and the cgroup quota) |

The cap is never more than `std::thread::available_parallelism`.

`tla-cli/src/perfcores.rs` reads the macOS levels and sets `ProcessOptions::thread_cap`. A library caller that does not set it gets the `Apple silicon without levels` or `Other systems` row.

## 4. Integrity-Sealed Agent Help (`tla-seal`)

- **Entry forms**: `-h`, `-help`, `--help`, `<topic> -h`, and `--help-llm <words>` print deterministic ASCII help (`tla-cli/src/help/agent-help.txt`).
- **Synonyms**: `--help-llm` resolves `114` `@synonym` entries (`tla-cli/src/help/query.rs`) and suggests up to `3` Damerau-Levenshtein matches (`tla-cli/src/help/suggest.rs`).
- **Unknown tokens**: `--help-llm` exits `1` on unknown words and truncates echoed input at `40` characters.
- **SHA-256 verification**: Before printing, `tla-seal::verify` (`tla-seal/src/lib.rs:13`) checks corpus and topic SHA-256 digests against `golden/help-seals.tsv`.
- **Tamper refusal**: On hash mismatch, `tlc-rs` suppresses stdout, prints `help_tampered` (`tla-cli/src/refusal.rs:38`), and exits with code `3`.
- **Regeneration**: Edit `agent-help.txt`, run `cargo xtask help-seal`, and verify all requests with `cargo xtask help-check`.

## 5. ASD-STE100 `5W2H` LLM Protocol and Live Control

`tlc-rs` emits plain-ASCII `KEY<TAB>VALUE` records in ASD-STE100 active voice with zero external dependencies.

- **Post-run summary (`--tlcrs-llm` / `--tlcrs-runs summary`)**: Prints `WHAT`, `WHY`, `WHERE`, `WHEN`, `WHO`, `HOW_MUCH`, `HOW`, and `STEP_DELTA` rows.
- **Vacuity detection**: `WHY` and `WHO` report actions that generated `0` states when `-coverage` is active.
- **Live query (`--tlcrs-runs query [<run>]`)**: Reads `incoming/<run>/live.tsv` and reports `signal` plus `DECISION=KEEP|PAUSE|STOP|STOP_OR_PAUSE`.
- **Cooperative control (`--tlcrs-runs pause|stop [<run>]`)**: `pause` saves a recovery checkpoint before exiting `4`; `stop` halts cleanly with partial totals.
- **Engineer UX (`--tlcrs-runs watch` / `--tlcrs-report-html`)**: Renders a live terminal monitor or a standalone HTML delta-timeline report.
- **Deterministic Counterexample JSON (`--tlcrs-trace-json`)**: Emits RFC 8259 `tlcrs.trace.v1` with `1:1` field parity against `5W2H` (`proof`, `exit`, `violated_property`, `lasso_start_step`, `steps`, and isolated `spec_data`).
- **Host-Independent MCP & Skill (`--tlcrs-mcp`, `.agents/skills/tlc-rs/`)**: Connects `tlc-rs` to AI harnesses with `0` runtimes, `14` tools (including Wave 4, Wave 5.1, and Wave 5.2 under `readonly` confinement), and a `3`-tier progressive skill (`SKILL.md <= 45` lines).
