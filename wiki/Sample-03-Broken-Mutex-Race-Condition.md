# Sample 03 — Check-Then-Act Race Condition (`BrokenMutex.tla`)

> **LLM Edition**: Read [`Sample-03-Broken-Mutex-Race-Condition-LLM`](./Sample-03-Broken-Mutex-Race-Condition-LLM) · **Back to Index**: [`07-Guided-Samples-For-Developers`](./07-Guided-Samples-For-Developers)

## 1. The Everyday Developer Problem

Imagine two users clicking **Buy Last Concert Ticket** at the exact same millisecond:

1. Request `p1` runs `SELECT is_free FROM seats WHERE id = 1` and sees `true`.
2. Request `p2` runs the same `SELECT` before `p1` writes and also sees `true`.
3. Both requests run `UPDATE seats SET is_free = false` and double-sell the single seat.

`BrokenMutex.tla` models this classic **check-then-act** bug in `36` lines.

---

## 2. Line-by-Line Decomposition (`examples/03-invariant-violation/BrokenMutex.tla`)

| Lines in `BrokenMutex.tla` | What It Means in Backend Code |
| :--- | :--- |
| `CONSTANTS Proc` | Two concurrent request threads (`Proc = {p1, p2}` in `BrokenMutex.cfg`). |
| `VARIABLES pc, lockFree` | `pc[p]`: current code line of thread `p` (`"idle"`, `"entering"`, `"cs"`); `lockFree`: boolean lock flag. |
| `ObserveFree(p)` | **Step 1 (Read)**: Thread `p` checks `lockFree = TRUE` and moves to `"entering"` **without setting `lockFree = FALSE` yet**. |
| `EnterCS(p)` | **Step 2 (Write)**: Thread `p` is already `"entering"`, so it sets `lockFree' = FALSE` and enters critical section `"cs"`. |
| `ExitCS(p)` | Thread `p` leaves `"cs"`, resets `lockFree' = TRUE`, and returns to `"idle"`. |
| `MutualExclusion` | Assertion: if `pc[p] = "cs"` and `pc[q] = "cs"`, then `p` and `q` must be the same thread (`p = q`). |

---

## 3. Run It and Read the Counterexample Trace

1. Run `BrokenMutex.tla` with `--tlcrs-llm` to trigger the race condition.
2. Inspect the `4`-state trace (`exit=12`, `WHAT=INVARIANT_VIOLATED`).

```sh
tlc-rs --tlcrs-llm -config examples/03-invariant-violation/BrokenMutex.cfg examples/03-invariant-violation/BrokenMutex.tla
```

| Trace State | What Happened | Variable Snapshot |
| :---: | :--- | :--- |
| `State 1` | Initial state | `pc = (p1 :> "idle" @@ p2 :> "idle")`, `lockFree = TRUE` |
| `State 2` | `p1` reads `lockFree = TRUE` | `pc[p1] = "entering"`, `lockFree = TRUE` |
| `State 3` | `p2` also reads `lockFree = TRUE` before `p1` writes | `pc[p1] = "entering"`, `pc[p2] = "entering"` |
| `State 4–5` | Both `p1` and `p2` enter `"cs"` | `pc[p1] = "cs"`, `pc[p2] = "cs"` (**`MutualExclusion` violated!**) |

---

## 4. How to Fix It in Real Code

Merge the check and the write into **one atomic operation** (`UPDATE ... WHERE lock_free = true`, Redis `SET NX`, or an atomic `compare_exchange`).  
In TLA+, merge `ObserveFree(p)` and `EnterCS(p)` into one action that checks `lockFree = TRUE` and sets `lockFree' = FALSE` in the same step.
