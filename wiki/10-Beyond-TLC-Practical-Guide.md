# Chapter 10 — Beyond-TLC Technical Guide

> **LLM Edition**: Read [`10-Beyond-TLC-Practical-Guide-LLM`](./10-Beyond-TLC-Practical-Guide-LLM) for the compact symptom-to-flag routing table.

This chapter responds directly to Hillel Wayne's December 2026 article, *"My challenge to everyone making TLA+ model checkers"*.
Wayne notes that faster TLC clones validate against TLC and inherit all TLC limits.
`tlc-rs` preserves `100%` classic **Java TLC `1.8.0`** behavior when you pass no extra flags.
With opt-in flags, `v0.8.1` delivers `10` Beyond-TLC extensions plus transparent exact domain compaction (`2D`).

Every excerpt below comes from a runnable `.tla` and `.cfg` pair in [`examples/10-beyond-tlc/`](../examples/10-beyond-tlc/README.md).
The mission scenarios model an orbital booster launch, droneship landing, GPU cluster scheduling, instant-payment escrow, and multi-bank settlement.
Run `python3 examples/10-beyond-tlc/verify-beyond-tlc.py` to reproduce `BEYOND_TLC_EXAMPLES_OK 10/10` locally.
See [`BEYOND-TLC-SCORECARD.md`](https://github.com/samuraisatoshi/tlc-rs/blob/main/obsidian-vault/02-Verification/BEYOND-TLC-SCORECARD.md) for the CI scorecard.

---

## 1. Failure-Mode-to-Extension Map

Match the specification failure mode or modeling requirement to its binary and opt-in flag:

```mermaid
flowchart LR
    P1["Conjunct order, action composition, or exact rationals"] --> T1["Tracks 1A / 2B / 3B"] --> F1["--tlcrs-ext / tlc-rs-ext"]
    P2["Non-closed fairness, action liveness, assume-guarantee, or SYMMETRY cycles"] --> T2["Tracks 1B / 1C / 2A / 2C"] --> F2["--tlcrs-check-machine-closure / --tlcrs-ext"]
    P3["Refinement under hidden protocol variables"] --> T3["Track 3A"] --> F3["--tlcrs-ext (CDCL witnesses)"]
    P4["Vacuous invariants, dead state, or vocabulary drift"] --> T4["Tracks 2E / 3C"] --> F4["--tlcrs-audit / tlc-rs-ontology"]
    P5["Sparse finite domains inflate state memory"] --> T5["Track 2D"] --> F5["Automatic tla-layout compaction"]
```

---

## 2. Theme A — Expressive Action Relations and Exact Arithmetic

### `1A` — Def-Use Conjunct Reordering (`--tlcrs-ext`)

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

With `--tlcrs-ext`, `tlc-rs` topologically sorts top-level conjuncts by def-use dependencies before evaluation.
`BoosterPropellantOk.cfg` passes with exit `0` (`6` distinct states, `11 ms`).
`BoosterPropellantBug.cfg` catches the reserve breach with exit `12` (`8 ms`).
**Scope limit**: Reordering applies only to top-level conjuncts; cycles and side-effect calls keep source order.

### `2B` — Action Composition `\cdot` and `ENABLED Next^+` (`--tlcrs-ext`)

Verified scenario: [`examples/10-beyond-tlc/2b-atomic-burn-sequence/`](../examples/10-beyond-tlc/2b-atomic-burn-sequence/).
Classic TLC `1.8.0` rejects relational action composition `\cdot` with exit `75`.

```tla
NextOk  == (PreChill \cdot MainIgnite) \/ Cutoff \/ Hold
NextBug == (PreChill \cdot MainIgnite) \/ HotIgniteBug \/ Cutoff \/ Hold

ThermalSafety == (thrust > 0) => (chamberTemp <= -150)
```

With `--tlcrs-ext`, `PreChill \cdot MainIgnite` runs as one atomic macro-step with no unchilled firing state.
`AtomicBurnOk.cfg` passes with exit `0` (`3` distinct states, `4 ms`).
`AtomicBurnBug.cfg` catches `HotIgniteBug` violating `ThermalSafety` with exit `12` (`4 ms`).
**Scope limit**: Intermediate closure stops at `100,000` states and runs on `interp`.

### `3B` — Exact `Reals` Rationals to `10^96` (`tlc-rs-ext --tlcrs-ext`)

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

`tlc-rs-ext --tlcrs-ext` uses exact `BigRational` arithmetic up to `10^96`.
`ExactOrbitalFuelSplitOk.cfg` passes with exit `0` (`5` distinct states, `5 ms`).
`ExactOrbitalFuelSplitBug.cfg` detects the conservation leak (`LeakBugInv`) with exit `12` (`4 ms`).
**Scope limit**: Covers exact rationals (`Q`) and `Infinity`; does not cover irrationals or dense continuous real-time clocks.

---

## 3. Theme B — Temporal Soundness and Compositional Contracts

### `1B` — Fairness Machine-Closure Linter (`--tlcrs-check-machine-closure`)

Verified scenario: [`examples/10-beyond-tlc/1b-booster-abort-closure/`](../examples/10-beyond-tlc/1b-booster-abort-closure/).
During ascent, the Flight Termination System (`FtsAbort`) can terminate the booster into `"fts_abort"` with no landing path.

```tla
UnclosedSpec == Init /\ [][Next]_vars /\ <>(phase = "landed")
ClosedSpec   == Init /\ [][Next]_vars /\ WF_vars(Liftoff) /\ WF_vars(NominalMeco) /\ WF_vars(Land)
MissionEnds  == <>(phase \in {"landed", "fts_abort"})
```

Classic TLC `1.8.0` exits `0` on `BoosterAbortUnclosed.cfg` without reporting non-machine-closed fairness.
With `--tlcrs-check-machine-closure`, `tlc-rs` rejects `BoosterAbortUnclosed.cfg` with exit `13` (`4 ms`).
`BoosterAbortClosed.cfg` passes with exit `0` (`5` distinct states, `4 ms`).
**Scope limit**: Applies to finite explored state graphs only.

### `1C` — Temporal Action Equations `<><<A>>_v` and `P => [][A]_v` (`--tlcrs-ext`)

Verified scenario: [`examples/10-beyond-tlc/1c-stage-separation-lock/`](../examples/10-beyond-tlc/1c-stage-separation-lock/).
Classic TLC `1.8.0` rejects `<><<StageSep>>_vars` and `P => [][AllowedStep]_vars` with exit `255`.

```tla
AllowedStep == StageSep \/ EntryBurn \/ LandingTouchdown \/ TelemetryOnly
SepMilestone == <><<StageSep>>_vars
SafeLock == (phase = "ascent") => [][AllowedStep]_vars
```

In TLA+, `P => [][A]_v` evaluates precondition `P` at the initial state.
With `--tlcrs-ext`, `StageSeparationOk.cfg` passes with exit `0` (`4` distinct states, `4 ms`).
`StageSeparationBug.cfg` adds `UncommandedValveVent` after touchdown and fails with exit `13` (`4 ms`).
**Scope limit**: Precondition `P` in `P => [][A]_v` requires temporal level `<= 1`.

### `2A` — While-Plus `-+->` Assume-Guarantee (`--tlcrs-ext`)

Verified scenario: [`examples/10-beyond-tlc/2a-droneship-telemetry-contract/`](../examples/10-beyond-tlc/2a-droneship-telemetry-contract/).
Classic TLC `1.8.0` rejects `-+->` with exit `255`.
While-plus requires guarantee `G` to hold across every prefix while assumption `A` remains true, including the transition where `A` breaks.

```tla
ContractOk  == [](imuDrift <= MaxDrift) -+-> [](lateralErr <= PadRadius)
ContractBug == [](imuDrift <= MaxDrift) -+-> [](lateralErr < PadRadius - 1)
```

In `DroneshipContract.tla`, `SensorDegrade` violates `imuDrift <= MaxDrift` before `LateralExcursion` breaches `PadRadius`.
With `--tlcrs-ext`, `DroneshipContractOk.cfg` passes with exit `0` (`5` distinct states, `4 ms`).
`DroneshipContractBug.cfg` detects the premature lateral breach with exit `13` (`4 ms`).
**Scope limit**: Applies to finite-state checking only.

### `2C` — Sound `SYMMETRY` Liveness (`--tlcrs-ext`)

Verified scenario: [`examples/10-beyond-tlc/2c-gpu-cluster-symmetry/`](../examples/10-beyond-tlc/2c-gpu-cluster-symmetry/).
Under `SYMMETRY`, classic TLC `1.8.0` emits warning `2279` because quotient graphs lose per-node identity along cycles.

```tla
CONSTANTS g1, g2
Nodes == {g1, g2}
Sym == Permutations(Nodes)
EventualStability == <>[][owner' = owner]_vars
```

With `--tlcrs-ext`, `tlc-rs` runs Emerson-Sistla orbit lifting with `0` warning `2279`.
`GpuClusterBug.cfg` catches lease ping-pong starvation with exit `13` (`5 ms`).
`GpuClusterOk.cfg` passes with exit `0` (`1` orbit state, `5 ms`).
**Scope limit**: Lifted concrete graph stops at `2,000,000` states.

---

## 4. Theme C — Refinement Proofs, Static Quality Gates, and Ontology Handoff

### `3A` — Temporal Existential `\EE` Refinement Witnesses (`--tlcrs-ext`)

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

With `--tlcrs-ext`, the native CDCL witness engine checks `TwoPhaseSettlementOk.cfg` in `5 ms` (`56` distinct states, exit `0`).
`TwoPhaseSettlementBug.cfg` drops `tmPrepared = Banks` from `TMCommit` and fails with exit `13` (`6 ms`).
**Scope limit**: Certified finite-domain safety witnesses (`<= 512` tuples, `<= 500k` SAT vars); refuses liveness inside `\EE`, `VIEW`, and `-dfid`.

### `2E` — Static Pre-Proof Spec Auditor (`--tlcrs-audit`, `--tlcrs-audit-strict`)

Verified scenario: [`examples/10-beyond-tlc/2e-payment-escrow-audit/`](../examples/10-beyond-tlc/2e-payment-escrow-audit/).
Classic TLC `1.8.0` accepts `PaymentEscrowWeak.tla` (`Safety == TRUE` and unused `auditNonce`) with exit `0`.

```sh
tlc-rs --tlcrs-audit --tlcrs-llm=stdout -config PaymentEscrowWeak.cfg PaymentEscrowWeak.tla
tlc-rs --tlcrs-audit --tlcrs-llm=stdout -config PaymentEscrowStrong.cfg PaymentEscrowStrong.tla
tlc-rs --tlcrs-audit-strict -config PaymentEscrowWeak.cfg PaymentEscrowWeak.tla
```

`PaymentEscrowWeak.cfg` exits `5` (`QUALITY_WEAK`, `proof=no`, `3 ms`) with `TRIVIAL_INVARIANT` and `DISCONNECTED_STATE`.
`PaymentEscrowStrong.cfg` exits `0` (`AUDIT_PASS`, `proof=no`, `3 ms`).
Add `--tlcrs-audit-strict` (or `TLCRS_AUDIT_STRICT=1`) in CI to refuse weak specs before BFS starts.
**Scope limit**: Syntactic pre-proof heuristics (`proof=no`), not semantic correctness proof.

### `3C` — Ontology Alignment and Lean 4 Export (`tlc-rs-ontology --tlcrs-ontology`)

Verified scenario: [`examples/10-beyond-tlc/3c-flight-ontology-lean/`](../examples/10-beyond-tlc/3c-flight-ontology-lean/).
Classic TLC `1.8.0` checks transitions without exporting semantic graphs or Lean 4 skeletons.

```sh
tlc-rs-ontology --tlcrs-ontology --tlcrs-llm=stdout \
  --tlcrs-ontology-turtle flight.ttl \
  --tlcrs-ontology-lean FlightControl.lean \
  -config FlightControlImpl.cfg FlightControlImpl.tla
```

`FlightControlImpl.cfg` exits `0` (`ONTOLOGY_OK`, `12 ms`) and `lean FlightControl.lean` exits `0`.
`FlightControlGap.cfg` flags unmapped `rawSensorDrift` with exit `6` (`ONTOLOGY_GAPS`, `3 ms`).
**Scope limit**: Structural Lean 4 skeletons (`proof=no`), not full semantic TLA+-to-Lean translation.

---

## 5. Theme D — Transparent State-Space Compaction

### `2D` — Exact Discrete Domain Compaction (`tla-layout` + `jit/`)

Sparse discrete sets such as ports or epochs pack into dense indices via `Conv::SparseInt` in `tla-layout` and `jit/`.
The optimization requires zero flags and preserves identical verdicts and state fingerprints.
A/B benchmarks record `1.99x–2.73x` speedup with zero fallbacks.

---

## 6. Assurance Tiers, Verified Results, and Declared Bounds

Do not treat heuristic outputs (`2E` or `3C`) as exhaustive model-checking proofs.
Each track runs a valid specification (`exit 0`) and a specification with an injected defect (non-zero detection).
Non-zero exits in the injected-defect column confirm detection (`12` safety, `13` temporal, `5` weak audit, `6` ontology gap).

| Track | Assurance Tier | Classic TLC `1.8.0` | Valid Spec (Pass) | Injected Defect (Caught) | Declared Scope Boundary |
| :---: | :--- | :--- | :--- | :--- | :--- |
| `1A` | Exact Finite-State MC | `exit 75` | `Pass: exit 0` (`6` st) | `Caught: exit 12` | Top-level conjuncts; cycles keep source order |
| `1B` | Exact Finite-State MC | `exit 0` (silent) | `Pass: exit 0` (`5` st) | `Caught: exit 13` | Finite explored state graphs only |
| `1C` | Exact Finite-State MC | `exit 255` | `Pass: exit 0` (`4` st) | `Caught: exit 13` | Precondition `P` requires level `<= 1` |
| `2A` | Exact Finite-State MC | `exit 255` | `Pass: exit 0` (`5` st) | `Caught: exit 13` | Finite-state checking only |
| `2B` | Exact Finite-State MC | `exit 75` | `Pass: exit 0` (`3` st) | `Caught: exit 12` | Closure capped at `100,000` states; `interp` |
| `2C` | Exact Finite-State MC | `exit 0` (`warn 2279`) | `Pass: exit 0` (`1` st) | `Caught: exit 13` | Lifted concrete graph capped at `2,000,000` states |
| `2D` | Exact Finite-State MC | Baseline | Automatic (`0` flags) | `n/a` (transparent) | Identical fingerprints (`1.99x–2.73x`) |
| `2E` | Syntactic Heuristic (`proof=no`) | `exit 0` (no audit) | `Pass: exit 0` | `Caught: exit 5` (`QUALITY_WEAK`) | Heuristics only; not semantic proof |
| `3A` | Bounded Safety Witness | `exit 255` | `Pass: exit 0` (`56` st) | `Caught: exit 13` | `<= 512` tuples; no liveness `\EE`, `VIEW`, `-dfid` |
| `3B` | Exact Finite-State MC (`Q`) | `exit 75` | `Pass: exit 0` (`5` st) | `Caught: exit 12` | Exact `Q` to `10^96`; no irrationals or dense time |
| `3C` | Syntactic Heuristic (`proof=no`) | `exit 0` (no export) | `Pass: exit 0` (`lean=0`) | `Caught: exit 6` | Structural Lean 4 skeletons only (`proof=no`) |

---

## 7. Verification Commands

1. Run your specification without extra flags to preserve Java TLC `1.8.0` parity.
2. Run `examples/10-beyond-tlc/verify-beyond-tlc.py` to test all `10` real-world pairs locally.
3. Run `scripts/beyond-tlc-scorecard.py` to regenerate the CI scorecard.

```sh
python3 examples/10-beyond-tlc/verify-beyond-tlc.py
python3 scripts/beyond-tlc-scorecard.py \
  --jar .refs/tla2tools-1.8.0.jar \
  --tlc-rs target/release/tlc-rs \
  --tlc-rs-ext ext/target/release/tlc-rs-ext \
  --tlc-rs-ontology ontology/target/release/tlc-rs-ontology
```
