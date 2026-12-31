---
title: RFC — v0.10.x Beyond-TLC Wave 4 (Temporal Soundness, Theorem Provers, and Symbolic Expressiveness)
project: tlc-rs
version: v0.10.0-draft
updated: 2026-12-30
---

# RFC: `v0.10.x` Beyond-TLC Wave 4

This RFC defines the Wave 4 minor-version roadmap (`v0.10.x`, `v0.11.x`, and later) for `tlc-rs`.
`tlc-rs` advances through minor versions until the repository owner declares `v1.0.0` maturity.
Wave 3 (`v0.9.x`) delivered all `10` original Beyond-TLC tracks in one unified binary.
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
7. Model core invariants in `formal/tla/` (verified with `tlc-rs`) and `formal/spock/` before editing checker or evaluator crates.

## 3. Phase 1 Track `4A`: Runtime Semantic Vacuity Checker

Track `4A` upgrades `2E` from static syntactic checks to runtime semantic witness checks.
Classic TLC reports `exit 0` even when implication antecedents or fairness actions never activate.

### 3.1 CLI and Environment Contract

| Flag / Variable | Values | Default | Behavior |
| :--- | :--- | :--- | :--- |
| `--tlcrs-check-vacuity` | `off`, `warn`, `strict` (bare flag = `warn`) | `off` (Phase 1) | Calibrated for default `warn` in a later minor release |
| `TLCRS_CHECK_VACUITY` | `off`, `warn`, `strict` | `off` | Environment fallback when the CLI flag is absent |

### 3.2 Finding Codes

| Code | Source Obligation | Detection Condition |
| :--- | :--- | :--- |
| `VACUOUS_INVARIANT_ANTECEDENT` | `P => Q` or `\A x \in S : P(x) => Q(x)` in `INVARIANT` | `P` never holds under enclosing guards across all reachable states |
| `VACUOUS_LEADSTO_ANTECEDENT` | `P ~> Q` in `PROPERTY` (`level(P) <= 1`) | `P` never holds in any reachable state |
| `VACUOUS_FAIRNESS_NEVER_ENABLED` | `WF_v(A)` or `SF_v(A)` in `SPEC` | `ENABLED <<A>>_v` never holds in any reachable state |

### 3.3 Soundness and Exit Contract

1. Run vacuity probes only during exhaustive BFS without `-recover`, `-simulate`, or `-dfid`.
2. Refuse `-recover`, `-simulate`, and `-dfid` with exit `2` when `--tlcrs-check-vacuity` is active.
3. Wrap probe evaluation in silenced output and paused coverage contexts.
4. Do not emit vacuity verdicts when the search stops early, hits a limit, or finds a model error.
5. Do not emit vacuity verdicts when `--tlcrs-check-vacuity=off` is active.
6. In `warn` mode, print deterministic `Warning: [CODE]` lines to `stderr` and keep exit `0`.
7. In `strict` mode, print `Error: [CODE]` lines, suppress `No error has been found`, and exit `5` (`VACUITY_DETECTED`, `proof=no`).

## 4. Phase 1 Track `4B`: Temporal Soundness (`1B+`, `1C+`, `2A+`)

Track `4B` strengthens temporal soundness under `--tlcrs-ext` without breaking classic TLC `1.8.0` parity (`=off`).

| Sub-Track | Capability | Module | Formal Bound / Guarantee |
| :--- | :--- | :--- | :--- |
| `1B+` | Causal closure diagnostics (`no_outgoing_cycle`, `syntactic_contradiction`, `individual_unsatisfiable`, `conflicting_assumptions`) | `tla-check/src/liveness/machine_closure_diag.rs` | Deletion-based MUS over tagged fairness conjuncts (`<= 32` conjuncts) |
| `1C+` | General `P` (state, action, temporal, `[]`-wrapped) in `P => [][A]_v` and `<><<A>>_v` | `tla-check/src/liveness/action_mask.rs`, `tb_graph.rs`, `tb_par.rs`, `ext_views.rs` | Action-aware tableau edges; spills `even_action > 8` to tableau |
| `2A+` | Hypothesis implications `H => (E -+-> G)` and modular Abadi-Lamport discharge | `tla-check/src/liveness/assume_guarantee.rs`, `assume_guarantee_fair.rs` | Circular safety lag sound; circular liveness dependencies rejected |

### 4.1 Soundness Rules

1. Run causal diagnosis only after machine-closure detects a reachable state with no fair continuation.
2. Emit `; cause=<kind> [<minimal_core>]` in the machine-closure violation message for stdout, `--tlcrs-llm`, `--tlcrs-trace-json`, and MCP.
3. Evaluate tableau action predicates on each outgoing transition `(u, q) -> (v, q')` in both `CompactBehaviorGraph` and `BEGraph`.
4. Reject `H => (E -+-> G)` when `H` or the conclusion contains non-safety operators (`<>`, `WF`, `SF`, `~>`).
5. Reject modular assume-guarantee proofs that contain a cycle in `liveness_depends_on`.
6. Fail closed (`ModularVerdict::FormulaRejected`) when a safety formula exceeds `MAX_SAFETY_NODES`.

## 5. Phase 2 Track `4C`: Semantic TLA+ to Lean 4 Translation (`3C+`)

Track `4C` upgrades `--tlcrs-ontology-lean` from abstract skeletons to typed scalar semantics with sound tactic proofs.

| Component | Module | Guarantee |
| :--- | :--- | :--- |
| Typed IR | `tla-sema/src/ontology_lean_ir.rs` | `Int`, `Bool`, `String` scalar AST plus fail-closed `Opaque` status |
| Type Inference | `tla-sema/src/ontology_lean_types.rs` | Fixed-point inference across `Init`, `Next`, `INVARIANT`, `ASSUME`, and `.cfg` |
| Translator | `tla-sema/src/ontology_lean_extract.rs`, `ontology_lean_sets.rs` | Logic, arithmetic, `UNCHANGED`, `IF`, `CASE`, sets, quantifiers, refinements |
| Sound Pre-Verifier | `tla-sema/src/ontology_lean_prove.rs`, `ontology_lean_atoms.rs` | Bounded DNF + exact `i128` Fourier-Motzkin + congruence closure |
| Lean 4 Emitter | `tla-sema/src/ontology_lean_emit.rs`, `ontology_lean_emit_ref.rs` | Zero `sorry`, zero `axiom`, zero Lean 4.37.1 warnings (`proof=no` static stage) |

### 5.1 Soundness Rules

1. Do not emit `theorem auto_*` unless `can_auto_discharge` proves every DNF branch unsatisfiable.
2. Drop positive-polarity `Implies` and `Iff` premises in the pre-verifier to match pure Lean 4 core tactics.
3. Reject `Quant`, `Div`, `Mod`, non-linear `Mul`, and symbolic constants from auto-discharge.
4. Emit `theorem concreteProofObligations` only when every invariant `init` and `next` obligation discharges.
5. Fail closed to `Opaque` for compound values or conflicting variable types while keeping the abstract skeleton valid.

## 6. Phase 2 Track `4D`: Inductive Checker, SMT-LIB2, and `DRAT`/`LRAT` Certificates (`3A+`)

Track `4D` adds `--tlcrs-inductive`, `--tlcrs-inductive-smt`, and `--tlcrs-proof-cert` for inductive invariance and certified SAT/LIA decisions.

| Component | Module | Guarantee |
| :--- | :--- | :--- |
| Proof Verifiers | `tla-check/src/proof_cert.rs` | Independent hint-checked `LRAT` and RUP `DRAT` verifiers (`0` external crates) |
| Certified CDCL | `tla-check/src/cdcl_oracle.rs`, `cdcl_lrat.rs` | Emits `LRAT`/`DRAT` proofs; fails closed if `verify_lrat` rejects |
| `3A+` Wiring | `tla-check/src/liveness/temporal_exists.rs`, `run.rs` | Records verified `LRAT`/`DRAT` certificates during `\EE` checks |
| SMT-LIB2 Export | `tla-check/src/inductive/smt2.rs` | Deterministic `QF_LIA`/`QF_NIA`/`QF_SLIA`/`ALL` obligations |
| Inductive Solver | `tla-check/src/inductive/{solver,lin_form,bool_cnf,lia_cert,cti}.rs` | Exact DNF, `i128` GCD+FM certificates, Tseitin `LRAT`, verified CTI |
| CLI & Assurance | `tla-cli/src/inductive_cmd.rs`, `inductive_render.rs` | Exits `0` (`proof=yes`), `12` (`CTI`), `7` (`INCONCLUSIVE`), `2` (`REFUSED`) |

### 6.1 Soundness Rules

1. Do not report `INDUCTIVE_PROVED` unless every `init` and `step` obligation carries a verified certificate.
2. Do not report `INDUCTIVE_REFUTED` when any assumption or invariant is opaque or when `verify_cti` fails.
3. Fail closed to exit `7` (`INDUCTIVE_INCONCLUSIVE`) on quantifiers, `div`/`mod`, non-linear products, or bound caps.
4. Do not return `CertifiedSatVerdict::Unsat` unless independent `verify_lrat` accepts the proof.
5. Preserve classic TLC `1.8.0` parity when `--tlcrs-ext=off` and inductive flags are absent.

## 7. Formal Verification Matrix

| Track | Formal Model | Independent Oracle | Acceptance Criterion |
| :--- | :--- | :--- | :--- |
| `4A` | `formal/tla/SemanticVacuity.tla`, `formal/spock/ext_semantic_vacuity.spock` | Directed CLI and parallel BFS oracle suite | `0` false vacuity reports on partial runs; `exit 5` with `proof=no` in `strict` mode |
| `4B` | `formal/tla/TemporalSoundness4B.tla`, `formal/spock/ext_temporal_soundness_4b.spock` | Monolithic product comparison and MUS oracle | Modular verdict matches monolithic check; causal fairness witness replays cleanly |
| `4C` | `formal/tla/OntologyLean4C.tla`, `formal/spock/ext_ontology_lean_4c.spock` | Lean 4.37.1 kernel typecheck (`lean`) | Generated Lean 4 module exits `0` with empty `stderr`, zero `sorry`, and sound auto-discharge |
| `4D` | `formal/tla/InductiveProofCert4D.tla`, `formal/spock/ext_inductive_proof_cert_4d.spock` | Independent `DRAT`/`LRAT` verifier and Z3 `4.16.0` | Every `UNSAT` decision carries a verified proof certificate; zero Z3 disagreements |
| `4E` | `formal/tla/Wave4EWitnessSym.tla`, `formal/spock/ext_wave4e_witness_sym.spock` | Brute-force lasso witness enumerator (`160` randomized cases) | `100%` agreement on `\EE` safety/liveness, sound `VIEW`, and `2C+` coset quotient |
| `4F` | `formal/tla/Wave4FSymbolicEngine.tla`, `formal/spock/ext_wave4f_symbolic_engine.spock` | Explicit BFS cross-check on bounded depths + `flat-jit` vs `interp` | `0` verdict mismatches across BFS, `BMC`, *k*-induction, `IC3-PDR`, `DBM`, and `flat-jit` `\cdot` |

## 8. Phased Execution and Release Gates

1. Implement each track on its own topic branch (`feat/wave4-<track>-<slug>`) from `next`.
2. Verify formal `formal/tla/*.cfg` models with `tlc-rs` and `spock check --no-cache formal/spock/`.
3. Run `python3 scripts/governance-check.py --base next` and verify `0` violations.
4. Run `eval-check`, `check-check`, `cli-check`, `critical-check`, and `verify-beyond-tlc.py`.
5. Run `scripts/examples-parity.py` before cutting each minor release candidate.
