# Sample 03 — Check-Then-Act Race Condition (`Sample-03-Broken-Mutex-Race-Condition-LLM`)

> **Human Edition**: [`Sample-03-Broken-Mutex-Race-Condition`](./Sample-03-Broken-Mutex-Race-Condition) · **Router**: [`07-Guided-Samples-For-Developers-LLM`](./07-Guided-Samples-For-Developers-LLM)

## 1. `5W2H` Context Header

```text
WHO=llm-agent
WHAT=SAMPLE_03_INVARIANT_VIOLATION_RACE_CONDITION
WHEN=explaining-check-then-act-races-and-exit-12-counterexamples
WHERE=examples/03-invariant-violation/BrokenMutex.tla
WHY=show-how-non-atomic-read-then-write-breaks-mutual-exclusion
HOW=tlc-rs --tlcrs-llm -config BrokenMutex.cfg BrokenMutex.tla
HOW_MUCH=exit=12,generated=13,distinct=9,trace_len=5
```

## 2. Defect & Fix Mapping

| Pattern | TLA+ Representation | Outcome |
| :--- | :--- | :--- |
| Broken check-then-act | `ObserveFree(p)` reads `lockFree = TRUE`, then separate `EnterCS(p)` sets `lockFree' = FALSE` | `INVARIANT_VIOLATED` (`exit=12`, both `p1` and `p2` in `"cs"`). |
| Atomic compare-and-swap fix | Single action: `pc[p] = "idle" /\ lockFree = TRUE /\ lockFree' = FALSE /\ pc' = [pc EXCEPT ![p] = "cs"]` | `VALID_EXHAUSTIVE` (`exit=0`). |

## 3. Verification Steps

1. Run `tlc-rs --tlcrs-llm -config examples/03-invariant-violation/BrokenMutex.cfg examples/03-invariant-violation/BrokenMutex.tla`.
2. Inspect `STEP_DELTA` lines showing both `p1` and `p2` transitioning through `"entering"` into `"cs"`.
