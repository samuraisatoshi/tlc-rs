# Chapter 7 — Guided Samples Router (`07-Guided-Samples-For-Developers-LLM`)

> **Human Edition**: [`07-Guided-Samples-For-Developers`](./07-Guided-Samples-For-Developers)

## 1. `5W2H` Context Header

```text
WHO=llm-agent
WHAT=GUIDED_SAMPLES_CATALOG_FOR_DEVELOPERS
WHEN=teaching-tla-or-selecting-reference-pattern-from-examples
WHERE=examples/01..09,wiki/Sample-01..09
WHY=map-backend-engineering-bugs-to-runnable-tlc-rs-specifications
HOW=dispatch-to-specific-sample-llm-page
HOW_MUCH=samples=9,verdict_classes=5,deps=0
```

## 2. Sample Dispatch Table

| Sample ID | LLM Page | Source Directory | Bug Class / Pattern | Exit |
| :--- | :--- | :--- | :--- | :---: |
| `01` | [`Sample-01-Two-Phase-Commit-LLM`](./Sample-01-Two-Phase-Commit-LLM) | `examples/01-valid-exhaustive` | Atomic distributed commit (`VALID_EXHAUSTIVE`) | `0` |
| `02` | [`Sample-02-Payment-Escrow-Dead-Code-LLM`](./Sample-02-Payment-Escrow-Dead-Code-LLM) | `examples/02-vacuity-dead-action` | Unreachable branch (`dead_count=1` under `-coverage 1`) | `0` |
| `03` | [`Sample-03-Broken-Mutex-Race-Condition-LLM`](./Sample-03-Broken-Mutex-Race-Condition-LLM) | `examples/03-invariant-violation` | Check-then-act race (`INVARIANT_VIOLATED`) | `12` |
| `04` | [`Sample-04-Dining-Philosophers-Deadlock-LLM`](./Sample-04-Dining-Philosophers-Deadlock-LLM) | `examples/04-deadlock` | Circular lock order (`DEADLOCK_REACHED`) | `11` |
| `05` | [`Sample-05-Unfair-Channel-Livelock-LLM`](./Sample-05-Unfair-Channel-Livelock-LLM) | `examples/05-temporal-liveness-lasso` | Infinite retry lasso (`TEMPORAL_VIOLATED`) | `13` |
| `06` | [`Sample-06-Unbounded-Queue-Resource-Limits-LLM`](./Sample-06-Unbounded-Queue-Resource-Limits-LLM) | `examples/06-live-query-and-limit` | Unbounded state space (`LIMIT_STOPPED`, `-dfid`) | `4` |
| `07` | [`Sample-07-Tax-Reform-Pricing-Engine-LLM`](./Sample-07-Tax-Reform-Pricing-Engine-LLM) | `examples/07-sap-pricing-br-2027` | `37`-var integer business rules (`SYMMETRY`, `VIEW`, `WF_vars`) | `0/12` |
| `08` | [`Sample-08-Engine-Self-Verification-LLM`](./Sample-08-Engine-Self-Verification-LLM) | `examples/08-tlcrs-self-verification` | Cooperative worker pause and checkpoint safety | `0/12` |
| `09` | [`Sample-09-PlusCal-Token-Bucket-LLM`](./Sample-09-PlusCal-Token-Bucket-LLM) | `examples/09-pluscal-agentic-workflow` | Imperative PlusCal `--tlcrs-pcal` rate limiter | `0/12` |

## 3. Agent Rules for Teaching Junior Developers

1. Translate every TLA+ operator into concrete imperative code (`struct` fields, `if` guards, immutable map updates).
2. Always run `-coverage 1` when demonstrating `exit=0` samples so unreachable actions remain visible.
3. Explain counterexample traces step by step as concrete state diffs (`STEP_DELTA`).
