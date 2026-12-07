# Sample 04 — Circular Lock Deadlock (`Sample-04-Dining-Philosophers-Deadlock-LLM`)

> **Human Edition**: [`Sample-04-Dining-Philosophers-Deadlock`](./Sample-04-Dining-Philosophers-Deadlock) · **Router**: [`07-Guided-Samples-For-Developers-LLM`](./07-Guided-Samples-For-Developers-LLM)

## 1. `5W2H` Context Header

```text
WHO=llm-agent
WHAT=SAMPLE_04_DEADLOCK_REACHED_DECOMPOSITION
WHEN=explaining-circular-lock-ordering-bugs-and-exit-11
WHERE=examples/04-deadlock/DiningPhilosophers.tla
WHY=show-how-safety-invariants-pass-while-system-still-freezes
HOW=tlc-rs --tlcrs-llm -config DiningPhilosophers.cfg DiningPhilosophers.tla
HOW_MUCH=exit=11,generated=27,distinct=14,trace_len=4
```

## 2. Deadlock State Anatomy

| Element | Code Meaning | Value at Deadlock (`State 4`) |
| :--- | :--- | :--- |
| `state[0..2]` | Worker status | All `3` workers stuck at `"hungry_with_left"`. |
| `forkHolder[0..2]` | Lock ownership table | `fork 0 -> worker 0`, `fork 1 -> worker 1`, `fork 2 -> worker 2`. |
| `Next` enabledness | Runnable transitions | Empty (`0` enabled actions -> `DEADLOCK_REACHED`, `exit=11`). |

## 3. Verification & Fix Steps

1. Run `tlc-rs --tlcrs-llm -config examples/04-deadlock/DiningPhilosophers.cfg examples/04-deadlock/DiningPhilosophers.tla` and observe `exit=11`.
2. Enforce total lock ordering (`FirstFork(p) == Min(Left, Right)`) to eliminate the cycle and achieve `exit=0`.
