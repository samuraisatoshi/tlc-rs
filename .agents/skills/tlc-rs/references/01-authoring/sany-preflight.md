# SANY Static Preflight & Spec Hygiene (ASD-STE100)

## Rules

1. Run `tlc-rs --tlcrs-sany --tlcrs-llm <Spec>.tla` after every edit to `.tla` or `.cfg`.
2. Remember that `WHAT=SANY_VALID` always sets `proof=no` because SANY checks syntax only.
3. Define a `TypeOK` invariant in every specification and list `INVARIANT TypeOK` in `.cfg`.
4. Avoid tautological invariants that restate action guards without checking reachable state bounds.
5. Bound all `CONSTANTS` to small finite values (`2..3` processes, `2..4` items) in `.cfg`.
6. Divide large integers before multiplying to prevent `32`-bit TLA+ integer overflow (`exit=75`).

## Commands

| Goal | Command |
| :--- | :--- |
| Validate `.tla` (and `<Spec>.cfg` if present) | `tlc-rs --tlcrs-sany --tlcrs-llm <Spec>.tla` |
| Validate against a custom `.cfg` | `tlc-rs --tlcrs-sany --tlcrs-llm -config <Cfg>.cfg <Spec>.tla` |
| Show human coach excerpt on syntax error | `tlc-rs --tlcrs-sany --tlcrs-explain=human <Spec>.tla` |

## Exit Codes

| Exit | Verdict | Required Action |
| :--- | :--- | :--- |
| `0` | `SANY_VALID` | Inspect `WHO` (`variables`, `actions`, `invariants`) and run BFS. |
| `150` | `SYNTAX_OR_SEMA_ERROR` | Fix the `.tla` line in `WHERE` and re-run `--tlcrs-sany`. |
| `151` | `CONFIG_ERROR` | Fix undefined identifiers or syntax in `.cfg` and re-run. |
