# Chapter 10 — Beyond-TLC Practical Guide (Why These Superpowers Matter)

> **LLM Edition**: Read [`10-Beyond-TLC-Practical-Guide-LLM`](./10-Beyond-TLC-Practical-Guide-LLM) for the compact symptom-to-flag routing table.

Think of `tlc-rs` as a flight simulator for your system design.  
You fly dangerous edge cases in milliseconds before any customer ever hits them.  
Classic `TLC 1.8.0` behavior stays `100%` unchanged when you pass no extra flags.  
Versions `v0.6.0` to `v0.8.0` add `10` opt-in superpowers plus `1` automatic memory turbo mode.

This chapter explains what real-world engineering problems each superpower solves.  
Every section uses a short everyday analogy, a tiny example, and honest scope limits.  
See [`BEYOND-TLC-SCORECARD.md`](https://github.com/samuraisatoshi/tlc-rs/blob/main/obsidian-vault/02-Verification/BEYOND-TLC-SCORECARD.md) for the full `10 / 10` head-to-head results against Java TLC `1.8.0`.

---

## 1. Visual Problem-to-Tool Map

Pick the headache that slows down your team today, and follow the arrow to the exact flag:

```mermaid
flowchart LR
    P1["Natural math order, multi-hop, or exact fractions"] --> T1["Tracks 1A / 2B / 3B"] --> F1["--tlcrs-ext / tlc-rs-ext"]
    P2["False-green liveness, SLAs, or twin-server blind spots"] --> T2["Tracks 1B / 1C / 2A / 2C"] --> F2["--tlcrs-check-machine-closure / --tlcrs-ext"]
    P3["Does implementation match the clean business design?"] --> T3["Track 3A"] --> F3["--tlcrs-ext (CDCL witnesses)"]
    P4["Weak specs, dead vars, or domain-term drift"] --> T4["Tracks 2E / 3C"] --> F4["--tlcrs-audit / tlc-rs-ontology"]
    P5["Laptop or CI hits RAM ceiling on big graphs"] --> T5["Track 2D"] --> F5["Automatic tla-layout compaction"]
```

---

## 2. Theme A — Write Natural Math Without Fighting the Engine

### `1A` — Def-Use Conjunct Reordering (`--tlcrs-ext`): *The Recipe Order Trap*

Imagine a cookbook that fails because you wrote "salt the soup" above "pour the water."  
Classic TLC `1.8.0` evaluates conjuncts strictly top-to-bottom and rejects `x' > x` before `x' = x + 1` with exit `75`.  
Engineers waste time reshuffling lines just to satisfy the evaluator instead of modeling intent.

```tla
Next == x < 2 /\ x' > x /\ x' = x + 1
```

With `--tlcrs-ext`, `tlc-rs` sorts top-level conjuncts by dependency before checking.  
It finds `3` distinct states in `10 ms` and returns exit `0`.  
**Real problem solved**: Clean, readable specs without brittle line-order rewrites.

### `2B` — Action Composition `\cdot` and Reachability `ENABLED Next^+` (`--tlcrs-ext`): *The Domino Chain*

Sometimes one business action is really two smaller steps glued back-to-back.  
Classic TLC `1.8.0` rejects `\cdot` with exit `75`.  
Developers end up duplicating transition formulas by hand, which invites copy-paste bugs.

```tla
Inc == x' = x + 1
Next == (x < 4 /\ (Inc \cdot Inc)) \/ (x = 4 /\ UNCHANGED x)
```

With `--tlcrs-ext`, `tlc-rs` composes `Inc \cdot Inc` into one atomic macro-step (`0 -> 2 -> 4`).  
It reaches `3` distinct states in `8 ms` and also supports multi-hop `ENABLED Next^+` reachability.  
**Real problem solved**: Sagas, batch pipelines, and chained debit-then-credit transitions stay concise and exact.

### `3B` — Exact `Reals` Rationals to `10^96` (`tlc-rs-ext --tlcrs-ext`): *The Vanishing Cent*

Imagine splitting a `$1` bill three ways and watching rounding errors create or erase pennies.  
Classic TLC `1.8.0` rejects `Reals` division `/` with exit `75`, and floating-point math lies silently.  
Core `tlc-rs` also caps plain integers at `i128` to keep zero external crates.

```tla
EXTENDS Reals
InvCancel == (1 / 3) + (1 / 6) = 1 / 2
```

Run the companion binary `tlc-rs-ext --tlcrs-ext` to compute exact rationals and `Infinity` up to `10^96`.  
It proves `InvHalf`, `InvPos`, and `InvCancel` across `6` states in `21 ms` with zero rounding drift.  
**Real problem solved**: Financial ledgers, tax-split engines, fee calculators, and exact quorum fractions.

---

## 3. Theme B — Catch Subtle Temporal and Fairness Bugs

### `1B` — Fairness Machine-Closure Linter (`--tlcrs-check-machine-closure`): *The Impossible Promise*

Imagine a ticket system whose spec promises "every ticket closes" even when no closing action can run.  
An unclosed fairness rule silently cancels impossible paths, so classic TLC `1.8.0` can return green exit `0`.  
That creates a false-green proof where the spec secretly cheated by hiding broken states.

```tla
Spec == Init /\ [][Next]_x /\ <>(x = 99)
```

With `--tlcrs-check-machine-closure`, `tlc-rs` checks whether fairness assumptions can actually be satisfied from reachable states.  
It rejects the unclosed `NonMc` spec with exit `13` in `8 ms`.  
**Real problem solved**: Catch false-green liveness specs before they give your team fake confidence.

### `1C` — Temporal Action Equations `<><<A>>_v` and `P => [][A]_v` (`--tlcrs-ext`): *The Milestone and Freeze Seal*

Sometimes checking the final state is not enough.  
You want to prove a specific action really fired, or that a sealed audit log stays read-only.  
Classic TLC `1.8.0` rejects `<><<Inc>>_x` with exit `255`.

```tla
Prop == <><<Inc>>_x
```

With `--tlcrs-ext`, `tlc-rs` verifies action milestones (`<><<A>>_v`) and phase-locked invariants (`P => [][A]_v`).  
It confirms `EvenActOk` with exit `0` in `9 ms`.  
**Real problem solved**: SLA milestone checks, immutable ledger seals, and workflow phase locks.

### `2A` — While-Plus `-+->` Assume-Guarantee (`--tlcrs-ext`): *The Relay-Race Contract*

In a relay race, your runner guarantees speed only while the teammate keeps the baton in bounds.  
System components work the same way: "hold guarantee `G` for as long as assumption `A` holds."  
Classic TLC `1.8.0` rejects `-+->` with exit `255`.

```tla
PropOk  == [](x < 2) -+-> [](x < 3)
PropBad == [](x < 2) -+-> [](x < 2)
```

With `--tlcrs-ext`, `tlc-rs` passes `PropOk` (exit `0`) and rejects `PropBad` (exit `13`) in `8 ms`.  
It pinpoints the exact step where your guarantee breaks before the environment assumption fails.  
**Real problem solved**: Microservice contracts, circuit breakers, and compositional assume-guarantee checks.

### `2C` — Sound `SYMMETRY` Liveness (`--tlcrs-ext`): *The Twin-Server Blind Spot*

Suppose two identical servers (`a` and `b`) bounce work between each other.  
With `SYMMETRY`, classic TLC `1.8.0` merges symmetric states and warns (`2279`) that liveness can be unsound.  
That blind spot lets infinite ping-pong starvation hide behind a green exit `0`.

```tla
Sym == Permutations({a, b})
Prop1 == <>[][x' = x]_<<x, y>>
```

With `--tlcrs-ext`, `tlc-rs` applies Emerson-Sistla orbit lifting and `OrdinalSymmetry` safely.  
It catches the real violation in `SymL3` (exit `13`, `11 ms`) with `0` warning `2279`.  
**Real problem solved**: Starvation and livelock detection in replicated clusters without disabling symmetry everywhere.

---

## 4. Theme C — Prove Architectural Fit and Catch Weak Specs Early

### `3A` — Temporal Existential `\EE` Refinement Witnesses (`--tlcrs-ext`): *The Under-the-Hood Matchmaker*

Your architecture diagram shows one clean box called `TCommit` ("all agree or all abort").  
Your real protocol `TwoPhase` has messages, prepare sets, coordinators, and retry noise.  
To prove `TwoPhase` truly obeys `TCommit`, you hide internal details using `\EE`.

Classic TLC `1.8.0` rejects temporal `\EE` with exit `255`.  
With `--tlcrs-ext`, `tlc-rs` runs a native zero-dependency CDCL witness engine right inside the core binary.  
On `TwoPhaseOk` (`56` states), it proves refinement (exit `0`, `12 ms`).  
When a bug drops the `tmPrepared = RM` commit guard, it fails fast (exit `13`).  
**Real problem solved**: Prove complex distributed protocols implement clean business specs without manual mapping glue.

### `2E` — Static Pre-Proof Spec Auditor (`--tlcrs-audit`): *The Preflight Checklist*

A spec with `Inv == TRUE` and an unused variable passes classic TLC `1.8.0` with exit `0`!  
Pilots use a preflight checklist before takeoff, and spec authors deserve one before BFS.

```tla
Inv == TRUE
VARIABLES x, orphan
```

Run `tlc-rs --tlcrs-audit --tlcrs-llm=stdout` to catch weak specs before spending compute.  
It emits `QUALITY_WEAK` (exit `5`, `7 ms`) and flags `TRIVIAL_INVARIANT` and `DISCONNECTED_STATE`.  
**Real problem solved**: Stop vacuous green CI badges and spot blind spots in AI-generated specs fast.

### `3C` — Ontology Alignment and Lean 4 Export (`tlc-rs-ontology --tlcrs-ontology`): *The Glossary Police and Proof Bridge*

Teams drift on names: billing calls a state `"settled"`, while fulfillment calls it `"closed"`.  
Classic TLC `1.8.0` checks transitions, not ubiquitous language or downstream theorem-prover handoffs.

Run `tlc-rs-ontology --tlcrs-ontology` to validate domain terms, export Turtle graphs, and emit Lean 4 skeletons.  
It passes clean specs (exit `0`), flags orphan terms with `ONTOLOGY_GAPS` (exit `6`), and compiles with `lean` (exit `0`).  
**Real problem solved**: Catch domain-term drift early and jump-start formal proofs in Lean 4.

---

## 5. Theme D — Automatic Memory Packing

### `2D` — Exact Discrete Domain Compaction (`tla-layout` + `jit/`): *Vacuum-Sealed State Packing*

Packing winter coats in a vacuum bag gives you more closet space without losing a single button.  
`tlc-rs` applies exact discrete compaction transparently across `tla-layout` and `jit/`.  
You pass zero new flags and get identical verdicts and state fingerprints.  
Measured A/B benchmarks show `1.99x–2.73x` speed and memory gains on discrete-domain models.  
**Real problem solved**: Fit larger state spaces on developer laptops and small CI runners.

---

## 6. Quick Decision Table and Honest Scope Boundaries

Every superpower in `tlc-rs` declares its exact limits openly.  
Do not assume a heuristic flag (`2E` or `3C`) replaces an exhaustive model-checking proof.

| Track | Real-World Problem | Classic TLC `1.8.0` | `tlc-rs` Command / Flag | Declared Scope Boundary |
| :---: | :--- | :--- | :--- | :--- |
| `1A` | Fragile conjunct line ordering | exit `75` | `tlc-rs --tlcrs-ext` | Top-level conjuncts; cycles and side effects keep source order |
| `1B` | False-green unclosed fairness | exit `0` (silent) | `tlc-rs --tlcrs-check-machine-closure` | Finite explored state graphs only |
| `1C` | Missing action milestones / freeze locks | exit `255` | `tlc-rs --tlcrs-ext` | Precondition `P` requires level `<= 1` |
| `2A` | Broken assume-guarantee contracts | exit `255` | `tlc-rs --tlcrs-ext` | Finite-state checking only |
| `2B` | Duplicated multi-step saga logic | exit `75` | `tlc-rs --tlcrs-ext` | Closure capped at `100,000` intermediate states; runs on `interp` |
| `2C` | Starvation hidden by `SYMMETRY` | exit `0` (warns `2279`) | `tlc-rs --tlcrs-ext` | Lifted concrete graph capped at `2,000,000` states |
| `2D` | Large-graph RAM and speed ceilings | Baseline | Automatic (no flag) | Transparent exact compaction; identical fingerprints (`1.99x–2.73x`) |
| `2E` | Vacuous `Inv == TRUE` and orphan vars | exit `0` (no audit) | `tlc-rs --tlcrs-audit` | Syntactic heuristics (`proof=no`), not semantic proof |
| `3A` | Protocol-to-business refinement (`\EE`) | exit `255` | `tlc-rs --tlcrs-ext` | Finite safety witnesses (`<= 512` tuples); refuses `VIEW` and `-dfid` |
| `3B` | Rounding bugs and `i128` overflow | exit `75` | `tlc-rs-ext --tlcrs-ext` | Exact rationals (`Q`) and `Infinity` to `10^96`; core caps at `i128` |
| `3C` | Term drift and Lean 4 handoff | exit `0` (no export) | `tlc-rs-ontology --tlcrs-ontology` | Structural Lean 4 skeleton obligations (`proof=no`), not full proof |

---

## 7. Try It in Three Steps

1. Run your spec without extra flags to keep full Java TLC `1.8.0` parity.
2. Add the single opt-in flag (`--tlcrs-ext`, `--tlcrs-check-machine-closure`, or `--tlcrs-audit`) that matches your headache.
3. Run the head-to-head scorecard script to verify all `10` tracks against your local binaries.

```sh
tlc-rs --tlcrs-audit --tlcrs-llm=stdout -config WeakSpec.cfg WeakSpec.tla
tlc-rs --tlcrs-ext -workers 1 -config TwoPhaseOk.cfg TwoPhaseOk.tla
tlc-rs-ext --tlcrs-ext -workers 1 -config BigReals.cfg BigReals.tla
tlc-rs-ontology --tlcrs-ontology --tlcrs-ontology-turtle out.ttl --tlcrs-ontology-lean Impl.lean -config Impl.cfg Impl.tla
python3 scripts/beyond-tlc-scorecard.py \
  --jar .refs/tla2tools-1.8.0.jar \
  --tlc-rs target/release/tlc-rs \
  --tlc-rs-ext ext/target/release/tlc-rs-ext \
  --tlc-rs-ontology ontology/target/release/tlc-rs-ontology
```
