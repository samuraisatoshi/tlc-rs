---
title: RFC — v0.8.0 Beyond-TLC Wave 3 (Hidden Witnesses, Exact Reals, Ontology Bridge)
project: tlc-rs
version: v0.8.0-draft
updated: 2026-12-25
---

# RFC: `v0.8.0` Beyond-TLC Wave 3 (`ext/` and `ontology/` Isolated Workspaces)

This RFC defines the architecture, crate selection, opt-in CLI contract, and independent verification oracles for Wave 3.
Wave 2 (`v0.7.0`) raised the Hillel Wayne Beyond-TLC challenge score to `7 / 10`.
Wave 3 (`v0.8.0`) targets `10 / 10` while keeping the core `tlc-rs` artifact at zero external crates (`AGENTS.md` §3).

## 1. Scope and Objectives

| ID | Feature | Workspace | Opt-In Flag | Goal |
| :--- | :--- | :--- | :--- | :--- |
| `3A` | Temporal existential `\EE` and refinement witnesses | core (`tla-check`) | `--tlcrs-ext` | Search hidden-variable witnesses with native safe-Rust `CdclOracle` and verify them in `tlc-rs` |
| `3B` | Exact `Reals` and unbounded arithmetic | `ext/` | `--tlcrs-ext` | Eliminate `i32` overflow and IEEE 754 rounding drift |
| `3C` | Ontology alignment and proof-assistant bridge | `ontology/` | `--tlcrs-ontology` | Query `Impl` to `Abstract` mappings, blast radius, and export Lean 4 obligations |

Default runs without opt-in flags preserve `100%` classic `tlc2.TLC` behavior and `TLC 1.8.0` parity.

## 2. Isolated Workspace Crate Evaluation (`AGENTS.md` §3)

All external crates live strictly inside `ext/` or `ontology/` behind hexagonal ports and adapters.
Each crate requires owner approval in a Pull Request and an exact version pin in that workspace's `deny.toml`.

| Domain | Candidate Crate | License | Pure Rust / No C Toolchain | Decision |
| :--- | :--- | :--- | :---: | :--- |
| SAT / CEGIS (`3A`) | Native `CdclOracle` (`tla-check`) | `MIT` | Yes (`0` external crates, `0` `unsafe`) | **Approved** |
| SAT ecosystem (`3A`) | `batsat` | `MIT` | Yes (optional future `ext/` adapter) | Optional alternative |
| C/C++ SAT (`3A`) | `cadical`, `kissat` | `MIT` | No (`build.rs` C/C++) | **Rejected** |
| Exact arithmetic (`3B`) | `num-bigint`, `num-rational` | `MIT OR Apache-2.0` | Yes | **Approved candidate** |
| RDF / SPARQL (`3C`) | `oxrdf`, `oxttl` | `MIT OR Apache-2.0` | Yes (`0` C/C++, no RocksDB) | **Approved candidate** |
| RDF toolkit (`3C`) | `sophia` | `Apache-2.0 OR CECILL-B` | Yes | Secondary option |
| OWL 2 (`3C`) | `horned-owl` | `LGPL-3.0` | Yes | **Rejected** (license policy) |

## 3. Hexagonal Architecture and Boundaries

1. Keep `tla-value`, `tla-eval`, `tla-check`, `tla-sema`, `tla-syntax`, and `tlc-rs` at `0` external crates.
2. Define core port traits inside `tlc-rs` crates (for example, `WitnessOracle`, `ExactNumber`, `OntologyExporter`).
3. Implement adapters inside `ext/` and `ontology/` without leaking external crate types into core crates.
4. Ship optional dual artifacts (`tlc-rs-ext`, `tlc-rs-ontology`) following the `jit/` (`tlc-rs-jit`) pattern.
5. Keep every Rust source file at `LOC <= 540` lines with `0` comments in added or modified Rust lines.

### 3.1 Wave `3A`: `\EE` Hidden-Variable Refinement Witnesses

1. Parse and classify `\EE h : Spec(v, h)` formulas when `--tlcrs-ext` is active.
2. Encode bounded history/refinement constraints as CNF clauses via the `WitnessOracle` port.
3. Solve candidate witness sequences with native safe-Rust `CdclOracle` in `tla-check` (optional `batsat` adapter in `ext/` only if needed later).
4. Verify every returned witness trace independently using `tlc-rs`'s exact transition evaluator.
5. Reject unrefinable models with a deterministic `5W2H` and `tlcrs.trace.v1` diagnostic showing the failing step.

### 3.2 Wave `3B`: Exact `Reals` and Unbounded Arithmetic

1. Define an `ExactNumber` port for arbitrary-precision integers and rationals (`+`, `-`, `*`, `/`, `<`, `=`).
2. Implement the adapter using `num-bigint` and `num-rational` inside `ext/`.
3. Route `Reals` expressions to `ExactNumber` only when `--tlcrs-ext` is enabled.
4. Keep classic `TLC 1.8.0` `i32` overflow and integer-module errors unchanged when `--tlcrs-ext` is off.

### 3.3 Wave `3C`: Ontology Alignment and Proof-Assistant Bridge

1. Define an `OntologyExporter` port emitting spec entities, variables, invariants, and refinement edges.
2. Serialize and query RDF triples via `oxrdf` and `oxttl` inside `ontology/` (avoiding `oxigraph` default `rocksdb` feature).
3. Check `Impl` -> `Abstract` coverage gaps (missing refinement mappings, unverified invariants, disconnected states).
4. Export deterministic Lean 4 / Teko skeleton obligations for human or prover completion.
5. Keep `ukar` `Ontology` synchronized at `0` drift on every PR touching core semantics.

## 4. Formal Verification and Independent Oracles

| ID | Spock Model | Independent Oracle | Acceptance Criterion |
| :--- | :--- | :--- | :--- |
| `3A` | `formal/spock/ext_refinement_witness.spock` | Brute-force finite-state witness enumerator | `100%` agreement on refinable and unrefinable specs; every emitted witness verifies in `tlc-rs` |
| `3B` | `formal/spock/ext_exact_reals.spock` | Algebraic property suite (ring/field axioms) | Exact rational division, commutativity, associativity, and `0` rounding drift |
| `3C` | `formal/spock/ext_ontology_bridge.spock` | RDF/SPARQL round-trip and negative gap corpus | `0` dropped edges; detects every injected missing mapping and invariant gap |

## 5. Phased Execution Plan

| Phase | Branch / Scope | Dependency | Gate |
| :--- | :--- | :--- | :--- |
| `0` | Scaffold `ext/` and `ontology/` workspaces, `deny.toml`, and core ports | Owner PR sign-off on `deny.toml` | `cargo deny check`, `0` external core crates |
| `1` (parallel) | Implement `3B` (Exact `Reals`) and `3C` (Ontology + Lean 4 export) | Phase `0` | Spock + independent oracles + `CI (Tier 1)` |
| `2` | Implement `3A` (`\EE` refinement witness search via native `CdclOracle`) | Phase `0` | Exhaustive enumerator parity + verified witness traces |
| `3` | Update `agent-help.txt`, `help-seals.tsv`, `PROJECT-STATUS.md`, and run `pre-rc-gate.sh` | Phases `1`, `2` | `6/6 PRE_RC_GATE_OK`, `0` ontology drift |

## 6. Explicit Non-Goals

1. Do not add any external crate to the core `tlc-rs` workspace or `Cargo.lock`.
2. Do not accept `LGPL`, `GPL`, or C/C++ `build.rs` dependencies in `ext/` or `ontology/`.
3. Do not trust an unverified SAT witness without re-checking every transition in `tlc-rs`.
4. Do not alter classic `TLC 1.8.0` CLI behavior when opt-in flags are off.
