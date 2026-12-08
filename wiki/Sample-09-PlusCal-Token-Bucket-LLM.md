# Sample 09 — PlusCal Rate Limiter (`Sample-09-PlusCal-Token-Bucket-LLM`)

> **Human Edition**: [`Sample-09-PlusCal-Token-Bucket`](./Sample-09-PlusCal-Token-Bucket) · **Router**: [`07-Guided-Samples-For-Developers-LLM`](./07-Guided-Samples-For-Developers-LLM)

## 1. `5W2H` Context Header

```text
WHO=llm-agent
WHAT=SAMPLE_09_PLUSCAL_IMPERATIVE_WORKFLOW_DECOMPOSITION
WHEN=authoring-imperative-pluscal-algorithms-for-developers
WHERE=examples/09-pluscal-agentic-workflow/TokenBucket.tla
WHY=catch-off-by-one-burst-overflow-without-handwriting-raw-tla-transitions
HOW=tlc-rs --tlcrs-translate --tlcrs-llm -config TokenBucket.cfg TokenBucket.tla
HOW_MUCH=valid_exit=0,buggy_exit=12,valid_distinct=13,buggy_distinct=3
```

## 2. PlusCal-to-TLA+ Workflow

| Step | Command | Expected `5W2H` `WHAT` |
| :--- | :--- | :--- |
| Translate PlusCal in place | `tlc-rs --tlcrs-pcal --tlcrs-llm TokenBucket.tla` | `PCAL_TRANSLATED` (`exit=0`) |
| Check drift in CI | `tlc-rs --tlcrs-pcal --check --tlcrs-llm TokenBucket.tla` | `PCAL_SYNCED` (`exit=0`) |
| Verify fixed guard (`< MaxBurst`) | `tlc-rs -coverage 1 --tlcrs-llm -config TokenBucket.cfg TokenBucket.tla` | `VALID_EXHAUSTIVE` (`exit=0`) |
| Catch off-by-one (`<= MaxBurst`) | `tlc-rs --tlcrs-llm -config TokenBucket_Buggy.cfg TokenBucket.tla` | `INVARIANT_VIOLATED` (`exit=12`) |

## 3. Agent Rules

1. Re-run `tlc-rs --tlcrs-pcal <Spec.tla>` after every edit inside `(* --algorithm ... *)`.
2. Do not hand-edit lines between `\* BEGIN TRANSLATION` and `\* END TRANSLATION`.
