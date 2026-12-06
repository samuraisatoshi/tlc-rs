# PlusCal Authoring Workflow (ASD-STE100)

## Rules

1. Write procedural algorithms inside `(* --algorithm Name { ... } *)` comments.
2. Add explicit labels on `while` loops, `call`/`return` pairs, and multi-process branches.
3. Run `tlc-rs --tlcrs-pcal <Spec>.tla` to generate the `BEGIN/END TRANSLATION` block without Java.
4. Run `tlc-rs --tlcrs-pcal --check <Spec>.tla` in CI to detect checksum drift (`exit=1`).
5. Pass `--tlcrs-translate` during model checking to translate PlusCal before BFS starts.
6. Do not edit text between `\* BEGIN TRANSLATION` and `\* END TRANSLATION`.

## Commands

| Goal | Command |
| :--- | :--- |
| Translate in place | `tlc-rs --tlcrs-pcal <Spec>.tla` |
| Check CRC-32 sync only | `tlc-rs --tlcrs-pcal --check --tlcrs-llm <Spec>.tla` |
| Preview translated TLA+ | `tlc-rs --tlcrs-pcal --stdout <Spec>.tla` |
| Report auto-added labels | `tlc-rs --tlcrs-pcal --report-labels <Spec>.tla` |
| Translate and prove | `tlc-rs --tlcrs-translate --tlcrs-max-time 60s --tlcrs-llm -coverage 1 <Spec>.tla` |

## Exit Codes

| Exit | Verdict | Required Action |
| :--- | :--- | :--- |
| `0` | `PCAL_TRANSLATED` / `PCAL_SYNCED` | Run `--tlcrs-sany` next. |
| `1` | `PCAL_DRIFT` | Run `tlc-rs --tlcrs-pcal <Spec>.tla` to refresh the translation. |
| `150` | `PCAL_ERROR` / `PCAL_NO_ALGORITHM` | Add `--algorithm` or fix the span in `WHERE`. |
