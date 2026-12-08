# tlc-rs (`tla-rs`)

Languages: **EN-US** | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | [FR](README.fr.md)

`tlc-rs` ports the **TLC** model checker, **SANY** semantic analyzer, and **PlusCal** translator to Rust.
The codebase derives from [**TLA+ Tools 2.19** (`v1.7.4`, commit `5a47802`)](https://github.com/tlaplus/tlaplus).
**Leslie Lamport**, **Yuan Yu**, and the TLA+ Tools team created the upstream Java implementation.

`tlc-rs` guarantees **byte-for-byte result parity** with the pinned upstream Java TLC 2.19 reference (`tla2tools.jar`) across `12` automated `xtask` rulers and `139 / 139` comparable `tlaplus/Examples` specifications.
On `MCLamportMutex`, `tlc-rs` runs **`1.24x` faster** at `1` worker and **`1.87x` faster** at `8` workers (`98.8%` cycle efficiency).
On temporal liveness (`MCFlashWithMutexLive`), `tlc-rs` runs **`12.81x` faster** (`0.470 s` vs `6.020 s`) using **`9.76x` less RAM**.
On interactive debugging models (`DieHard`, `252` states), `tlc-rs` finishes **`10.8x` faster** (`0.065 s` vs `0.702 s`).

---

## Why `tlc-rs`: Standalone Native Formal Verification

`tlc-rs` is a standalone, production-grade formal verification engine for **TLA+** and **PlusCal** specifications.
Engineers, CI/CD pipelines, cloud workloads, and AI coding agents run `tlc-rs` as a single native executable without installing Java.

1. **Zero JVM and Zero External Dependencies**:
   - Ship one self-contained native binary (`0` third-party Rust crates, `0` JVM runtime) across macOS and Linux (`aarch64`, `x86_64`).
   - Eliminate JVM classloading latency, GC pause spikes, and `-Xmx` heap tuning in local loops and CI containers.
2. **Drop-In `TLC 2.19` Compatibility and Byte-for-Byte Equivalence**:
   - Accept standard `tlc2.TLC` flags (`-config`, `-workers`, `-dfid`, `-deadlock`, `-continue`, `-coverage`, `-recover`, `-dump`, `-fp`, `-seed`).
   - Support full `.cfg` directives (`INIT`/`NEXT`, `SPECIFICATION`, `CONSTANT =`, `CONSTANT <-`, Model Values, `SYMMETRY`, `VIEW`, `CONSTRAINT`, `ACTION_CONSTRAINT`, `INVARIANT`, `PROPERTY`, `CHECK_DEADLOCK`, `ASSUME`).
   - Match `tla2tools.jar v1.7.4` outputs, state counts, fingerprints, exit codes, and counterexamples across `12` differential Java TLC parity suites.
3. **High-Throughput Multi-Core BFS, Temporal Liveness, and Low RAM Footprint**:
   - Scale lock-free across `8` cores at `98.8%` cycle efficiency (`64` `AtomicFpShard` shards and `128 B` work-stealing queues).
   - Verify temporal `WF`/`SF` fairness properties `7.2x` to `23.2x` faster than Java TLC (`SapPricingBr2027_Liveness`, `MCFlashWithMutexLive`).
   - Cut memory footprint per reachable state by `4.6x` to `29x`, fitting multi-million-state checks on compact compute VMs.
4. **Built-In PlusCal, SANY Preflight, Structured Traces, and Optional MCP Server**:
   - Translate PlusCal (`--tlcrs-pcal`) and check TLA+ / `.cfg` semantics (`--tlcrs-sany`) in `< 5 ms`.
   - Keep `100%` classic `TLC 2.19` stdout by default while offering opt-in JSON counterexamples (`--tlcrs-trace-json`), `5W2H` summaries (`--tlcrs-llm`), HTML timelines (`--tlcrs-report-html`), and STDIO MCP tools (`--tlcrs-mcp`).

### Standalone Capabilities at a Glance

| Capability | Java `tla2tools.jar` (`TLC 2.19`) | Standalone `tlc-rs` | Measured Verification Impact |
|---|---|---|---|
| **Runtime & Supply Chain** | Requires OpenJDK (`150+ MiB` JRE) | Single native binary (`0` external crates, `0` JVM) | Instant install in CI, containers, laptops, and air-gapped hosts |
| **Interactive Preflight & Small Models** | `0.702 s` (`DieHard`, JVM cold start) | **`0.065 s`** (`DieHard`); `< 5 ms` `--tlcrs-sany` | **`10.8x` faster** edit-verify feedback loop |
| **Multi-Core Safety BFS** | `3.84 s` (`MCLamportMutex`, `12`W) | **`2.05 s`** (`MCLamportMutex`, `8`W) | **`1.87x` faster** wall time (`98.8%` `8`-core cycle efficiency) |
| **Temporal Liveness (`WF` / `SF`)** | `6.020 s` (`MCFlashWithMutexLive`); `8.936 s` (`SapPricingBr2027`) | **`0.470 s`** (`MCFlash`); **`0.385 s`** (`SapPricingBr2027`) | **`12.81x` to `23.20x` faster** tableau + Tarjan SCC search |
| **Memory Density (`Peak RSS`)** | `622 – 1,408 B / state` (`712 – 2,221 MiB` on `MCFlash`) | **`135 – 168 B / state`** (`227.6 MiB` on `MCFlash`) | **`4.6x` to `29x` less RAM** (`4x–8x` smaller cloud VMs) |
| **Java TLC 2.19 Reference Parity** | Upstream Java TLC (`v1.7.4`, `5a47802`) | Verified head-to-head across `12` `xtask` rulers | `267/267` safety, `297/297` eval, `392/392` CLI, `27/27` liveness, `139/139` `Examples` (`0` diffs) |

---

## Technical Documentation (`obsidian-vault/`)

All technical documentation follows the **ASD-STE100** standard and reflects the `v0.1.0` codebase:

- **Official Wiki (Human + LLM Editions per chapter)**: [`wiki/Home.md`](wiki/Home.md) · [`wiki/Home-LLM.md`](wiki/Home-LLM.md)
- **Java TLC 2.19 parity & TLA+ model-checking benchmarks (`tlc-rs` vs `tla2tools.jar`)**: [`wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md`](wiki/06-Java-TLC-Parity-And-Model-Checking-Benchmarks.md)
- **Guided samples for everyday developers (`9` per-sample decompositions, no math background needed)**: [`wiki/07-Guided-Samples-For-Developers.md`](wiki/07-Guided-Samples-For-Developers.md)
- **Vault index and reading order**: [`obsidian-vault/README.md`](obsidian-vault/README.md)
- **System architecture and `11` workspace crates**: [`obsidian-vault/01-Architecture/ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md)
- **CLI flags, exit codes, `--tlcrs-*` extensions, and `tla-seal`**: [`obsidian-vault/01-Architecture/CLI-REFERENCE.md`](obsidian-vault/01-Architecture/CLI-REFERENCE.md)
- **Operating premises, normalization, and equivalence proofs**: [`obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md)
- **Declared platform and Java TLC parity limits**: [`obsidian-vault/02-Verification/DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md)
- **Multi-core CPU scaling ledger (`Seed` to `H9`)**: [`obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md`](obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md)
- **Performance design space census and rejected dead ends**: [`obsidian-vault/03-Performance/PERFORMANCE-CENSUS.md`](obsidian-vault/03-Performance/PERFORMANCE-CENSUS.md)
- **Complex systems verification and cloud infrastructure impact**: [`obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md`](obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md)
- **Measured project status and CI runbooks**: [`obsidian-vault/04-Operations/PROJECT-STATUS.md`](obsidian-vault/04-Operations/PROJECT-STATUS.md)
- **Zero-dependency supply chain and SAST posture**: [`obsidian-vault/04-Operations/SECURITY-POSTURE.md`](obsidian-vault/04-Operations/SECURITY-POSTURE.md)

### Architectural Differences from Java TLC (`v1.7.4` vs `v0.1.0`)

| Dimension | Java `tla2tools.jar` (`v1.7.4`) | `tlc-rs` (`v0.1.0`) | Reference |
|---|---|---|---|
| **Port Premise** | Reference Java implementation (`5a47802`) | `.refs/tla2tools.jar` is the sole Java TLC reference; unsupported combinations exit `2`; evaluation faults map to `EC` | [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) |
| **Startup** | JVM classloading + JIT (`0.702 s` on `DieHard`) | Native AOT binary (`0.065 s` on `DieHard` — **`10.8x` faster**) | [`PROJECT-STATUS.md`](obsidian-vault/04-Operations/PROJECT-STATUS.md) |
| **Values** | Heap-allocated polymorphic Java `Value` objects | **`16 B` `enum Value`** (`16 B` `Option<Value>` niche); `Bool`, `Int`, `Str`, `Interval`, `ModelValue` (`8 B`) use `0 B` heap | [`ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md) |
| **Evaluator** | Heap `ActionItemList`, `ContextEnumerator`, and `ValueExcept` nodes | Stack `NextActs<'a>` (`40 B` `Copy`), stack 1/2-var quantifiers, `eval_borrowed` + `select_ref`, `NodeInfo` slots, 1/2-level `EXCEPT` | [`CPU-SCALING-CAMPAIGN.md`](obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md) |
| **Hashing** | Two-pass UTF-16 string iteration and temporary state arrays | `8 B` ASCII step (`Fp64::extend_ascii_str`) and zero-allocation `StateMut::fingerprint_plain` | [`ARCHITECTURE.md`](obsidian-vault/01-Architecture/ARCHITECTURE.md) |
| **Multi-Core** | Shared `FPSet` and queues under JVM locks and GC | Per-worker `Tool` & `Action` copies, `unshared_copy` on steal, `64` `AtomicFpShard` shards, `128 B` `WorkerQueue` (**`98.8%` efficiency**) | [`CPU-SCALING-CAMPAIGN.md`](obsidian-vault/03-Performance/CPU-SCALING-CAMPAIGN.md) |
| **Equivalence** | Java TLC 2.19 baseline | Identical `Fp64` polynomials and `Tok` order, main-thread `fault::replay`, `-workers 1` MD5 gate, `tests/pool.rs` (`1..8`W), `12` rulers | [`PARITY-AND-EQUIVALENCE.md`](obsidian-vault/02-Verification/PARITY-AND-EQUIVALENCE.md) |

---

## Multi-Core CPU Scaling Progression (`Seed` to `H9`)

Hardware-counter benchmarks evaluate `4` lower-is-better metrics across `MCLamportMutex` (`724,274` distinct states, `2,729,079` generated): `1W Inst`, `8W Cycles`, `8W CPU`, and `8W Wall`.

| Stage | Disposition | 1W Inst (`B`) | 1W Cycles (`B`) | 8W Cycles (`B`) | 8W CPU (`s`) | 8W Wall (`s`) | Architectural Change |
|---|---|---:|---:|---:|---:|---:|---|
| **Seed** | `Superseded` | `276.57` | `69.31` | `148.07` | `45.84` | `5.88` | Initial port baseline (`+114%` multi-core cycle inflation) |
| **H1** | `Superseded` | `262.34` | `64.74` | `141.66` | `44.21` | `5.72` | Borrow `Tuple.elems` and `SetEnum::with_elem` |
| **H2** | **`Rejected`** | `261.96` | `64.70` | `140.48` | `44.62` | `5.80` | Delayed `32`-state `enqueue_all` starved workers (`+0.27 s` wall) |
| **H3** | `Superseded` | `216.67` | `51.04` | `97.49` | `30.80` | `4.10` | Stack 1/2-var quantifiers, `lookup_ref`, `FastOp::DotDot`, reuse `s1` |
| **H4** | `Superseded` | `183.11` | `40.66` | `87.39` | `26.99` | `3.52` | Stack `NextActs` (`40 B` `Copy`), `eval_borrowed`, `select_ref` |
| **H5** | `Superseded` | `184.20` | `40.24` | `66.37` | `27.63` | `3.59` | `8 B` `Copy` `ModelValue`, `Tool::worker_copy`, `SharedList` split (`>256`) |
| **H6** | `Superseded` | `172.31` | `38.51` | `66.38` | `27.64` | `3.60` | `extend_ascii_str` `8 B` step, `NodeInfo` slots, 1/2-level `EXCEPT` |
| **H7** | `Superseded` | `172.31` | `38.51` | `65.73` | `27.38` | `3.47` | `64` lock-free `AtomicFpShard` shards (`fp >> 58`) + parallel sort |
| **H8** | `Superseded` | `172.06` | `38.51` | `54.25` | `22.59` | `2.86` | `128 B` `WorkerQueue` with level stealing + batch trace commits |
| **H9 (`v0.1.0`)** | **`Adopted`** | **`171.62`** | **`38.51`** | **`38.96`** | **`16.22`** | **`2.05`** | Unshare `StateMut` on steal + unshare `Action.con` + batch counters (**`98.8%` cycle efficiency**) |

---

## Measured Performance (`tlc-rs v0.1.0` vs Java `tla2tools.jar v1.7.4`)

Benchmark hardware: Apple M2 Max (`8` performance cores and `4` efficiency cores, measured on `2026-12-04`).

| Axis | `tlc-rs` (`Seed`) | `tlc-rs` (`v0.1.0`) | Java `tla2tools.jar` | `v0.1.0` vs Java / `Seed` |
|---|---:|---:|---:|---|
| **Wall, `MCLamportMutex` (1W)** | `20.77 s` | **`12.14 s`** | `~15.0 s` | **`1.24x` faster than jar** (`-41.6%` vs `Seed`) |
| **Wall, `MCLamportMutex` (multi-W)** | `5.88 s` (`8`W) | **`2.05 s`** (`8`W) | `3.84 s` (`12`W) | **`1.87x` faster than jar** (`-65.1%` vs `Seed`) |
| **Total CPU, `MCLamportMutex`** | `45.84 s` (`8`W) | **`16.22 s`** (`8`W) | `19.37 s` (`4`W) | **`1.19x` less CPU than jar** (`-64.6%` vs `Seed`) |
| **Cycles, `MCLamportMutex` (8W)** | `148.07 B` | **`38.96 B`** | — | **`-73.7%` cycles · `98.8%` 8-core efficiency** |
| **Instructions, `MCLamportMutex`** | `277.07 B` | **`171.62 B`** (`IPC 4.41`) | — | **`-38.1%` (`-105.5 B` instructions)** |
| **Wall, `DieHard` (`252` states)** | `0.065 s` | **`0.065 s`** | `0.702 s` | **`10.8x` faster than jar** (`0` JVM startup) |
| **Peak RSS, `MCLamportMutex`** | `134 MB` | **`129 MB`** | `167 MB` (`-Xmx48m`) | **`1.29x` less memory than jar** |

`-workers 1` stays byte-identical to the sequential engine (`md5 a5873b981361887050cf2b804d6c18a3`).

---

## Complex Systems Verification and Infrastructure Impact

Large distributed state machines generate millions of composite states where Peak RAM (`GiB`) and memory-time (`GiB·s`) dominate cloud billing.
See [`obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md`](obsidian-vault/03-Performance/INFRASTRUCTURE-IMPACT.md) for the `x86_64` cloud audit (`5.69M` transitions) and VM sizing tables:

| Metric (`2`-vCPU Xeon Cloud Audit) | `tlc-rs` vs `tla2tools.jar` (`v1.7.4`) | Infrastructure Impact |
|---|---|---|
| **Peak RSS Density** | **`134.8 – 168.1 B / state`** vs `622.3 – 1,408.4 B / state` | Cuts container and VM memory footprint by **`4.61x` to `28.96x`** |
| **Memory-Time Cost (`GiB·s`)** | **`1.08 GiB·s`** vs `12.57 GiB·s` (`UploadPipeline`, `3.01M` transitions) | Cuts RAM-billed container cost (`Fargate` / `K8s`) by **`4.66x` to `75.80x`** |
| **Constrained Heap Floor** | **`19.03 s` (`117.4 MiB`)** vs Java `-Xmx64m` **`OutOfMemoryError`** (`153.8 MiB`) | Eliminates JVM GC thrashing (`-Xmx128m` `+43.5%` wall) and heap OOM aborts |
| **Cloud Instance Sizing (`10M–50M` states)** | **`2 – 16 GiB`** compute VMs (`c7i`) vs **`16 – 128 GiB`** memory VMs (`r7i`) | Downsizes cloud infrastructure tiers by **`4x` to `8x`** with `100%` `TLC 2.19` precision |

---

## Parity Status at `v0.1.0` (`12 / 12` Rulers Green)

`golden/` stores the versioned manifest and documented exclusion reason for each ruler.

| Ruler | Result | Scope |
|---|---|---|
| `check-check` | **`267 / 267`** | Safety BFS state totals, depths, and counterexamples |
| `eval-check` | **`297 / 297`**, `1` excluded | Bounded BFS (`1,000` states) evaluator and successor order |
| `cli-check` | **`295 / 295`**, decisions **`294 / 294`**, directed **`87 / 0`** | Process CLI flags, stdout/stderr, and exit codes |
| `liveness-check` | **`27 / 27`**, `1` excluded | Temporal properties, `WF`/`SF` fairness, and lasso traces |
| `help-check` | **`285 / 285`** | Integrity-sealed LLM help topics and `--help-llm` queries |
| `limits-check` | **`18 / 18`** (`0` diffs) | Memory, time, output, disk, option, and signal limits |
| `robust-check` | **`699`** cases (**`671`** equal, **`0`** diffs, `0` panics) | `29` malformed-input recipes plus `18` concurrent runs |
| `pcal-port` | **`89 / 89`** comparable | `pcal.trans` parser AST |
| `pcal-labels` | **`93 / 93`** | `-reportLabels` and symbol rename report |
| `pcal-ast-raw` | **`89 / 89`** | `AST.toString()` byte-for-byte |
| `pcal-gen` | **`88 / 88`** | Generated TLA+ `BEGIN TRANSLATION` module byte-for-byte |
| `pcal-crc` | **`10 / 10`** | SANY `pcal.Validator` CRC-32 warning windows |

`SKIPPED_GROUPS` in `xtask/src/domain/spec_case.rs:80` excludes `CodePlexBug08` before corpus runs by owner naming policy.
See [`DECLARED-LIMITS.md`](obsidian-vault/02-Verification/DECLARED-LIMITS.md) for all declared exclusions and exit-`2` option refusals.

---

## Install, Build, Test, and Run

### Install via Homebrew, Remote Script, or Native Agent Harnesses

```sh
# 1. Homebrew Tap (macOS and Linux — standalone CLI or optional AI plugins)
brew tap samuraisatoshi/tap
brew install tlc-rs                                         # standalone classic CLI only
brew install tlc-rs-addons && tlc-rs-plugin install grok    # optional: antigravity, claude, opencode, codex, grok, hermes, cursor, all

# 2. One-line SHA-256 verified remote installer (Linux / macOS)
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh | sh
curl -fsSL https://github.com/samuraisatoshi/tlc-rs/releases/latest/download/install.sh | sh -s -- --host antigravity,grok

# 3. Direct GitHub repository discovery inside agent harnesses
npx skills add samuraisatoshi/tlc-rs -g
```

Or download a specific archive and verify `SHA256SUMS.txt` manually from [**GitHub Releases**](https://github.com/samuraisatoshi/tlc-rs/releases/latest) (see [`addons/homebrew/README.md`](addons/homebrew/README.md)):

```sh
# Example (Linux x86_64 or macOS Apple Silicon: set TARGET accordingly)
TAG="v0.1.0"
TARGET="x86_64-unknown-linux-gnu"   # or aarch64-apple-darwin, x86_64-apple-darwin, aarch64-unknown-linux-gnu
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/tlc-rs-${TAG}-${TARGET}.tar.gz"
curl -fsSLO "https://github.com/samuraisatoshi/tlc-rs/releases/download/${TAG}/SHA256SUMS.txt"
grep "tlc-rs-${TAG}-${TARGET}.tar.gz" SHA256SUMS.txt | shasum -a 256 -c -
tar -xzf "tlc-rs-${TAG}-${TARGET}.tar.gz"
install -m 0755 "tlc-rs-${TAG}-${TARGET}/tlc-rs" ~/.local/bin/tlc-rs
```

### Build from Source

Run these `4` commands before any push:

```sh
cargo build --release
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Cargo writes the release binary to `target/release/tlc-rs`:

```sh
target/release/tlc-rs -config MySpec.cfg MySpec.tla
target/release/tlc-rs -workers 8 -config MySpec.cfg MySpec.tla
```

Run Tier 1 CI rulers without Java or `.refs/` (uses versioned `corpus/` and `golden/`):

```sh
cargo run --release -q -p xtask -- pcal-port --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-labels --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-ast-raw --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-gen --corpus corpus/pcal-test-model
cargo run --release -q -p xtask -- pcal-crc --corpus corpus/pcal-examples
cargo run --release -q -p xtask -- help-check --binary target/release/tlc-rs --work <new-dir>
```

Fetch `.refs/` and run full corpus and live-jar rulers:

```sh
cargo xtask fetch-oracle
cargo xtask doctor
cargo run --release -q -p xtask -- check-check
cargo run --release -q -p xtask -- eval-check
cargo run --release -q -p xtask -- cli-check --binary target/release/tlc-rs --work <new-dir>
cargo run --release -q -p xtask -- liveness-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs --work <new-dir>
cargo run --release -q -p xtask -- limits-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs
cargo run --release -q -p xtask -- robust-check --jar .refs/tla2tools.jar --binary target/release/tlc-rs --specs 27 --concurrent-specs 18 --work <new-dir>
```

---

## LLM `5W2H` Reports, Live Telemetry, and Guided Examples (`examples/`)

`tlc-rs` preserves `100%` standard `TLC 2.19` stdout while adding opt-in UX for software engineers and AI agents:

- **ASD-STE100 `5W2H` + `STEP_DELTA` LLM Reports (`--tlcrs-llm`)**: Emits token-efficient `WHAT / WHY / WHERE / WHEN / WHO / HOW_MUCH / HOW` records plus compact state-diff traces (`STEP_DELTA`) and dead-action vacuity alerts (`-coverage`).
- **Deterministic Counterexample JSON (`--tlcrs-trace-json`)**: Emits RFC 8259 `tlcrs.trace.v1` JSON (`steps` `before`/`changes` maps, `violated_property`, `replay_command`, and isolated `spec_data`) for turning violations directly into regression tests.
- **Zero-JVM PlusCal & SANY Preflight (`--tlcrs-pcal`, `--tlcrs-sany`, `--tlcrs-translate`)**: Translates PlusCal (`88/88` parity) and validates TLA+ / `.cfg` semantics in `< 5 ms` without Java.
- **Built-In Standalone MCP Server & Lazy-Reader Skill (`--tlcrs-mcp`, `.agents/skills/tlc-rs/`)**: Connects `tlc-rs` directly to **Claude Code**, **OpenCode**, **Antigravity**, **OpenAI Codex**, **Grok**, **Hermes**, and **Cursor** (`tlc-rs --tlcrs-mcp-config all`) with zero external runtimes, paired with a 3-tier **ASD-STE100** progressive-disclosure skill (`SKILL.md <= 45` lines).
- **Decoupled Multi-Host Add-ons, Security Proxy Contract & Mermaid Statecharts ([`addons/`](addons/README.md))**: Optional plugin bundles (`addons/plugins/`), Zero-Trust `HTTPS/mTLS/OAuth2 <-> STDIO` proxy confinement (`--tlcrs-mcp-root`, `--tlcrs-mcp-mode`), and `stateDiagram-v2` Mermaid rendering (`addons/statechart/`) with zero impact on classic standalone CLI execution.
- **Audience-Aware Developer Coach (`--tlcrs-explain`)**: Adapts error diagnostics between Junior/Human Engineers (plain-English root cause, numbered fix checklist, `Before -> After` diffs, and `.tla` source excerpts) and LLM Agents (`ASD-STE100`).
- **Standalone HTML Timeline (`--tlcrs-report-html <file>`)**: Generates a zero-dependency visual report with proof badges, Developer Coach checklists, `.tla` source spotlights, and variable-delta cards.
- **Lock-Free Live Query & Control (`--tlcrs-runs`)**: Samples worker telemetry every `250 ms` so agents (`query` -> `DECISION=KEEP|PAUSE|STOP`) and engineers (`watch` HUD) can monitor runs or save lossless checkpoints (`pause`).
- **Story-Driven Examples (`examples/`)**: Nine runnable problems (including `DiningPhilosophers`, PlusCal `TokenBucket`, and Brazil's `2027` SAP S/4HANA Tax Reform pricing) explained without formal-methods jargon in [**EN-US**](examples/README.md), [**PT-BR**](examples/README.pt-BR.md), [**ES**](examples/README.es.md), and [**FR**](examples/README.fr.md).

---

## Workspace Structure

| Crate | Role |
|---|---|
| `tla-intern` | Assigns process-wide sequential `Tok` intern IDs |
| `tla-msg` | Stores `EC` codes, `MP` message templates, and limit settings |
| `tla-syntax` | Tokenizes and parses TLA+ modules and `.cfg` files |
| `tla-pcal` | Parses, validates, renames, translates, and checksums PlusCal |
| `tla-sema` | Builds semantic graphs, resolves `INSTANCE`, and checks levels |
| `tla-value` | Implements `16 B` `Value`, `SharedList<T>`, `Fp64`, and pretty-printing |
| `tla-eval` | Pre-resolves `NodeInfo` and evaluates states, actions, and `ENABLED` |
| `tla-check` | Runs sequential BFS, `8`-worker BFS, DFID, and temporal liveness |
| `tla-seal` | Verifies SHA-256 integrity seals on embedded LLM help text |
| `tla-cli` | Exposes the `tlc-rs` CLI, slab allocator, `--tlcrs-*` limits, and history |
| `xtask` | Runs Java TLC reference dumps, corpus checks, and `12` parity rulers |

---

## Repository Governance Policy

**Júlio Fábio Chagas (`samuraisatoshi`)** governs `tlc-rs` under open-source protected-`main` rules:

- **Protected `main` Branch**: Direct pushes, force-pushes, and branch deletions on `main` fail for all users, including administrators.
- **Fork and Pull Request Workflow**: Contributors fork the repository, pass all CI and Java TLC parity gates, and follow [`CONTRIBUTING.md`](CONTRIBUTING.md).
- **Code Owner Approval**: Every pull request requires [`CODEOWNERS`](.github/CODEOWNERS) approval (`@samuraisatoshi`) and merges via Squash Merge.
- **Responsible Security Disclosure**: Report memory-safety or verification-soundness defects privately per [`SECURITY.md`](SECURITY.md).
- **Forks and Derivative Works**: Any copy, fork, or derivative work must retain all license attributions listed below.

---

## License and Attribution

`tlc-rs` uses the **MIT License** — see [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE).

- **Rust Implementation & Redesign (`tlc-rs`)**: Copyright (c) 2026 **Júlio Fábio Chagas ([`samuraisatoshi`](https://github.com/samuraisatoshi))**.
- **Upstream TLA+ Tools (`v1.7.4`, `5a47802`)**: Copyright (c) 2003 **Compaq**; 2003, 2017 **Microsoft**; 2019 **Microsoft Research**.
- **Upstream Authors**: **Leslie Lamport**, **Yuan Yu**, **Markus Alexander Kuppe**, and the [**TLA+ Tools**](https://github.com/tlaplus/tlaplus) contributors.

Derivative works must retain copyright and attribution notices for both **Júlio Fábio Chagas (`samuraisatoshi`)** and **TLA+ Tools**.
`xtask fetch-oracle` downloads `tla2tools.jar` only as an external Java TLC reference binary; this repository does not redistribute it.
