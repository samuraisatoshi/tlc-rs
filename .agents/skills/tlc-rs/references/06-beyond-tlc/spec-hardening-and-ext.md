# Beyond-TLC Spec Hardening & Unified Defaults (ASD-STE100)

## Rules

1. Unified `tlc-rs` enables `Auto` (`flat-jit`), `--tlcrs-ext`, `--tlcrs-check-machine-closure`, and `--tlcrs-audit=warn` by default.
2. Pass `--tlcrs-ext=off --tlcrs-check-machine-closure=off --tlcrs-audit=off` with `TLCRS_ENGINE=interp` for classic TLC `1.8.0` parity.
3. Run `tlcrs_spec_audit` (`--tlcrs-audit`) before BFS to block or inspect weak invariants and orphan state.
4. Run `tlcrs_ontology_check` (`--tlcrs-ontology`) to catch domain-term and refinement gaps before checking.
5. Pass `--tlcrs-ontology-turtle` or `--tlcrs-ontology-lean` during BFS for single-parse export via built-in `oxrdf`/`oxttl`.
6. Use unified `tlc-rs` for exact `Reals` rationals exceeding `i128` (`3B`, up to `10^96`).
7. Do not claim `proof=yes` for `--tlcrs-audit` (`2E`) or `--tlcrs-ontology` (`3C`).
8. Do not combine `VIEW` or `-dfid` with temporal `\EE` witness checks (`3A`).
9. Omit `turtle_out` and `lean_out` when calling `tlcrs_ontology_check` in `readonly` MCP mode.
10. Read `Opt-in fix:` guidance in `HOW` when classic-parity mode rejects extended syntax.

## Problem-to-Tool Routing Table

| Track | Spec Problem | Default / Flag / MCP Argument | Expected Exit | Declared Bound |
| :---: | :--- | :--- | :---: | :--- |
| `1A` | Primed conjunct order rejected | Default ON (`--tlcrs-ext=off` disables) | `0` | Top-level conjuncts only |
| `1B` | Unclosed fairness passes vacuously | Default ON (auto-skips `-dfid`/`-simulate`/`-recover`) | `13` | Finite explored graphs |
| `1C` | `<><<A>>_v` or `P => [][A]_v` rejected | Default ON (`--tlcrs-ext=off` disables) | `0` | Precondition `P` level `<= 1` |
| `2A` | While-plus `-+->` rejected | Default ON (`--tlcrs-ext=off` disables) | `0` / `13` | Finite-state checking |
| `2B` | `\cdot` or `ENABLED Next^+` rejected | Default ON (`--tlcrs-ext=off` disables) | `0` | `100,000` intermediate states |
| `2C` | `SYMMETRY` liveness warns `2279` | Default ON (`--tlcrs-ext=off` disables) | `13` | `2,000,000` concrete states |
| `2D` | High RAM on discrete domains | Automatic (`tla-layout` + `jit/`) | Identical | Exact compaction (`1.99x-2.73x`) |
| `2E` | Weak specs and orphan variables | Default `warn` on stderr; `--tlcrs-audit` / `--tlcrs-audit-strict` | `0` / `5` | Heuristics only (`proof=no`) |
| `3A` | Temporal `\EE` refinement rejected | Default ON (`--tlcrs-ext=off` disables) | `0` / `13` | `<= 512` tuples; no `VIEW`/`-dfid` |
| `3B` | `Reals` `/` rejected or `i128` overflow | Default ON (`BigRational` built in) | `0` | Exact `Q` and `Infinity` to `10^96` |
| `3C` | Term drift or Lean 4 skeleton export | `--tlcrs-ontology` / `--tlcrs-ontology-{turtle,lean}` | `0` / `6` | Skeletons only (`proof=no`) |
