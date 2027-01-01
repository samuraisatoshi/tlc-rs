# tlc-rs Wave 5 Roadmap (v0.11.0–v0.11.2) — Problem Comprehension Above the Code

This roadmap records the approved Wave 5 (`v0.11.x`) plan for `tlc-rs`.
Four independent advisors reviewed and approved this design across four dialectical cycles (`4/4 APPROVE`).

## 1. Goal and Lamport Principle

`tlc-rs` helps humans and LLM agent swarms understand a problem before writing code in any language.
Core domain crates remain `MIT`-licensed with zero external dependencies and full classic **Java TLC `1.8.0`** parity under `=off`.

## 2. Adversarial Review Panel (`4/4 APPROVE`)

| Advisor | Model | Key Design Change Enforced |
| :---: | :--- | :--- |
| `1` | `Gemini Neon (High)` | Full Lamport History Theorem totality; product-space `(State, waypoint_index)` witness search; refinement gate before Pareto ranking. |
| `2` | `Gemini Helium (High)` | Killed backward-BFS attractor (no reverse edges in `trace.rs`); transitive `evidence_hash`; `tools.rs <= 540` LOC extraction; `policy.rs` confinement. |
| `3` | `Gemini Hydrogen (High)` | Closed weak-root `A` gaming and `map.json` projection cheating; added `@domain` drift checks; fixed cross-spec replay Catch-22. |
| `4` | `Gemini Carbon (High)` | Enforced `\* @...` line comments (not `(*@`); added `--tlcrs-trace-map-init`; fingerprint-deduplicated frontier; three-wave split. |

## 3. Explicit Kill List

1. Do not add a backward-BFS safety attractor in `tla-check`.
2. Do not add pairwise `--tlcrs-races` (`O(A^2 * S)`).
3. Do not add unbounded `--tlcrs-mutate` inside the Rust binary.
4. Do not add W3C SHACL crates or verbose RDF prompts for LLMs.
5. Do not emit static input-output test vectors as code contracts.
6. Do not claim general static prophecy-variable soundness proofs.
7. Do not add external hypothesis-store or episodic-memory code or references inside `tlc-rs` crates or `deny.toml`.

## 4. Three-Wave Architecture

### Wave 1 (`v0.11.0`) — Blueprint Comprehension, History Soundness, and Refinement Gate

1. **`--tlcrs-witness <P1[,P2,...]>`**: accepts up to `8` ordered waypoints and searches the `(State, waypoint_index)` product space.
   - Verdicts: `WITNESS_FOUND` (`proof=no`), `WITNESS_UNREACHABLE_EXHAUSTIVE` (`queue=0`, zero truncation), or `WITNESS_INCONCLUSIVE_BOUNDED`.
   - Default `STEP_DELTA` output stays at `300` tokens maximum; full dumps require an opt-in flag.
2. **`--tlcrs-blueprint-json` and `tlcrs.metrics.v1`**: emits a compact `<= 400`-token structural summary by default.
   - Computes transitive `evidence_hash` (`sha256` over sorted `EXTENDS`/`INSTANCE` module closure, `.cfg`, canonical `\* @...` directives, version, flags, and constants).
   - Excludes prose comments from the hash input.
3. **Native `\* @...` Directives in `tla-sema`** (ignored completely under `--tlcrs-ext=off`; explicit target IDs required):
   - `\* @role history <var>`: enforces transitive zero-read across original expressions, forbids `<var>` in `CONSTRAINT`/`VIEW`/`SYMMETRY`/`WF`/`SF`, and requires total functional assignment in `Init` and every `Next` disjunct.
   - `\* @mitigates <InvOrProp> <Hazard>`: emits `MITIGATION_VERIFIED` only when `WHAT=VALID_EXHAUSTIVE`, `proof=yes`, `vacuity == 0`, and zero `CONSTRAINT`/`ACTION_CONSTRAINT`.
   - `\* @seam fault|command <Action>` and `\* @domain <Target> <Concept>` (emits `domain_glossary` and `ONTOLOGY_DOMAIN_DRIFT`).
4. **`--tlcrs-check-refinement`**: checks `Impl => Abs` and `@role history` totality, emitting `refinement_ok`, `vacuity_count`, and `ONTOLOGY_DOMAIN_DRIFT`.
5. **MCP v2-lite**: extracts new handlers into dedicated modules outside `tools.rs` (`LOC <= 540`) exposing Wave 4 and Wave 5.1 under `readonly` confinement.

### Wave 2 (`v0.11.1`) — Fail-Closed Trace Conformance and MBT Oracle

1. **`--tlcrs-trace-validate <trace.jsonl> [--tlcrs-trace-map <map.json>]`** and **`--tlcrs-trace-map-init <map.json>`**.
   - Omitting `map.json` replays native `tlcrs.trace.v1` traces directly.
2. **Zero-dependency bounded parser**: enforces line, depth, record, UTF-8, duplicate-key, and `i128`/`BigRational` range caps; MCP routes paths through `policy.rs`.
3. **Exact-state deduplicated frontier**: deduplicates by `u64` fingerprint plus exact state equality (`default 1024`, hard cap `10_000`, `max_silent_depth <= 4`, `4_096` expansions/step, `100_000` total).
4. **Fail-closed guards**: rejects `dropped_fields` omitting invariant variables (`TRACE_UNSOUND_PROJECTION`), rejects zero-action traces (`TRACE_VACUOUS_COVERAGE`), hashes `map.json`, refuses `<>`/`WF_`/`SF_` (`exit 2`), refuses reordering, stamps `proof=no`, and prints failing guard spans with distinct documented exit codes.
5. **Persistent MCP batch mode**: supports low-latency model-based testing loops across Rust, Go, TypeScript, and Python.

### Wave 3 (`v0.11.2`) — Inductive Invariant Gap Workbench

1. **`--tlcrs-inductive-gap`**: emits minimal `(s, s')` `STEP_DELTA` (`<= 300` tokens) for `4D`/`4F` counterexamples to induction.
2. **Strict three-way verdict**: `REACHABLE_BUG`, `UNREACHABLE_EXHAUSTIVE`, or `UNKNOWN_BOUNDED`.
   - `UNREACHABLE_EXHAUSTIVE` requires exact `4D` domain match, zero `CONSTRAINT`/`ACTION_CONSTRAINT`, lossless or absent `VIEW`, and canonical orbit lookup under `SYMMETRY`.

## 5. External Swarm Orchestration Boundaries

`tlc-rs` never imports, links, or names external orchestrator tools inside its crates or `deny.toml`.
External orchestrators consume `tlc-rs` strictly as a sovereign CLI/MCP process:

1. **External hypothesis frontier (pareto store)**: requires root abstract spec `A` to pass `--tlcrs-witness`, `--tlcrs-check-vacuity=strict`, and at least one `MITIGATION_VERIFIED` invariant; admits candidate `B_i` only when `refinement_ok && vacuity == 0`.
2. **External episodic memory (fail-open sidecar)**: stores strictly negative immune antigens keyed by `(normalized_ast_shape, invariant_pattern, tlcrs_version)` and transitive `evidence_hash`; quarantines until two deterministic counterexamples on source spec `X`; invalidates on input change; recalls on target spec `Y` strictly as advisory warnings or candidate `--tlcrs-witness` probes.

## 6. Non-Negotiable Implementation Criteria

1. Model each core invariant in `formal/tla/` and `formal/spock/` (`*Ok*` and `*Bug*` pairs) before editing Rust.
2. Guard `u64` frontier deduplication with full-state equality.
3. Enforce CI license firewall checks blocking forbidden external or `AGPL` terms in `tlc-rs` crates and `deny.toml`.
4. Emit `ONTOLOGY_DOMAIN_DRIFT` whenever `Impl` or `map.json` drops or splits a `@domain` concept.
5. Register every new exit code officially and regenerate `golden/help-seals.tsv` via `xtask help-seal`.

## 7. Kanban Execution Map

| Epic | Sprint | Cards | CardTasks | Scope |
| :--- | :--- | :--- | :---: | :--- |
| `EP-WAVE5-001` | `SP-WAVE5-001` | `CD-W5-001`, `CD-W5-002`, `CD-W5-003` | `9` | Roadmap, Wave 5.1 formal models, native directives, history check, transitive `evidence_hash`, blueprint JSON |
| `EP-WAVE5-001` | `SP-WAVE5-002` | `CD-W5-004`, `CD-W5-005`, `CD-W5-006` | `9` | Waypoint witness, refinement gate, extracted MCP handlers, license firewall, docs, help seals, regressions |
| `EP-WAVE5-002` | `SP-WAVE5-003` | `CD-W5-007`, `CD-W5-008`, `CD-W5-009` | `7` | Trace frontier models, bounded JSONL parser, fail-closed trace validation, map init, batch MCP, docs, fuzz tests |
| `EP-WAVE5-003` | `SP-WAVE5-004` | `CD-W5-010`, `CD-W5-011` | `5` | Inductive gap models, 3-way CTI classifier, docs, help seals, release gate |

Total tracked work: **`3` Epics, `4` Sprints, `11` Cards, `30` CardTasks**.

