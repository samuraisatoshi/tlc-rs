# Sample 02 — Dead Code and False Green (`Sample-02-Payment-Escrow-Dead-Code-LLM`)

> **Human Edition**: [`Sample-02-Payment-Escrow-Dead-Code`](./Sample-02-Payment-Escrow-Dead-Code) · **Router**: [`07-Guided-Samples-For-Developers-LLM`](./07-Guided-Samples-For-Developers-LLM)

## 1. `5W2H` Context Header

```text
WHO=llm-agent
WHAT=SAMPLE_02_VACUITY_DEAD_ACTION_DECOMPOSITION
WHEN=explaining-coverage-gates-and-false-positive-specs
WHERE=examples/02-vacuity-dead-action/PaymentEscrow.tla
WHY=prevent-claiming-proof-when-an-action-branch-is-unreachable
HOW=tlc-rs -coverage 1 --tlcrs-llm -config PaymentEscrow.cfg PaymentEscrow.tla
HOW_MUCH=exit=0,generated=4,distinct=3,dead_count=1
```

## 2. Root Cause Decomposition

| Element | Code Equivalent | Defect |
| :--- | :--- | :--- |
| `FundEscrow` / `ReleaseEscrow` | Happy-path checkout | Transitions `"created" -> "funded" -> "settled"`. |
| `RefundOnExpired` | `if (order.status === "expired")` | Unreachable guard (`0` transitions produce `"expired"`). |
| `-coverage 1` | Dead-branch profiler | Emits `dead_count=1` and flags `RefundOnExpired` with count `0`. |

## 3. Verification Rules

1. Always pass `-coverage 1` on safety checks before accepting `exit=0`.
2. Do not claim `VALID_EXHAUSTIVE` proof unless `dead_count=0`.
3. Add the missing transition (`"funded" -> "expired"`) and re-run until `dead_count=0`.
