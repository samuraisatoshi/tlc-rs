# Beyond-TLC Spec Hardening & Opt-In Extensions (ASD-STE100)

## Rules

1. Keep default `tlc-rs` runs flag-free when verifying Java TLC `1.8.0` parity.
2. Run `tlcrs_spec_audit` (`--tlcrs-audit`) before BFS to flag weak invariants and orphan state.
3. Run `tlcrs_ontology_check` (`--tlcrs-ontology`) to catch domain-term and refinement gaps before checking.
4. Set `check_machine_closure: true` (`--tlcrs-check-machine-closure`) to catch non-machine-closed fairness assumptions (`1B`).
5. Set `ext: true` (`--tlcrs-ext`) for `1A`, `1C`, `2A`, `2B`, `2C`, `3A`, and `3B`.
6. Use `tlc-rs-ext --tlcrs-ext` for exact `Reals` rationals exceeding `i128` (`3B`, up to `10^96`).
7. Do not claim `proof=yes` for `--tlcrs-audit` (`2E`) or `--tlcrs-ontology` (`3C`).
8. Do not combine `VIEW` or `-dfid` with temporal `\EE` witness checks (`3A`).
9. Omit `turtle_out` and `lean_out` when calling `tlcrs_ontology_check` in `readonly` MCP mode.
10. Read `Opt-in fix:` guidance in `HOW` when classic TLC rejects extended syntax.

## Problem-to-Tool Routing Table

| Track | Spec Problem | CLI Flag or MCP Argument | Expected Exit | Declared Bound |
| :---: | :--- | :--- | :---: | :--- |
| `1A` | Primed conjunct order rejected | `--tlcrs-ext` / `ext: true` | `0` | Top-level conjuncts only |
| `1B` | Unclosed fairness passes vacuously | `--tlcrs-check-machine-closure` / `check_machine_closure: true` | `13` | Finite explored graphs |
| `1C` | `<><<A>>_v` or `P => [][A]_v` rejected | `--tlcrs-ext` / `ext: true` | `0` | Precondition `P` level `<= 1` |
| `2A` | While-plus `-+->` rejected | `--tlcrs-ext` / `ext: true` | `0` / `13` | Finite-state checking |
| `2B` | `\cdot` or `ENABLED Next^+` rejected | `--tlcrs-ext` / `ext: true` | `0` | `100,000` intermediate states |
| `2C` | `SYMMETRY` liveness warns `2279` | `--tlcrs-ext` / `ext: true` | `13` | `2,000,000` concrete states |
| `2D` | High RAM on discrete domains | Automatic (`tla-layout` + `jit/`) | Identical | Exact compaction (`1.99x-2.73x`) |
| `2E` | Weak specs and orphan variables | `--tlcrs-audit` / `tlcrs_spec_audit` | `0` / `5` | Heuristics only (`proof=no`) |
| `3A` | Temporal `\EE` refinement rejected | `--tlcrs-ext` / `ext: true` | `0` / `13` | `<= 512` tuples; no `VIEW`/`-dfid` |
| `3B` | `Reals` `/` rejected or `i128` overflow | `tlc-rs-ext --tlcrs-ext` | `0` | Exact `Q` and `Infinity` to `10^96` |
| `3C` | Term drift or Lean 4 skeleton export | `--tlcrs-ontology` / `tlcrs_ontology_check` | `0` / `6` | Skeletons only (`proof=no`) |
