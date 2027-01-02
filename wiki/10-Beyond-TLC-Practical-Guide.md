# Chapter 10 — Beyond-TLC Technical Guide

> **LLM Edition**: Read [`10-Beyond-TLC-Practical-Guide-LLM`](./10-Beyond-TLC-Practical-Guide-LLM) for the compact symptom-to-flag routing table.

This chapter responds directly to Hillel Wayne's December 2026 article, *"My challenge to everyone making TLA+ model checkers"*.
Wayne notes that faster TLC clones validate against TLC and inherit all TLC limits.
Unified `tlc-rs v0.10.1` enables `Auto` (`flat-jit`), `--tlcrs-ext`, `--tlcrs-check-machine-closure`, and `--tlcrs-audit=warn` by default with zero flags.
Pass `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` with `TLCRS_ENGINE=interp` for `100%` classic **Java TLC `1.8.0`** parity.
`tlc-rs v0.11.0` delivers `10` Beyond-TLC extensions, Wave 4 (`4A`–`4F`), Wave 5 (`5.1`–`5.3`), and transparent exact domain compaction (`2D`) in one binary.

Every excerpt below comes from a runnable `.tla` and `.cfg` pair in [`examples/10-beyond-tlc/`](../examples/10-beyond-tlc/README.md).
The mission scenarios model an orbital booster launch, droneship landing, GPU cluster scheduling, instant-payment escrow, and multi-bank settlement.
Run `python3 examples/10-beyond-tlc/verify-beyond-tlc.py` to reproduce `BEYOND_TLC_EXAMPLES_OK 10/10` locally.
See [`BEYOND-TLC-SCORECARD.md`](https://github.com/samuraisatoshi/tlc-rs/blob/main/obsidian-vault/02-Verification/BEYOND-TLC-SCORECARD.md) for the CI scorecard.

---

## 1. Failure-Mode-to-Extension Map

Match the specification failure mode or modeling requirement to its unified `tlc-rs` mode or flag:

```mermaid
flowchart LR
    P1["Conjunct order, action composition, or exact rationals"] --> T1["Tracks 1A / 2B / 3B"] --> F1["Default ON (--tlcrs-ext=off disables)"]
    P2["Non-closed fairness, action liveness, assume-guarantee, or SYMMETRY cycles"] --> T2["Tracks 1B / 1C / 2A / 2C"] --> F2["Default ON (=off disables)"]
    P3["Refinement under hidden protocol variables"] --> T3["Track 3A"] --> F3["Default ON (CDCL witnesses)"]
    P4["Vacuous invariants, dead state, or vocabulary drift"] --> T4["Tracks 2E / 3C"] --> F4["Default warn / --tlcrs-audit-strict / --tlcrs-ontology"]
    P5["Sparse finite domains inflate state memory"] --> T5["Track 2D"] --> F5["Automatic tla-layout compaction"]
```

---

## 2. Theme A — Expressive Action Relations and Exact Arithmetic

### `1A` — Def-Use Conjunct Reordering (Default ON)

Verified scenario: [`examples/10-beyond-tlc/1a-booster-propellant/`](../examples/10-beyond-tlc/1a-booster-propellant/).
Classic TLC `1.8.0` evaluates conjuncts strictly top-to-bottom and exits `75` when `lox'` is checked before assignment.

```tla
Ascent ==
    /\ phase = "pad"
    /\ phase' = "ascent"
    /\ lox' >= ReserveLox
    /\ ch4' >= ReserveCh4
    /\ lox' = lox - 40
    /\ ch4' = ch4 - 30
    /\ altitude' = 70
```

By default, `tlc-rs` topologically sorts top-level conjuncts by def-use dependencies before evaluation.
`BoosterPropellantOk.cfg` passes with exit `0` (`6` distinct states, `24 ms`).
`BoosterPropellantBug.cfg` catches the reserve breach with exit `12` (`16 ms`).
Pass `--tlcrs-ext=off` to restore the classic `exit 75` error.
**Scope limit**: Reordering applies to top-level conjuncts plus nested `\/`, `IF`, and `\E` in `flat-jit` (`1A+`); cycles and side-effect calls keep source order.

### `2B` — Action Composition `\cdot` and `ENABLED Next^+` (Default ON)

Verified scenario: [`examples/10-beyond-tlc/2b-atomic-burn-sequence/`](../examples/10-beyond-tlc/2b-atomic-burn-sequence/).
Classic TLC `1.8.0` rejects relational action composition `\cdot` with exit `75`.

```tla
NextOk  == (PreChill \cdot MainIgnite) \/ Cutoff \/ Hold
NextBug == (PreChill \cdot MainIgnite) \/ HotIgniteBug \/ Cutoff \/ Hold

ThermalSafety == (thrust > 0) => (chamberTemp <= -150)
```

By default, `PreChill \cdot MainIgnite` runs as one atomic macro-step with no unchilled firing state.
`AtomicBurnOk.cfg` passes with exit `0` (`3` distinct states, `17 ms`).
`AtomicBurnBug.cfg` catches `HotIgniteBug` violating `ThermalSafety` with exit `12` (`18 ms`).
**Scope limit**: Runs in `flat-jit` up to composition depth `4` (`2B+`); unsupported shapes fall back to `interp` capped at `100,000` intermediate states.

### `3B` — Exact `Reals` Rationals to `10^96` (Default ON)

Verified scenario: [`examples/10-beyond-tlc/3b-exact-orbital-fuel-split/`](../examples/10-beyond-tlc/3b-exact-orbital-fuel-split/).
Classic TLC `1.8.0` rejects `Reals` division `/` with exit `75`.
IEEE 754 floating-point math drifts on thirds and sixths, breaking stage mass conservation invariants.

```tla
EXTENDS Reals

ScaleUp ==
    /\ step < 4
    /\ step' = step + 1
    /\ totalMass' = totalMass * totalMass
    /\ stage1' = (totalMass * totalMass) * (1 / 2)
    /\ stage2' = (totalMass * totalMass) * (1 / 3)
    /\ reserve' = (totalMass * totalMass) * (1 / 6)

ConservationInv == stage1 + stage2 + reserve = totalMass
```

Unified `tlc-rs` uses exact `BigRational` arithmetic up to `10^96` by default.
`ExactOrbitalFuelSplitOk.cfg` passes with exit `0` (`5` distinct states, `19 ms`).
`ExactOrbitalFuelSplitBug.cfg` detects the conservation leak (`LeakBugInv`) with exit `12` (`16 ms`).
Pass `--tlcrs-ext=off` to restore classic `i128` limits.
**Scope limit**: Covers exact rationals (`Q`) and `Infinity`; does not cover irrationals or dense continuous real-time clocks.

---

## 3. Theme B — Temporal Soundness and Compositional Contracts

### `1B` — Fairness Machine-Closure Linter (Default ON)

Verified scenario: [`examples/10-beyond-tlc/1b-booster-abort-closure/`](../examples/10-beyond-tlc/1b-booster-abort-closure/).
During ascent, the Flight Termination System (`FtsAbort`) can terminate the booster into `"fts_abort"` with no landing path.

```tla
UnclosedSpec == Init /\ [][Next]_vars /\ <>(phase = "landed")
ClosedSpec   == Init /\ [][Next]_vars /\ WF_vars(Liftoff) /\ WF_vars(NominalMeco) /\ WF_vars(Land)
MissionEnds  == <>(phase \in {"landed", "fts_abort"})
```

Classic TLC `1.8.0` exits `0` on `BoosterAbortUnclosed.cfg` without reporting non-machine-closed fairness.
By default, `tlc-rs` rejects `BoosterAbortUnclosed.cfg` with exit `13` (`20 ms`).
`BoosterAbortClosed.cfg` passes with exit `0` (`5` distinct states, `18 ms`).
Pass `--tlcrs-check-machine-closure=off` to disable closure checking.
**Scope limit**: Applies to finite explored state graphs only.

### `1C` — Temporal Action Equations `<><<A>>_v` and `P => [][A]_v` (Default ON)

Verified scenario: [`examples/10-beyond-tlc/1c-stage-separation-lock/`](../examples/10-beyond-tlc/1c-stage-separation-lock/).
Classic TLC `1.8.0` rejects `<><<StageSep>>_vars` and `P => [][AllowedStep]_vars` with exit `255`.

```tla
AllowedStep == StageSep \/ EntryBurn \/ LandingTouchdown \/ TelemetryOnly
SepMilestone == <><<StageSep>>_vars
SafeLock == (phase = "ascent") => [][AllowedStep]_vars
```

In TLA+, `P => [][A]_v` evaluates precondition `P` at the initial state.
By default, `StageSeparationOk.cfg` passes with exit `0` (`4` distinct states, `16 ms`).
`StageSeparationBug.cfg` adds `UncommandedValveVent` after touchdown and fails with exit `13` (`19 ms`).
**Scope limit**: Under `--tlcrs-ext` (`1C+`), precondition `P` accepts state, action, temporal, and `[]`-wrapped formulas via action-aware tableau checking.

### `2A` — While-Plus `-+->` Assume-Guarantee (Default ON)

Verified scenario: [`examples/10-beyond-tlc/2a-droneship-telemetry-contract/`](../examples/10-beyond-tlc/2a-droneship-telemetry-contract/).
Classic TLC `1.8.0` rejects `-+->` with exit `255`.
While-plus requires guarantee `G` to hold across every prefix while assumption `A` remains true, including the transition where `A` breaks.
```tla
ContractOk  == [](imuDrift <= MaxDrift) -+-> [](lateralErr <= PadRadius)
ContractBug == [](imuDrift <= MaxDrift) -+-> [](lateralErr < PadRadius - 1)
```

In `DroneshipContract.tla`, `SensorDegrade` violates `imuDrift <= MaxDrift` before `LateralExcursion` breaches `PadRadius`.
By default, `DroneshipContractOk.cfg` passes with exit `0` (`5` distinct states, `17 ms`).
`DroneshipContractBug.cfg` detects the premature lateral breach with exit `13` (`17 ms`).
Per *Specifying Systems* §10.7 and §16.2.4, `M -+-> E` tests safety closure `C(M)`, so `FALSE -+-> <>P` holds trivially.
Track `2A+` also verifies hypothesis implications `H => (E -+-> G)` and modular Abadi-Lamport safety discharge while rejecting circular liveness dependencies.
**Scope limit**: Applies to finite-state checking only.
### `2C` — Sound `SYMMETRY` Liveness (Default ON)

Verified scenario: [`examples/10-beyond-tlc/2c-gpu-cluster-symmetry/`](../examples/10-beyond-tlc/2c-gpu-cluster-symmetry/).
Under `SYMMETRY`, classic TLC `1.8.0` emits warning `2279` because quotient graphs lose per-node identity along cycles.

```tla
CONSTANTS g1, g2
Nodes == {g1, g2}
Sym == Permutations(Nodes)
EventualStability == <>[][owner' = owner]_vars
```

By default, `tlc-rs` runs Emerson-Sistla orbit lifting with `0` warning `2279`.
`GpuClusterBug.cfg` catches lease ping-pong starvation with exit `13` (`18 ms`).
`GpuClusterOk.cfg` passes with exit `0` (`1` orbit state, `24 ms`).
**Scope limit**: Lifted concrete graph stops at `2,000,000` states.

---

## 4. Theme C — Refinement Proofs, Static Quality Gates, and Ontology Handoff

### `3A` — Temporal Existential `\EE` Refinement Witnesses (Default ON)

Verified scenario: [`examples/10-beyond-tlc/3a-distributed-settlement-refinement/`](../examples/10-beyond-tlc/3a-distributed-settlement-refinement/).
Classic TLC `1.8.0` rejects temporal existential quantification `\EE` with exit `255`.

```tla
RefinesAtomicSettlement ==
    \EE ledgerStatus :
        (ledgerStatus = "pending")
        /\ [](ledgerStatus \in {"pending", "prepared", "settled", "reversed"})
        /\ [][(ledgerStatus' = ledgerStatus)
              \/ (ledgerStatus = "pending" /\ ledgerStatus' \in {"prepared", "settled", "reversed"})
              \/ (ledgerStatus = "prepared" /\ ledgerStatus' \in {"settled", "reversed"})]_ledgerStatus
        /\ [](tmState = "settled" => ledgerStatus = "settled")
        /\ [](ledgerStatus = "settled" => \A b \in Banks : bankState[b] \in {"prepared", "settled"})
        /\ [](ledgerStatus = "settled" => ~(\E b \in Banks : bankState[b] = "reversed"))
```

By default, the native CDCL witness engine checks `TwoPhaseSettlementOk.cfg` in `18 ms` (`56` distinct states, exit `0`).
`TwoPhaseSettlementBug.cfg` drops `tmPrepared = Banks` from `TMCommit` and fails with exit `13` (`18 ms`).
Positive-polarity implication `Spec => (\EE h : ...)` works when the left operand matches the configured `SPECIFICATION` root.
**Scope limit**: Supports finite-domain safety and liveness witnesses (`4E`: `<= 512` tuples, `<= 500k` SAT vars). Accepts sound var/tuple `VIEW`; refuses lossy `VIEW` and `-dfid`.

### `2E` — Static Pre-Proof Spec Auditor (Default `warn` / `--tlcrs-audit-strict`)

Verified scenario: [`examples/10-beyond-tlc/2e-payment-escrow-audit/`](../examples/10-beyond-tlc/2e-payment-escrow-audit/).
Classic TLC `1.8.0` accepts `PaymentEscrowWeak.tla` (`Safety == TRUE` and unused `auditNonce`) with exit `0`.

```sh
tlc-rs --tlcrs-audit --tlcrs-llm=stdout -config PaymentEscrowWeak.cfg PaymentEscrowWeak.tla
tlc-rs --tlcrs-audit --tlcrs-llm=stdout -config PaymentEscrowStrong.cfg PaymentEscrowStrong.tla
tlc-rs --tlcrs-audit-strict -config PaymentEscrowWeak.cfg PaymentEscrowWeak.tla
```

By default, `tlc-rs` emits non-blocking `stderr` warnings (`exit 0`, `--tlcrs-audit=off` suppresses).
With `--tlcrs-audit`, `PaymentEscrowWeak.cfg` exits `5` (`QUALITY_WEAK`, `proof=no`, `15 ms`) with `TRIVIAL_INVARIANT` and `DISCONNECTED_STATE`.
`PaymentEscrowStrong.cfg` exits `0` (`AUDIT_PASS`, `proof=no`, `22 ms`).
Add `--tlcrs-audit-strict` (or `TLCRS_AUDIT_STRICT=1`) in CI to refuse weak specs before BFS starts.
**Scope limit**: Syntactic pre-proof heuristics (`proof=no`), not semantic correctness proof.

### `3C` — Ontology Alignment and Lean 4 Export (`tlc-rs --tlcrs-ontology`)

Verified scenario: [`examples/10-beyond-tlc/3c-flight-ontology-lean/`](../examples/10-beyond-tlc/3c-flight-ontology-lean/).
Classic TLC `1.8.0` checks transitions without exporting semantic graphs or Lean 4 skeletons.

```sh
tlc-rs --tlcrs-ontology --tlcrs-llm=stdout \
  --tlcrs-ontology-turtle flight.ttl \
  --tlcrs-ontology-lean FlightControl.lean \
  -config FlightControlImpl.cfg FlightControlImpl.tla
```

`FlightControlImpl.cfg` exits `0` (`ONTOLOGY_OK`, `33 ms`) and `lean FlightControl.lean` exits `0`.
`FlightControlGap.cfg` flags unmapped `rawSensorDrift` with exit `6` (`ONTOLOGY_GAPS`, `19 ms`).
**Scope limit**: Typed scalar subset (`Int`, `Bool`, `String`) with sound Fourier-Motzkin and congruence auto-discharge (`proof=no`, zero `sorry`); compound values stay `Opaque` in the abstract skeleton.

---

## 5. Theme D — Transparent State-Space Compaction

### `2D` — Exact Discrete Domain Compaction (`tla-layout` + `jit/`)

Sparse discrete sets such as ports or epochs pack into dense indices via `Conv::SparseInt` in `tla-layout` and `jit/`.
The optimization requires zero flags and preserves identical verdicts and state fingerprints.
A/B benchmarks record `1.99x–2.73x` speedup with zero fallbacks.

---

## 6. Theme E — Wave 4 (`4A`–`4F`): Vacuity, Semantic Lean 4, Inductive Proofs, and Symbolic Verification

`tlc-rs v0.10.1` adds six Wave 4 tracks on top of `1A`–`3C`.
Run these commands directly with the unified `tlc-rs` binary:

```sh
# 4A: strict semantic vacuity check (exit 5 on VACUOUS_*_ANTECEDENT or VACUOUS_FAIRNESS_NEVER_ENABLED)
tlc-rs --tlcrs-check-vacuity=strict -config MySpec.cfg MySpec.tla

# 4C: typed scalar Lean 4 semantic export with Fourier-Motzkin / congruence auto-discharge (0 sorry)
tlc-rs --tlcrs-ontology --tlcrs-ontology-lean MySpec.lean -config MySpec.cfg MySpec.tla

# 4D: inductive invariance proof without BFS + SMT-LIB2 + verified LRAT/DRAT proof certificate
tlc-rs --tlcrs-inductive --tlcrs-inductive-smt MySpec.smt2 --tlcrs-proof-cert MySpec.lrat -config MySpec.cfg MySpec.tla

# 4F: hybrid symbolic engine (clock-zone DBM, BMC, k-induction, IC3-PDR; depth 1..=64, default 8)
tlc-rs --tlcrs-engine=symbolic --tlcrs-symbolic-depth=12 -config MySpec.cfg MySpec.tla
```

- **`4B` (`1B+`, `1C+`, `2A+`, default ON)**: adds causal MUS diagnostics (`<= 32` conjuncts) and general `P` in `P => [][A]_v`. Modular Abadi-Lamport checks reject circular liveness.
- **`4E` (`3A+`, `2C+`, default ON)**: adds `\EE` liveness witnesses, CEGIS synthesis, and sound var/tuple `VIEW`. Enables on-the-fly coset-quotient `SYMMETRY` liveness.
- **`4F` (`2B+`, `1A+`, default ON)**: runs action composition `\cdot` in `flat-jit` (`depth <= 4`). Adds nested def-use reordering inside `\/`, `IF`, and `\E`.

---

## 7. Assurance Tiers, Verified Results, and Declared Bounds

Do not treat heuristic outputs (`2E` or `3C`/`4C`) as exhaustive model-checking proofs.
Each Beyond-TLC track runs a valid specification (`exit 0`) and a specification with an injected defect (non-zero detection).
Non-zero exits in the injected-defect column confirm detection (`12` safety, `13` temporal, `5` weak audit or strict vacuity, `6` ontology gap, `7` fail-closed inconclusive).

| Track | Assurance Tier | Classic TLC `1.8.0` | Valid Spec (Pass) | Injected Defect (Caught) | Declared Scope Boundary |
| :---: | :--- | :--- | :--- | :--- | :--- |
| `1A` | Exact Finite-State MC | `exit 75` | `Pass: exit 0` (`6` st) | `Caught: exit 12` | Top-level + `1A+` nested (`\/`, `IF`, `\E`) in `flat-jit`; cycles keep source order |
| `1B` | Exact Finite-State MC | `exit 0` (silent) | `Pass: exit 0` (`5` st) | `Caught: exit 13` | Finite explored state graphs; `1B+` causal MUS (`<= 32` conjuncts) |
| `1C` | Exact Finite-State MC | `exit 255` | `Pass: exit 0` (`4` st) | `Caught: exit 13` | General `P` via action-aware tableau under `--tlcrs-ext` (`1C+`) |
| `2A` | Exact Finite-State MC | `exit 255` | `Pass: exit 0` (`5` st) | `Caught: exit 13` | Finite-state; `2A+` rejects circular liveness dependencies |
| `2B` | Exact Finite-State MC | `exit 75` | `Pass: exit 0` (`3` st) | `Caught: exit 12` | `2B+` `flat-jit` (`depth <= 4`); `interp` fallback capped at `100,000` mid states |
| `2C` | Exact Finite-State MC | `exit 0` (`warn 2279`) | `Pass: exit 0` (`1` st) | `Caught: exit 13` | On-the-fly coset quotient (`2C+`, `CHOOSE` fallback) + `2,000,000` lifted |
| `2D` | Exact Finite-State MC | Baseline | Automatic (`0` flags) | `n/a` (transparent) | Identical fingerprints (`1.99x–2.73x`) |
| `2E` | Syntactic Heuristic (`proof=no`) | `exit 0` (no audit) | `Pass: exit 0` (`def_warn=0`) | `Caught: exit 5` (`QUALITY_WEAK`) | Heuristics only; not semantic proof |
| `3A` | Bounded Temporal Witness | `exit 255` | `Pass: exit 0` (`56` st) | `Caught: exit 13` | `<= 512` tuples; liveness (`<>`, `[]<>`, `<>[]`, `~>`, `WF`, `SF`), CEGIS, sound `VIEW`; no lossy `VIEW`/`-dfid` |
| `3B` | Exact Finite-State MC (`Q`) | `exit 75` | `Pass: exit 0` (`5` st) | `Caught: exit 12` | Exact `Q` to `10^96`; no irrationals or dense time |
| `3C` | Syntactic Heuristic (`proof=no`) | `exit 0` (no export) | `Pass: exit 0` (`lean=0`) | `Caught: exit 6` | Typed scalar Lean 4 subset with tactic proofs (`proof=no`) |
| `4A` | Runtime Semantic Vacuity (`2E+`) | `exit 0` (silent) | `Pass: exit 0` | `Caught: exit 5` (`VACUITY_DETECTED`) | Exhaustive BFS only; refuses `-recover`, `-simulate`, `-dfid` (`exit 2`) |
| `4B` | Temporal Soundness (`1B+`/`1C+`/`2A+`) | `exit 0` / `255` | `Pass: exit 0` | `Caught: exit 13` | Causal MUS `<= 32` conjuncts; finite-state only |
| `4C` | Semantic Lean 4 Export (`3C+`) | N/A | `Pass: exit 0` (`lean=0`) | `Caught: exit 6` | Scalar `Int`/`Bool`/`String` (`0` `sorry`); compound values stay `Opaque` (`proof=no`) |
| `4D` | Certified Inductive / SAT | `exit 0` (no inductive mode) | `Pass: exit 0` (`proof=yes`) | `Caught: exit 12` (`CTI`) | Scalar `LIA`-FM and `LRAT`/`DRAT`; opaque fails closed (`exit 7`) |
| `4E` | Temporal `\EE` + `2C+` Quotient | `exit 255` / `warn 2279` | `Pass: exit 0` | `Caught: exit 13` | `<= 512` tuples; sound var/tuple `VIEW`; `LRAT`/`DRAT` certs |
| `4F` | Hybrid Symbolic + `flat-jit` `\cdot` | `exit 75` / N/A | `Pass: exit 0` | `Caught: exit 12` | `BMC`/`k`-ind/`IC3-PDR`/`DBM` (`<= 8` clocks, `<= 2,048` zones, `depth <= 64`); opaque fails closed (`exit 7`) |

---

## 8. Verification Commands

1. Pass `-I <dir>`, `--lib <dir>`, `-DTLA-Library=<pathlist>`, or `TLA_LIBRARY` to load external modules such as CommunityModules or `TLAPS`.
2. Pass `-tool` or `-nowarning` to suppress non-fatal `stderr` lines (`tlc-rs engine:` and audit warnings) for machine consumers.
3. Run your specification with zero flags for unified `v0.11.0` defaults (`=off` flags restore classic `TLC 1.8.0` parity).
4. Run `examples/10-beyond-tlc/verify-beyond-tlc.py` to test all `10` real-world pairs locally.
5. Run `scripts/beyond-tlc-scorecard.py` to regenerate the CI scorecard.
6. Note that `RealTime` and monotonic data types are not implemented in `tlc-rs`.

```sh
python3 examples/10-beyond-tlc/verify-beyond-tlc.py
python3 scripts/beyond-tlc-scorecard.py \
  --jar .refs/tla2tools-1.8.0.jar \
  --tlc-rs target/release/tlc-rs
```

---

## 9. Wave 5.1 — Blueprint Comprehension, History Soundness, and Refinement Gate

Wave 5.1 adds problem-comprehension tools that help humans and LLM agents inspect a specification before writing code.
All Wave 5.1 commands stay off by default until you pass their flag.
Classic **Java TLC `1.8.0`** parity remains intact under `--tlcrs-ext=off`.

### Native Line Directives (`\* @...`) and Lamport History Theorem

Place reserved directives in single-line `\* @...` comments before `====`.
`tlc-rs` ignores directives inside `(* ... *)` blocks, string literals, and when `--tlcrs-ext=off` is active.

- `\* @role history <var>`: checks the Lamport History Theorem fail-closed.
  Declares `<var>` in `VARIABLES` and bans it in `CONSTRAINT`, `ACTION_CONSTRAINT`, `VIEW`, `SYMMETRY`, `WF_`, and `SF_`.
  Requires total updates in `Init` and `Next`, bans reads in original conjuncts, and rejects `CHOOSE`.
- `\* @domain <Target> <Concept>`: assigns domain vocabulary for blueprint glossaries and drift checks.
- `\* @seam fault|command <Action>`: classifies actions in blueprint summaries.
- `\* @mitigates <Property> <Hazard>`: links checked invariants or properties to hazards.

### Blueprint JSON and Transitive `evidence_hash`

`--tlcrs-blueprint-json` emits a deterministic `tlcrs.blueprint.v1` summary capped at `400` tokens by default.
Pass `--tlcrs-blueprint-full` to disable truncation.
Pass `--tlcrs-metrics-json` to emit `tlcrs.metrics.v1` counts only.
The transitive `evidence_hash` hashes sorted `EXTENDS` and `INSTANCE` user modules, normalized `.cfg`, canonical directives, release version, and semantic flags.
Editing prose comments does not change `evidence_hash`.

### Multi-Waypoint Witness (`--tlcrs-witness`)

`--tlcrs-witness <P1[,P2,...]>` accepts `1` to `8` ordered constant or state-level predicates.
It searches the `(State, stage)` product state space with exact-state deduplication.
Default `STEP_DELTA` output stays at `300` tokens maximum; pass `--tlcrs-witness-full` for full traces.

- Exit `0` (`WITNESS_FOUND`): found an ordered witness (`proof=no`).
- Exit `7` (`WITNESS_INCONCLUSIVE_BOUNDED`): search truncated by `-depth`, `--tlcrs-witness-max-states`, `--tlcrs-max-time`, or constraints.
- Exit `8` (`WITNESS_UNREACHABLE_EXHAUSTIVE`): complete product space explored (`queue=0`, zero truncation).

### Refinement Gate (`--tlcrs-check-refinement`) and MCP v2 Tools

`--tlcrs-check-refinement` verifies `INSTANCE` refinement (`Impl => Abs`), Lamport history totality, and runtime vacuity count.
It emits `tlcrs.refinement.v1` JSON with exit `0` (`REFINEMENT_OK`), exit `5` (`REFINEMENT_VACUOUS`), or exit `9` (`REFINEMENT_FAILED`).
`MITIGATION_VERIFIED` prints only when `VALID_EXHAUSTIVE`, `proof=yes`, `vacuity_count == 0`, and zero constraints are active.
`ONTOLOGY_DOMAIN_DRIFT` flags dropped or split `@domain` concepts from abstract modules.

The native MCP server exposes `15` tools, including `tlcrs_blueprint`, `tlcrs_witness`, `tlcrs_check_refinement`, `tlcrs_inductive_check`, `tlcrs_symbolic_check`, `tlcrs_trace_validate`, `tlcrs_trace_validate_batch`, and `tlcrs_inductive_gap`.
In `readonly` mode, file exports (`turtle_out`, `lean_out`, `smt_out`, `proof_cert_out`) are rejected.

---

## 10. Wave 5.2 — Fail-Closed Trace Conformance and MBT Checker

Wave 5.2 validates runtime traces from real programs against a TLA+ safety specification.
All Wave 5.2 commands stay off by default and always report `proof=no`.

### Bounded Input Parsing and Map Generation

Pass `--tlcrs-trace-validate <trace.jsonl>` with an optional `--tlcrs-trace-map <map.json>` file.
Omit `--tlcrs-trace-map` to replay native `tlcrs.trace.v1` JSON traces directly.
Pass `--tlcrs-trace-map-init <map.json>` (or `-`) to generate a starter `tlcrs.trace_map.v1` skeleton.
The zero-dependency parser enforces line, depth, record, UTF-8, duplicate-key, and exact numeric caps.

### Fail-Closed Guards and Exit Codes

The validator tracks exact-state deduplicated frontiers.
Default frontier size is `1024` states with a hard cap of `10000`.
Silent expansion depth stays at `4` maximum with `4096` expansions per step and `100000` total.

- Exit `0` (`TRACE_VALID_PREFIX`): every step matches a valid safety prefix (`proof=no`).
- Exit `2` (`TRACE_UNSOUND_PROJECTION` or `TRACE_TEMPORAL_UNSUPPORTED`): `dropped_fields` omitted an invariant variable or the spec uses temporal properties.
- Exit `5` (`TRACE_VACUOUS_COVERAGE`): trace has fewer than `2` records.
- Exit `7` (`TRACE_INCONCLUSIVE_BOUNDED`): frontier or expansion cap truncated the search.
- Exit `15` (`TRACE_INVALID`): no valid transition matches the recorded step or an invariant failed.
- Exit `16` (`TRACE_REORDERED_LOG`): sequence numbers decreased.

### Persistent MCP Batch Mode

Use `tlcrs_trace_validate` for a single confined file or inline JSONL payload.
Use `tlcrs_trace_validate_batch` to check up to `256` traces against one loaded specification.
Every file path passes through `policy.rs` confinement checks.
`ONTOLOGY_DOMAIN_DRIFT` flags any `@domain` concept dropped or split by `map.json`.

---

## 11. Wave 5.3 — Inductive Invariant Gap Workbench

Wave 5.3 classifies counterexamples to induction (CTI) from `4D` and `4F` checks.
Run `tlc-rs --tlcrs-inductive-gap -config <Spec>.cfg <Spec>.tla` to emit `tlcrs.inductive_gap.v1` JSON.
Default `step_delta` output stays at `300` tokens maximum.
Pass `--tlcrs-inductive-gap-full` for uncapped reachability steps.
Pass `--tlcrs-inductive-gap-max-states <N>` to override the default `50000` state cap.

### Three-Way Verdict and Strict Exhaustiveness Guards

- Exit `0` (`INDUCTIVE_PROVED`): `4D` or `4F` proved the invariant (`proof=yes`).
- Exit `12` (`REACHABLE_BUG`): BFS reached a state violating the target invariant (`proof=no`).
- Exit `17` (`UNREACHABLE_EXHAUSTIVE`): BFS finished with `queue=0`, zero truncation, and all guards satisfied (`proof=no`).
- Exit `7` (`UNKNOWN_BOUNDED`): at least one exhaustiveness guard failed or no CTI was synthesized (`proof=no`).

`UNREACHABLE_EXHAUSTIVE` requires exact `4D` domain match, zero `CONSTRAINT`/`ACTION_CONSTRAINT`, lossless or absent `VIEW`, and canonical orbit lookup under `SYMMETRY`.
Use MCP tool `tlcrs_inductive_gap` in `readonly` mode for agent triage loops.