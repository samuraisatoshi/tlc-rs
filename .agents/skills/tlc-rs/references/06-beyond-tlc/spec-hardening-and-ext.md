# Beyond-TLC & Wave 4 Spec Hardening

# Beyond-TLC & Wave 4 Spec Hardening (`v0.10.0`, ASD-STE100)

## Rules

1. Unified `tlc-rs` enables `Auto` (`flat-jit`), `--tlcrs-ext`, `--tlcrs-check-machine-closure`, and `--tlcrs-audit=warn` by default.
2. Pass `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` with `TLCRS_ENGINE=interp` for classic TLC `1.8.0` parity.
3. Run `--tlcrs-check-vacuity=strict` (`4A`) during exhaustive BFS to fail vacuous antecedents or fairness (`exit 5`, `proof=no`).
4. Run `tlcrs_spec_audit` (`--tlcrs-audit`) before BFS to block or inspect weak invariants and orphan state.
5. Run `tlcrs_ontology_check` (`--tlcrs-ontology`) to catch domain-term drift; pass `--tlcrs-ontology-lean` for `0`-`sorry` scalar Lean 4 (`4C`).
6. Run `--tlcrs-inductive` (`--tlcrs-proof-cert`, `--tlcrs-inductive-smt`) to prove `Init => Inv` and `Inv /\ Next => Inv'` without BFS (`exit 0/7/12`).
7. Run `--tlcrs-engine=symbolic` (`--tlcrs-symbolic-depth=<1..=64>`) for hybrid `BMC`, *k*-induction, `IC3-PDR`, and clock-zone `DBM` (`exit 0/7/12`).
8. Do not claim `proof=yes` for `--tlcrs-audit` (`2E`), `--tlcrs-check-vacuity` (`4A`), `--tlcrs-ontology` (`3C`/`4C`), or `exit 7` (`4D`/`4F`).
9. Allow sound var/tuple `VIEW` with temporal `\EE` (`3A`/`4E`); refuse lossy `VIEW` and `-dfid`.
10. Omit `turtle_out` and `lean_out` when calling `tlcrs_ontology_check` in `readonly` MCP mode.

## Problem-to-Tool Routing Table

| Track | Spec Problem | Default / Flag | Expected Exit | Declared Bound |
| :---: | :--- | :--- | :---: | :--- |
| `1A` | Primed conjunct order rejected | Default ON (`--tlcrs-ext=off` disables) | `0` | Top-level + nested `\/`, `IF`, `\E` in `flat-jit` |
| `1B` | Unclosed fairness passes vacuously | Default ON (`--tlcrs-check-machine-closure=off`) | `13` | Finite graphs; causal MUS `<= 32` conjuncts |
| `1C` | `<><<A>>_v` or `P => [][A]_v` rejected | Default ON (`--tlcrs-ext=off` disables) | `0` | General `P` via action-aware tableau (`1C+`) |
| `2A` | While-plus `-+->` rejected | Default ON (`--tlcrs-ext=off` disables) | `0` / `13` | Finite-state; circular AG liveness rejected |
| `2B` | `\cdot` or `ENABLED Next^+` rejected | Default ON (`--tlcrs-ext=off` disables) | `0` | `flat-jit` `depth <= 4` + `interp` `100,000` mid |
| `2C` | `SYMMETRY` liveness warns `2279` | Default ON (`--tlcrs-ext=off` disables) | `13` | Coset quotient (`2C+`) + `2,000,000` lifted |
| `2D` | High RAM on discrete domains | Automatic (`tla-layout` + `jit/`) | Identical | Exact compaction (`1.99x–2.73x`) |
| `2E` | Weak specs and orphan variables | Default `warn`; `--tlcrs-audit-strict` | `0` / `5` | Heuristics only (`proof=no`) |
| `3A` | Temporal `\EE` refinement rejected | Default ON (`--tlcrs-ext=off` disables) | `0` / `13` | `<= 512` tuples; liveness, CEGIS, `LRAT`/`DRAT` |
| `3B` | `Reals` `/` rejected or `i128` overflow | Default ON (`BigRational` built in) | `0` | Exact `Q` and `Infinity` to `10^96` |
| `3C` | Term drift or Lean 4 export | `--tlcrs-ontology` / `--tlcrs-ontology-*` | `0` / `6` | Typed scalar Lean 4 (`0` `sorry`, `proof=no`) |
| `4A` | Vacuous antecedents or fairness | `--tlcrs-check-vacuity[=warn\|strict\|off]` | `0` / `5` | Exhaustive BFS only (`proof=no`) |
| `4B` | Unexplained unclosed fairness or AG | Default ON (`--tlcrs-ext=off` disables) | `0` / `13` | `1B+` MUS + `1C+` general `P` + `2A+` AG |
| `4C` | Semantic Lean 4 obligations | `--tlcrs-ontology-lean <file>` | `0` / `6` | Scalar FM/congruence (`0` `sorry`, `proof=no`) |
| `4D` | Inductive proofs / SMT2 / certs | `--tlcrs-inductive` / `--tlcrs-proof-cert` | `0`/`7`/`12` | Scalar LIA-FM + `LRAT`/`DRAT` |
| `4E` | `\EE` liveness + sound `VIEW` + `2C+` | Default ON (`--tlcrs-ext=off` disables) | `0` / `13` | `<= 512` tuples; refuses lossy `VIEW`/`-dfid` |
| `4F` | Symbolic `BMC`/k-ind/`IC3-PDR`/DBM | `--tlcrs-engine=symbolic` | `0`/`7`/`12` | `depth <= 64`, `<= 8` clocks, `<= 2,048` zones |

