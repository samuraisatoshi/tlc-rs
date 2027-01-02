# Chapter 10 — Beyond-TLC Practical Guide (LLM Edition)

# Chapter 10 — Beyond-TLC Practical Guide (`10-Beyond-TLC-Practical-Guide-LLM`)

> **Human Edition**: [`10-Beyond-TLC-Practical-Guide`](./10-Beyond-TLC-Practical-Guide)

## 1. `5W2H` Context Header

```text
WHO=llm-agent
WHAT=BEYOND_TLC_CAPABILITY_ROUTER
WHEN=using-default-beyond-tlc-wave4-capabilities-or-classic-parity
WHERE=wiki/10-Beyond-TLC-Practical-Guide.md,obsidian-vault/02-Verification/BEYOND-TLC-SCORECARD.md
WHY=map-formal-spec-problems-to-defaults-flags-and-bounds
HOW=run-unified-tlc-rs-with-zero-flags-or-disable-with-off
HOW_MUCH=tracks=10,wave4=6,transparent_opt=1,score=10/10,core_deps=0
```

## 2. Symptom-to-Mode Dispatch Table (`v0.11.0` Unified Binary)

| Track | Spec Problem | Unified `tlc-rs` Mode / Flag | Expected Exit / Output | Declared Bound |
| :--- | :--- | :--- | :--- | :--- |
| `1A` | Primed conjunct order rejected (`exit 75`) | Default ON (`--tlcrs-ext=off` disables) | `0` (reordered conjuncts) | Top-level + nested `\/`, `IF`, `\E` in `flat-jit` (`1A+`); cycles keep order |
| `1B` | Unclosed fairness passes vacuously | Default ON (`--tlcrs-check-machine-closure=off` disables) | `13` (unclosed spec + causal MUS) | Finite explored state graphs (`<= 32` conjuncts for MUS) |
| `1C` | `<><<A>>_v` or `P => [][A]_v` rejected | Default ON (`--tlcrs-ext=off` disables) | `0` (`VALID`) | General `P` (state, action, temporal, `[]`-wrapped) via action-aware tableau |
| `2A` | While-plus `-+->` or `H => (E -+-> G)` rejected (`exit 255`) | Default ON (`--tlcrs-ext=off` disables) | `0` valid / `13` violated | Finite-state; circular liveness AG rejected |
| `2B` | `\cdot` or `ENABLED Next^+` rejected | Default ON (`--tlcrs-ext=off` disables) | `0` (composed macro-steps) | `flat-jit` `depth <= 4` (`2B+`) + `interp` fallback (`100,000` mid states) |
| `2C` | `SYMMETRY` liveness warns `2279` | Default ON (`--tlcrs-ext=off` disables) | `13` (`0` warning `2279`) | On-the-fly coset quotient (`2C+`, `CHOOSE` fallback) + `2,000,000` lifted |
| `2D` | High RAM or runtime on discrete domains | Automatic (no flag) | Identical verdict and fingerprint | Exact compaction (`1.99x–2.73x`) |
| `2E` | Trivial invariants or orphan variables | Default `warn` on `stderr` (`--tlcrs-audit-strict` CI gate) | `0` warn / `5` (`QUALITY_WEAK`) | Heuristics only (`proof=no`) |
| `3A` | Temporal `\EE` safety/liveness rejected | Default ON (`--tlcrs-ext=off` disables) | `0` valid / `13` broken | `<= 512` tuples; `<>`, `[]<>`, `<>[]`, `~>`, `WF`, `SF`, CEGIS, sound `VIEW` |
| `3B` | `Reals` `/` rejected or `i128` overflow | Default ON (`--tlcrs-ext=off` disables) | `0` (exact `Q` to `10^96`) | Exact `Q` and `Infinity` to `10^96` |
| `3C` | Term drift or semantic Lean 4 export | `tlc-rs --tlcrs-ontology` | `0` (`ONTOLOGY_OK`) / `6` (`ONTOLOGY_GAPS`) | Typed scalar subset with sound tactic discharge (`proof=no`, zero `sorry`) |
| `4A` | Vacuous antecedents or never-enabled fairness | `tlc-rs --tlcrs-check-vacuity[=warn\|strict\|off]` | `0` warn / `5` (`VACUITY_DETECTED`) | Exhaustive BFS only (`proof=no`) |
| `4B` | Unexplained closure failure or circular AG | Default ON (`--tlcrs-ext=off` disables) | `0` valid / `13` violated | `1B+` MUS (`<= 32`), `1C+` general `P`, `2A+` Abadi-Lamport |
| `4C` | Verified Lean 4 obligations without `sorry` | `tlc-rs --tlcrs-ontology-lean <file>` | `0` (`ONTOLOGY_OK`) / `6` (`ONTOLOGY_GAPS`) | Scalar FM/congruence (`0` `sorry`, `proof=no`) |
| `4D` | Inductive invariance or proof certs | `tlc-rs --tlcrs-inductive` / `--tlcrs-proof-cert` | `0` proved / `12` `CTI` / `7` inconclusive | Scalar `LIA`-FM and `LRAT`/`DRAT` (`3A+` emits `LRAT`/`DRAT`) |
| `4E` | `\EE` liveness, `VIEW`, or `2C+` quotient | Default ON (`--tlcrs-ext=off` disables) | `0` valid / `13` broken / refused lossy `VIEW` | Bounds: `3a_liveness_witness`, `2c_on_the_fly_quotient`, tier `bounded_temporal_witness` |
| `4F` | Hybrid `BMC`/k-induction/`IC3-PDR`/DBM, `2B+` `flat-jit` `\cdot`, nested `1A+` | `tlc-rs --tlcrs-engine=symbolic` / default ON | `0` proved / `12` refuted / `7` inconclusive | Depth `<= 64`; `<= 8` clocks / `<= 2,048` zones; `flat-jit` `\cdot` depth `<= 4` |
| `5.1-dir` | Native `\* @...` directives and Lamport history soundness | Default ON (`--tlcrs-ext=off` ignores) | `0` valid / `150` violation | Single-line `\* @...` before `====`; no `CHOOSE`, no meta-clauses |
| `5.1-bp` | Structural summary and transitive `evidence_hash` | `--tlcrs-blueprint-json` / `--tlcrs-blueprint-full` / `--tlcrs-metrics-json` | `0` (`tlcrs.blueprint.v1` / `tlcrs.metrics.v1`) | `<= 400` tokens default; prose comments excluded from hash |
| `5.1-wit` | Ordered multi-waypoint reachability | `--tlcrs-witness P1,P2` (`--tlcrs-witness-full`, `--tlcrs-witness-max-states`) | `0` found / `7` bounded / `8` unreachable | `1..=8` waypoints; `(State, stage)` product; `STEP_DELTA <= 300` tokens |
| `5.1-ref` | Refinement gate, `MITIGATION_VERIFIED`, `ONTOLOGY_DOMAIN_DRIFT` | `--tlcrs-check-refinement` | `0` ok / `5` vacuous / `9` failed | Strict mitigation requires `VALID_EXHAUSTIVE`, `proof=yes`, `vacuity=0`, zero constraints |
| `5.2-tr` | Safety trace replay and map skeleton | `--tlcrs-trace-validate` / `--tlcrs-trace-map` / `--tlcrs-trace-map-init` | `0` ok / `2` refused / `5` vacuous / `7` bounded / `15` invalid / `16` reordered | `proof=no`, frontier `1024`/`10000`, silent `<= 4`, `4096`/step, `100000` total |
| `5.2-mbt` | Persistent low-latency MBT loop | MCP `tlcrs_trace_validate` / `tlcrs_trace_validate_batch` | JSON (`tlcrs.trace_validate.v1`) | `1..=256` traces per loaded spec, `policy.rs` confinement |
| `5.3-gap` | Classify `4D`/`4F` inductive CTI reachability | `--tlcrs-inductive-gap` (`--tlcrs-inductive-gap-full`, `--tlcrs-inductive-gap-max-states`) / MCP `tlcrs_inductive_gap` | `0` proved / `12` bug / `17` unreachable / `7` bounded | `step_delta <= 300` tokens; strict domain/constraint/`VIEW`/orbit guards |

## 3. Mandatory Agent Boundaries

1. Pass `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` and `TLCRS_ENGINE=interp` when checking classic Java TLC `1.8.0` parity.
2. Do not claim `proof=yes` for `--tlcrs-audit` (`2E`), `--tlcrs-check-vacuity` (`4A`), `--tlcrs-ontology` (`3C`/`4C`), or `exit 7` (`4D`/`4F`).
3. Do not pass lossy `VIEW` expressions or `-dfid` together with temporal `\EE` (`3A`/`4E`). Var/tuple `VIEW` projections covering all referenced variables are allowed.
4. Run `--tlcrs-check-vacuity=strict` in CI to fail vacuous models with `exit 5` (`VACUITY_DETECTED`, `proof=no`).
5. Fail closed on opaque formulas under `--tlcrs-inductive` (`4D`) or `--tlcrs-engine=symbolic` (`4F`): expect `exit 7` (`proof=no`).
6. Treat `100,000` (`2B` interp), `4` (`2B+` `flat-jit`), `2,000,000` (`2C`), `512` tuples (`3A`), and `depth <= 64` (`4F`) as hard declared limits.
7. Do not claim `WITNESS_UNREACHABLE_EXHAUSTIVE` (`exit 8`) after truncation. Expect `exit 7` (`WITNESS_INCONCLUSIVE_BOUNDED`).
8. Do not treat `MITIGATION_VERIFIED` as active when `CONSTRAINT`, `ACTION_CONSTRAINT`, or `vacuity_count > 0` holds.
9. Do not claim `proof=yes` for `--tlcrs-trace-validate` (`5.2`). It checks finite safety prefixes only.
10. Do not drop invariant variables in `dropped_fields` or pass temporal properties to `--tlcrs-trace-validate`. Expect exit `2`.

## 4. Verification Reproduction

```sh
python3 examples/10-beyond-tlc/verify-beyond-tlc.py
python3 scripts/beyond-tlc-scorecard.py \
  --jar .refs/tla2tools-1.8.0.jar \
  --tlc-rs target/release/tlc-rs \
  --md obsidian-vault/02-Verification/BEYOND-TLC-SCORECARD.md
```

