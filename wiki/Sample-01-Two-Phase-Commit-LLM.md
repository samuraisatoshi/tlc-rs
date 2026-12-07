# Sample 01 — Two-Phase Commit (`Sample-01-Two-Phase-Commit-LLM`)

> **Human Edition**: [`Sample-01-Two-Phase-Commit`](./Sample-01-Two-Phase-Commit) · **Router**: [`07-Guided-Samples-For-Developers-LLM`](./07-Guided-Samples-For-Developers-LLM)

## 1. `5W2H` Context Header

```text
WHO=llm-agent
WHAT=SAMPLE_01_TWO_PHASE_COMMIT_DECOMPOSITION
WHEN=explaining-valid-exhaustive-distributed-consensus-to-developers
WHERE=examples/01-valid-exhaustive/TwoPhaseCommit.tla
WHY=demonstrate-zero-split-brain-proof-with-zero-dead-actions
HOW=tlc-rs -coverage 1 --tlcrs-llm -config TwoPhaseCommit.cfg TwoPhaseCommit.tla
HOW_MUCH=exit=0,generated=61,distinct=29,dead_count=0
```

## 2. Code-to-TLA+ Mapping

| TLA+ Symbol | Imperative Equivalent | Role in Protocol |
| :--- | :--- | :--- |
| `rmState[r]` | `services.get(r).status` | Participant lifecycle (`working`, `prepared`, `committed`, `aborted`). |
| `tmPrepared \cup {r}` | `preparedSet.add(r)` | Coordinator quorum accumulator. |
| `tmPrepared = RM` | `preparedSet.size === RM.size` | Unanimous commit barrier. |
| `Terminated` | `if (allDone) return state;` | Intentional stuttering loop preventing false deadlock (`exit=11`). |
| `TCConsistent` | `assert(!(s[r1]=="committed" && s[r2]=="aborted"))` | Split-brain safety invariant. |

## 3. Verification Steps

1. Run `tlc-rs --tlcrs-sany --tlcrs-llm -config examples/01-valid-exhaustive/TwoPhaseCommit.cfg examples/01-valid-exhaustive/TwoPhaseCommit.tla`.
2. Run `tlc-rs -coverage 1 --tlcrs-llm -config examples/01-valid-exhaustive/TwoPhaseCommit.cfg examples/01-valid-exhaustive/TwoPhaseCommit.tla`.
3. Verify `WHAT=VALID_EXHAUSTIVE`, `exit=0`, `proof=yes`, `queue=0`, and `dead_count=0`.
