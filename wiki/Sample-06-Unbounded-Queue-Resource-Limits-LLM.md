# Sample 06 — Unbounded Queues and Guardrails (`Sample-06-Unbounded-Queue-Resource-Limits-LLM`)

> **Human Edition**: [`Sample-06-Unbounded-Queue-Resource-Limits`](./Sample-06-Unbounded-Queue-Resource-Limits) · **Router**: [`07-Guided-Samples-For-Developers-LLM`](./07-Guided-Samples-For-Developers-LLM)

## 1. `5W2H` Context Header

```text
WHO=llm-agent
WHAT=SAMPLE_06_UNBOUNDED_STATE_SPACE_AND_GUARDRAILS
WHEN=handling-infinite-counters-or-configuring-tlcrs-max-limits
WHERE=examples/06-live-query-and-limit/UnboundedQueue.tla
WHY=prevent-runaway-memory-and-distinguish-bounded-checks-from-exhaustive-proofs
HOW=tlc-rs --tlcrs-max-time 2s --tlcrs-llm UnboundedQueue.tla
HOW_MUCH=limit_exit=4,dfid_exit=0,proof_on_limit=no
```

## 2. Execution Outcomes on `UnboundedQueue.tla`

| Invocation | `5W2H` `WHAT` | Exit | `proof` | Meaning |
| :--- | :--- | :---: | :---: | :--- |
| `tlc-rs --tlcrs-max-time 2s --tlcrs-llm` | `LIMIT_STOPPED` | `4` | `no` | Cooperative stop at `2s` with partial totals. |
| `tlc-rs -dfid 6 --tlcrs-llm` | `DFID_BOUNDED_VALID` | `0` | `no` | Valid up to depth `6` only (not an unbounded proof). |

## 3. Agent Rules

1. Always pass `--tlcrs-max-time` and `--tlcrs-max-memory` when running specs whose state-space bounds are unknown.
2. Do not claim `VALID_EXHAUSTIVE` when `WHAT=LIMIT_STOPPED` or `WHAT=DFID_BOUNDED_VALID`.
