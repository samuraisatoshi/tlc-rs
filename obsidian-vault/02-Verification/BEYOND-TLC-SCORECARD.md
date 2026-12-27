---
title: Beyond-TLC Challenge Head-to-Head Scorecard
project: tlc-rs
version: v0.8.0
updated: 2026-12-26
---

# Beyond-TLC Challenge Head-to-Head Scorecard (`v0.8.0`)

Score: **`10 / 10`** tracks verified head-to-head against frozen **Java TLC `1.8.0`** (`oracle-tlc18-8650790`).
Default runs without opt-in flags preserve classic `TLC 1.8.0` behavior.
This report contains zero local user paths and zero JVM dependencies for `tlc-rs`.

## 1. Head-to-Head Results

| ID | Capability | Assurance Tier | Opt-In Flag | TLC `1.8.0` | `tlc-rs` Classic | `tlc-rs` Opt-In | Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :---: |
| `1A` | Def-use conjunct reordering | Exact Finite-State MC | `--tlcrs-ext` | exit `75` (rejects unassigned `x'`) | exit `75` (matches TLC 1.8.0) | exit `0`, `3` distinct states (10 ms) | **Pass** |
| `1B` | Fairness machine-closure linter | Exact Finite-State MC | `--tlcrs-check-machine-closure` | exit `0` (no closure check) | exit `0` (matches TLC 1.8.0) | exit `13` (caught unclosed spec, 8 ms) | **Pass** |
| `1C` | Temporal action equations (`<><<A>>_v`) | Exact Finite-State MC | `--tlcrs-ext` | exit `255` (rejects form) | exit `255` (matches TLC 1.8.0) | exit `0` (`VALID`, 9 ms) | **Pass** |
| `2A` | While-plus (`-+->`) | Exact Finite-State MC | `--tlcrs-ext` | exit `255` (rejects `-+->`) | exit `255` (matches TLC 1.8.0) | ok exit `0`, bad exit `13` (8 ms) | **Pass** |
| `2B` | Action composition (`\cdot`) | Exact Finite-State MC | `--tlcrs-ext` | exit `75` (rejects `\cdot`) | exit `75` (matches TLC 1.8.0) | exit `0`, `3` distinct states (8 ms) | **Pass** |
| `2C` | Sound `SYMMETRY` liveness (Emerson-Sistla) | Exact Finite-State MC | `--tlcrs-ext` | exit `0` (warns unsound `2279`) | exit `0` (warns `2279`) | exit `13` (`0` warning `2279`, 11 ms) | **Pass** |
| `2E` | Static pre-proof spec auditor | Syntactic Heuristic (`proof=no`) | `--tlcrs-audit` | exit `0` (no quality audit) | exit `0` (matches TLC 1.8.0) | exit `5` (`QUALITY_WEAK`, 7 ms) | **Pass** |
| `3A` | Temporal `\EE` refinement witnesses (`TwoPhase`) | Bounded Safety Witness | `--tlcrs-ext` | exit `255` (rejects `\EE`) | exit `255` (matches TLC 1.8.0) | ok exit `0` (`56` states), bad exit `13` (12 ms) | **Pass** |
| `3B` | Exact `Reals` rationals to `10^96` | Exact Finite-State MC (`Q`) | `tlc-rs-ext --tlcrs-ext` | exit `75` (rejects `Reals` `/`) | exit `75` (matches TLC 1.8.0) | exit `0`, `6` states (21 ms) | **Pass** |
| `3C` | Ontology alignment and Lean 4 export | Syntactic Heuristic (`proof=no`) | `tlc-rs-ontology --tlcrs-ontology` | exit `0` (no ontology or Lean export) | n/a (opt-in flag only) | ok exit `0`, gap exit `6`, `lean` exit `0` (30 ms) | **Pass** |

## 2. Explicit Scope Boundaries

| ID | Declared Boundary |
| :--- | :--- |
| `1A` | Top-level conjuncts; cycles and side effects keep source order |
| `1B` | Finite explored state graphs only |
| `1C` | Precondition `P` requires level `<= 1` |
| `2A` | Finite-state checking only |
| `2B` | Closure capped at `100,000` intermediate states; runs on `interp` |
| `2C` | Lifted concrete graph capped at `2,000,000` states |
| `2E` | Syntactic heuristics (`proof=no`), not semantic proof |
| `3A` | Certified finite-domain safety witnesses (`<= 512` tuples); refuses `VIEW` and `-dfid` |
| `3B` | Exact rationals (Q) and `Infinity`; core `tlc-rs` caps at `i128` |
| `3C` | Structural Lean 4 skeleton obligations (`proof=no`), not full translation |

## 3. Additional Transparent Optimization

`2D` exact discrete domain compaction (`tla-layout` + `jit/`) runs transparently with identical verdicts and fingerprints.
See [`../03-Performance/V070-DISCRETE-COMPACTION-BENCH.md`](../03-Performance/V070-DISCRETE-COMPACTION-BENCH.md) for A/B measurements (`1.99x-2.73x`).

## 4. Reproduce Locally

```sh
python3 scripts/beyond-tlc-scorecard.py \
  --jar .refs/tla2tools-1.8.0.jar \
  --tlc-rs target/release/tlc-rs \
  --tlc-rs-ext ext/target/release/tlc-rs-ext \
  --tlc-rs-ontology ontology/target/release/tlc-rs-ontology \
  --md obsidian-vault/02-Verification/BEYOND-TLC-SCORECARD.md
```

## 5. Adversarial Soundness Gate (`#198`)

`xtask soundness-check` verifies `15 / 15` adversarial cases covering `1A` differential parity vs Java TLC `1.8.0`, cycle and side-effect preservation, `1B` machine-closure, `1C` action milestones/locks, `2A` `-+->` identities and `WF_vars` closure regressions (`~<>`, `\/`, `\A`, unsupported refusal), `2B` `\cdot`, `2C` `SYMMETRY` liveness, `3A` `\EE` refinement and refusals, and `3B` exact rational invariants.

```sh
./target/release/xtask soundness-check \
  --jar .refs/tla2tools-1.8.0.jar \
  --binary target/release/tlc-rs \
  --work .oracle-out/soundness-run
```
