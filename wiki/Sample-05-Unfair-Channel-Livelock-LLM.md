# Sample 05 — Infinite Retry Storm and Livelock (`Sample-05-Unfair-Channel-Livelock-LLM`)

> **Human Edition**: [`Sample-05-Unfair-Channel-Livelock`](./Sample-05-Unfair-Channel-Livelock) · **Router**: [`07-Guided-Samples-For-Developers-LLM`](./07-Guided-Samples-For-Developers-LLM)

## 1. `5W2H` Context Header

```text
WHO=llm-agent
WHAT=SAMPLE_05_TEMPORAL_LIVENESS_LASSO_DECOMPOSITION
WHEN=explaining-livelocks-retry-storms-and-exit-13-lassos
WHERE=examples/05-temporal-liveness-lasso/UnfairChannel.tla
WHY=distinguish-deadlock-exit-11-from-infinite-loop-livelock-exit-13
HOW=tlc-rs --tlcrs-llm -config UnfairChannel.cfg UnfairChannel.tla
HOW_MUCH=exit=13,generated=5,distinct=4,cycle_back_to_state=2
```

## 2. Liveness Anatomy

| Concept | TLA+ Syntax | Developer Meaning |
| :--- | :--- | :--- |
| Weak fairness on `Next` | `WF_vars(Next)` | System keeps executing steps (`DropPacket` + `Retransmit` satisfies `WF_vars(Next)`). |
| Eventual guarantee | `<>(delivered = TRUE)` | Every infinite execution must eventually deliver. |
| Counterexample lasso | `State 2 <-> State 3` | Tarjan SCC cycle where `delivered` stays `FALSE` forever (`exit=13`). |

## 3. Fix Patterns

1. Add a bounded retry counter (`retries < MaxRetries`) with fallback terminal routing for deterministic SLA closure.
2. Alternatively, specify `SF_vars(Deliver)` when assuming the physical network delivers at least once under repeated retries.
