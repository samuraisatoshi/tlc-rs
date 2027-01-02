# Wave 5.3 — Inductive CTI Gap Workbench

Use `--tlcrs-inductive-gap` to triage `4D` and `4F` counterexamples to induction (CTI).

## Commands

```sh
tlc-rs --tlcrs-inductive-gap -config <Spec>.cfg <Spec>.tla
tlc-rs --tlcrs-inductive-gap --tlcrs-inductive-gap-full -config <Spec>.cfg <Spec>.tla
tlc-rs --tlcrs-inductive-gap --tlcrs-inductive-gap-max-states 10000 -config <Spec>.cfg <Spec>.tla
```

## Verdicts and Exit Codes (`tlcrs.inductive_gap.v1`)

| Verdict | Exit | `proof` | Meaning |
| :--- | :---: | :---: | :--- |
| `INDUCTIVE_PROVED` | `0` | `true` | `4D` or `4F` proved all invariants. |
| `REACHABLE_BUG` | `12` | `false` | BFS reached a state violating the target invariant. |
| `UNREACHABLE_EXHAUSTIVE` | `17` | `false` | BFS finished with `queue=0`, zero truncation, and all guards satisfied. |
| `UNKNOWN_BOUNDED` | `7` | `false` | Exhaustiveness guard failed or no CTI was synthesized. |
| `REFUSED` | `2` | `false` | Missing `INVARIANT` or `Init`/`Next`. |

## Strict Rules

1. Do not treat exit `17` as `proof=yes`.
2. Expect exit `7` whenever `CONSTRAINT`, `ACTION_CONSTRAINT`, lossy `VIEW`, domain mismatch, or truncation occurs.
3. Default `step_delta` stays at `300` tokens maximum.
4. Use MCP tool `tlcrs_inductive_gap` in `readonly` mode for agent triage loops.
