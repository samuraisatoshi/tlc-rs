# SANY Static Preflight & Spec Hygiene (ASD-STE100)

## Rules

1. Run `tlc-rs --tlcrs-sany --tlcrs-llm <Spec>.tla` after every edit to `.tla` or `.cfg`.
2. Treat `WHAT=SANY_VALID` (`proof=no`) as static syntax, semantic, and `.cfg` validation only.
3. Inspect `ACTION_READS`, `ACTION_WRITES`, and `INDEPENDENT_PAIRS` to check variable isolation across actions.
4. Define a `TypeOK` invariant in every specification and list `INVARIANT TypeOK` in `.cfg`.
5. Do not write weak invariants that only repeat action guards.
6. Bound all `CONSTANTS` to small finite values (`2..3` processes, `2..4` items) in `.cfg`.
7. Exact `Reals` (`BigRational`, `3B`) are enabled by default in `tlc-rs`; pass `--tlcrs-ext=off` for classic TLC `1.8.0` bounds.

## `.cfg` Configuration Guide

| Directive | When to Use | Key Interaction / Limit |
| :--- | :--- | :--- |
| `SPECIFICATION Spec` | PlusCal models, `WF_`/`SF_` fairness, and `<>` liveness | Required for temporal `PROPERTY` checks |
| `INIT Init` / `NEXT Next` | Safety-only TLA+ specs without fairness | Faster setup for invariant and deadlock checks |
| `SYMMETRY Sym` | Equivalent model-value permutations or `OrdinalSymmetry(D)` | Enable `--tlcrs-ext` for sound liveness (`0` warning `2279`) |
| `CONSTRAINT StateBound` | Infinite counters, retries, or queues | Bounds reachable graph for exhaustive BFS |
| `POSTCONDITION CheckStats` | Check `TLCGet("stats")` after search ends | Exits `10` on failure |
| `VIEW ViewExpr` | Project states during fingerprinting | Do not combine with temporal `\EE` (`3A`) |
| `CHECK_DEADLOCK FALSE` | Intentionally terminating flows or PlusCal `"Done"` | Keep enabled for concurrent lock/protocol specs |

## Commands

| Goal | Command |
| :--- | :--- |
| Validate `.tla`, `.cfg`, and action dependencies | `tlc-rs --tlcrs-sany --tlcrs-llm <Spec>.tla` |
| Validate against a custom `.cfg` | `tlc-rs --tlcrs-sany --tlcrs-llm -config <Cfg>.cfg <Spec>.tla` |
| Query structured dependency JSON via MCP | Call `tlcrs_sany_check` (`action_reads`, `action_writes`, `independent_pairs`) |
| Show human coach excerpt on syntax error | `tlc-rs --tlcrs-sany --tlcrs-explain=human <Spec>.tla` |
| Audit spec quality before BFS (`proof=no`) | `tlc-rs --tlcrs-audit --tlcrs-llm <Spec>.tla` or `tlcrs_spec_audit` |
| Check ontology terms and gaps (`proof=no`) | `tlc-rs --tlcrs-ontology --tlcrs-llm <Spec>.tla` or `tlcrs_ontology_check` |

## Exit Codes

| Exit | Verdict | Required Action |
| :--- | :--- | :--- |
| `0` | `SANY_VALID` | Inspect `WHO` and `INDEPENDENT_PAIRS`, then run bounded BFS. |
| `5` | `QUALITY_WEAK` | Fix weak invariants, missing failures, or orphan state (`--tlcrs-audit`). |
| `6` | `ONTOLOGY_GAPS` | Resolve coverage or refinement gaps (`--tlcrs-ontology`). |
| `150` | `SYNTAX_OR_SEMA_ERROR` | Fix the `.tla` line in `WHERE`, then re-run `--tlcrs-sany`. |
| `151` | `CONFIG_ERROR` | Fix undefined identifiers or syntax in `.cfg`, then re-run. |
