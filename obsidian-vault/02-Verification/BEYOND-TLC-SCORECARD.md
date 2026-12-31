---
title: Beyond-TLC Challenge Head-to-Head Scorecard
project: tlc-rs
version: v0.9.0
updated: 2026-12-28
---

# Beyond-TLC Challenge Head-to-Head Scorecard (`v0.9.0`)

Score: **`10 / 10`** tracks verified head-to-head against frozen **Java TLC `1.8.0`** (`oracle-tlc18-8650790`).
Default unified `tlc-rs` runs enable Beyond-TLC features with zero flags.
Pass `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` for classic `TLC 1.8.0` parity.
This report contains zero local user paths and zero JVM dependencies for `tlc-rs`.

## 1. Head-to-Head Results

| ID | Capability | Assurance Tier | Mode / Flag | TLC `1.8.0` | `tlc-rs` Classic | `tlc-rs` Unified | Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :---: |
| `1A` | Def-use conjunct reordering | Exact Finite-State MC | `default ON` | exit `75` (rejects unassigned `x'`) | exit `75` (matches TLC 1.8.0) | exit `0`, `3` distinct states (15 ms) | **Pass** |
| `1B` | Fairness machine-closure linter | Exact Finite-State MC | `default ON` | exit `0` (no closure check) | exit `0` (matches TLC 1.8.0) | exit `13` (caught unclosed spec, 14 ms) | **Pass** |
| `1C` | Temporal action equations (`<><<A>>_v`) | Exact Finite-State MC | `default ON` | exit `255` (rejects form) | exit `255` (matches TLC 1.8.0) | exit `0` (`VALID`, 14 ms) | **Pass** |
| `2A` | While-plus (`-+->`) | Exact Finite-State MC | `default ON` | exit `255` (rejects `-+->`) | exit `255` (matches TLC 1.8.0) | ok exit `0`, bad exit `13` (14 ms) | **Pass** |
| `2B` | Action composition (`\cdot`) | Exact Finite-State MC | `default ON` | exit `75` (rejects `\cdot`) | exit `75` (matches TLC 1.8.0) | exit `0`, `3` distinct states (14 ms) | **Pass** |
| `2C` | Sound `SYMMETRY` liveness (Emerson-Sistla) | Exact Finite-State MC | `default ON` | exit `0` (warns unsound `2279`) | exit `0` (warns `2279`) | exit `13` (`0` warning `2279`, 18 ms) | **Pass** |
| `2E` | Static pre-proof spec auditor | Syntactic Heuristic (`proof=no`) | `default warn` / `--tlcrs-audit` | exit `0` (no quality audit) | exit `0` (matches TLC 1.8.0) | exit `5` (`QUALITY_WEAK`, def_warn `0`, 14 ms) | **Pass** |
| `3A` | Temporal `\EE` refinement witnesses (`TwoPhase`) | Bounded Safety Witness | `default ON` | exit `255` (rejects `\EE`) | exit `255` (matches TLC 1.8.0) | ok exit `0` (`56` states), bad exit `13` (21 ms) | **Pass** |
| `3B` | Exact `Reals` rationals to `10^96` | Exact Finite-State MC (`Q`) | `default ON` | exit `75` (rejects `Reals` `/`) | exit `75` (matches TLC 1.8.0) | exit `0`, `6` states (18 ms) | **Pass** |
| `3C` | Ontology alignment and Lean 4 export | Syntactic Heuristic (`proof=no`) | `--tlcrs-ontology` | exit `0` (no ontology or Lean export) | n/a (opt-in flag only) | ok exit `0`, gap exit `6`, `lean` exit `0` (27 ms) | **Pass** |

## 2. Explicit Scope Boundaries

| ID | Declared Boundary |
| :--- | :--- |
| `1A` | Top-level conjuncts + nested `\/`, `IF`, `\E` in `flat-jit` (`1A+`); cycles and side effects keep source order |
| `1B` | Finite explored state graphs; causal MUS diagnostics cap at `32` conjuncts (`1B+`) |
| `1C` | General `P` (state, action, temporal, `[]`-wrapped) under `--tlcrs-ext` (`1C+`) |
| `2A` | Finite-state checking; Abadi-Lamport safety discharge rejects circular liveness (`2A+`) |
| `2B` | `flat-jit` `\cdot` composition (`2B+`, depth `<= 4`) + `interp` fallback capped at `100,000` intermediate states |
| `2C` | On-the-fly coset-quotient liveness (`2C+`, stabilizer `H <= G`, `CHOOSE` fallback) + `2,000,000` lifted states |
| `2E` | Syntactic heuristics (`proof=no`), not semantic proof |
| `3A` | Certified finite-domain safety and liveness witnesses (`<= 512` tuples, `<>`, `[]<>`, `<>[]`, `~>`, `WF`, `SF`, CEGIS) with `LRAT`/`DRAT` proofs (`4D`/`4E`); sound var/tuple `VIEW` allowed; refuses lossy `VIEW` and `-dfid` |
| `3B` | Exact rationals (Q) and `Infinity`; core `tlc-rs` caps at `i128` |
| `3C` | Typed scalar semantic Lean 4 translation (`Int`, `Bool`, `String`, `4C`) with sound tactic discharge and zero `sorry`; compound values stay `Opaque` (`proof=no`) |

## 3. Additional Transparent Optimization

`2D` exact discrete domain compaction (`tla-layout` + `jit/`) runs transparently with identical verdicts and fingerprints.
See [`../03-Performance/V070-DISCRETE-COMPACTION-BENCH.md`](../03-Performance/V070-DISCRETE-COMPACTION-BENCH.md) for A/B measurements (`1.99x-2.73x`).

## 4. Reproduce Locally

```sh
python3 scripts/beyond-tlc-scorecard.py \
  --jar .refs/tla2tools-1.8.0.jar \
  --tlc-rs target/release/tlc-rs \
  --md obsidian-vault/02-Verification/BEYOND-TLC-SCORECARD.md
```
