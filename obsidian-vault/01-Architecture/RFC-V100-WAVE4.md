---
title: RFC — v1.0.0 Beyond-TLC Wave 4 (Temporal Soundness, Theorem Provers, and Symbolic Expressiveness)
project: tlc-rs
version: v1.0.0-draft
updated: 2026-12-29
---

# RFC: `v1.0.0` Beyond-TLC Wave 4

This RFC defines the `v1.0.0` roadmap for `tlc-rs`.
Wave 3 (`v0.9.0`) delivered all `10` original Beyond-TLC tracks in one unified binary.
Wave 4 expands three axes: temporal soundness, theorem prover bridges, and expressiveness beyond explicit finite graphs.

## 1. Scope and Phased Roadmap

| Phase | Track | Capability | Target Crate | Flag / Mode |
| :--- | :--- | :--- | :--- | :--- |
| `1` | `4A` | Runtime semantic vacuity checker (`2E+`) | `tla-check`, `tla-cli` | `--tlcrs-check-vacuity[=warn\|strict\|off]` |
| `1` | `4B` | Causal closure diagnostics (`1B+`), general `P` in `P => [][A]_v` (`1C+`), modular assume-guarantee (`2A+`) | `tla-check` | Default ON under `--tlcrs-ext` |
| `2` | `4C` | Semantic TLA+ to Lean 4 translation with tactic obligations (`3C+`) | `ontology/` | `--tlcrs-ontology-lean` |
| `2` | `4D` | Inductive invariant checker (`Init => Inv`, `Inv /\ Next => Inv'`), SMT-LIB2 export, `DRAT`/`LRAT` certificates (`3A+`) | `tla-check`, `ext/` | `--tlcrs-inductive`, `--tlcrs-proof-cert` |
| `3` | `4E` | `\EE` liveness witnesses, `VIEW` support, refinement synthesis (`3A+`), on-the-fly symmetry liveness (`2C+`) | `tla-check` | Default ON under `--tlcrs-ext` |
| `3` | `4F` | Hybrid `BMC` + *k*-induction / `IC3-PDR`, clock-zone DBM, `flat-jit` `\cdot` (`2B+`), nested `1A+` reorder | `tla-check`, `jit/`, `ext/` | `--tlcrs-engine=symbolic` |

## 2. Hexagonal Architecture and Supply-Chain Boundaries

1. Keep core domain crates (`tla-intern`..`tla-pcal`) and `xtask` at `0` external crates.
2. Isolate external prover, SMT-LIB2, and RDF/Lean adapters inside `ext/` and `ontology/`.
3. Pin each external crate to an exact version (`=X.Y.Z`) in adapter manifests and root `deny.toml`.
4. Do not add `unsafe` blocks outside allowlisted adapter files.
5. Keep every Rust source file at `LOC <= 540` lines with `0` comments.
6. Preserve `100%` classic TLC `1.8.0` parity when opt-out flags (`=off`) and `TLCRS_ENGINE=interp` are set.
7. Model core invariants in `formal/spock/` before editing checker or evaluator crates.

## 3. Phase 1 Track `4A`: Runtime Semantic Vacuity Checker

Track `4A` upgrades `2E` from static syntactic checks to runtime semantic witness checks.
Classic TLC reports `exit 0` even when implication antecedents or fairness actions never activate.

### 3.1 CLI and Environment Contract

| Flag / Variable | Values | Default | Behavior |
| :--- | :--- | :--- | :--- |
| `--tlcrs-check-vacuity` | `off`, `warn`, `strict` (bare flag = `warn`) | `off` (Phase 1) | Calibrated for default `warn` before `v1.0.0` |
| `TLCRS_CHECK_VACUITY` | `off`, `warn`, `strict` | `off` | Environment fallback when the CLI flag is absent |

### 3.2 Finding Codes

| Code | Source Obligation | Detection Condition |
| :--- | :--- | :--- |
| `VACUOUS_INVARIANT_ANTECEDENT` | `P => Q` or `\A x \in S : P(x) => Q(x)` in `INVARIANT` | `P` never holds under enclosing guards across all reachable states |
| `VACUOUS_LEADSTO_ANTECEDENT` | `P ~> Q` in `PROPERTY` (`level(P) <= 1`) | `P` never holds in any reachable state |
| `VACUOUS_FAIRNESS_NEVER_ENABLED` | `WF_v(A)` or `SF_v(A)` in `SPEC` | `ENABLED <<A>>_v` never holds in any reachable state |

### 3.3 Soundness and Exit Contract

1. Run vacuity probes only during exhaustive BFS without `-simulate` or `-dfid`.
2. Refuse `-simulate` and `-dfid` with exit `2` when `--tlcrs-check-vacuity` is active.
3. Wrap probe evaluation in silenced output and paused coverage contexts.
4. Do not emit vacuity verdicts when the search stops early, hits a limit, or finds a model error.
5. Do not emit vacuity verdicts when `--tlcrs-check-vacuity=off` is active.
6. In `warn` mode, print deterministic `Warning: [CODE]` lines to `stderr` and keep exit `0`.
7. In `strict` mode, print `Error: [CODE]` lines, suppress `No error has been found`, and exit `5` (`VACUITY_DETECTED`, `proof=no`).

## 4. Formal Verification Matrix

| Track | Spock Model | Independent Oracle | Acceptance Criterion |
| :--- | :--- | :--- | :--- |
| `4A` | `formal/spock/ext_semantic_vacuity.spock` | Directed CLI and parallel BFS oracle suite | `0` false vacuity reports on partial runs; `exit 5` with `proof=no` in `strict` mode |
| `4B` | `formal/spock/ext_assume_guarantee.spock` | Monolithic product comparison | Modular verdict matches monolithic check; causal fairness witness replays cleanly |
| `4C` | `formal/spock/ext_lean_translation.spock` | Lean 4 kernel typecheck (`lean`) | Generated Lean 4 module compiles and checks target obligations |
| `4D` | `formal/spock/ext_inductive_drat.spock` | Independent `DRAT`/`LRAT` and SMT verifier | Every `UNSAT` decision carries a verified proof certificate |
| `4E` | `formal/spock/ext_te_liveness.spock` | Brute-force lasso witness enumerator | `100%` agreement on `\EE` safety and liveness refinement witnesses |
| `4F` | `formal/spock/ext_symbolic_bmc.spock` | Explicit BFS cross-check on bounded depths | `0` verdict mismatches across BFS, `BMC`, and *k*-induction |

## 5. Phased Execution and Release Gates

1. Implement each track on its own topic branch (`feat/wave4-<track>-<slug>`) from `next`.
2. Verify `spock check --no-cache formal/spock/` before opening any Pull Request.
3. Run `python3 scripts/governance-check.py --base next` and verify `0` violations.
4. Run `eval-check`, `check-check`, `cli-check`, `critical-check`, and `verify-beyond-tlc.py`.
5. Run `scripts/examples-parity.py` before cutting `rc/v1.0.0`.
6. Do not merge or tag `v1.0.0` without explicit owner authorization and passing required checks.
