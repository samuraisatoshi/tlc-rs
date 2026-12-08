# Sample 04 — Circular Lock Deadlock (`DiningPhilosophers.tla`)

> **LLM Edition**: Read [`Sample-04-Dining-Philosophers-Deadlock-LLM`](./Sample-04-Dining-Philosophers-Deadlock-LLM) · **Back to Index**: [`07-Guided-Samples-For-Developers`](./07-Guided-Samples-For-Developers)

## 1. The Everyday Developer Problem

Imagine three bank-transfer workers updating accounts `0`, `1`, and `2` in PostgreSQL:

1. Worker `0` locks Account `0` (`SELECT ... FOR UPDATE`) and waits for Account `1`.
2. Worker `1` locks Account `1` and waits for Account `2`.
3. Worker `2` locks Account `2` and waits for Account `0`.

Every worker holds one lock and waits forever for the next worker's lock.  
`DiningPhilosophers.tla` models this exact circular lock freeze using three philosophers (`0..2`) and three forks (`0..2`).

---

## 2. Line-by-Line Decomposition (`examples/04-deadlock/DiningPhilosophers.tla`)

| Lines in `DiningPhilosophers.tla` | What It Means in Backend Code |
| :--- | :--- |
| `Philosophers == 0..2` | Three worker IDs: `0`, `1`, and `2`. |
| `LeftFork(p) == p` / `RightFork(p) == (p + 1) % 3` | Worker `p` needs resource `p` first and resource `(p + 1) % 3` second (wrapping `2 -> 0`). |
| `VARIABLES state, forkHolder` | `state[p]`: `"thinking"`, `"hungry_with_left"`, or `"eating"`; `forkHolder[f]`: owner ID or `-1` when free. |
| `TakeLeft(p)` | Worker `p` grabs its first lock (`forkHolder[p] = -1`) and becomes `"hungry_with_left"`. |
| `TakeRight(p)` | Worker `p` grabs its second lock (`forkHolder[(p + 1) % 3] = -1`) and enters `"eating"`. |
| `PutDownBoth(p)` | Worker `p` finishes work and releases both locks back to `-1`. |
| `NoSharedFork` | Safety invariant (`INVARIANT`): two workers do not hold the same lock simultaneously (this stays `TRUE`!). |

---

## 3. Run It and Read the Deadlock Trace

Notice that **no safety invariant fails** (`NoSharedFork` is `TRUE`), yet the entire service freezes!  
`tlc-rs` checks for deadlocks automatically (`CHECK_DEADLOCK TRUE` by default) and exits with `exit=11` (`WHAT=DEADLOCK_REACHED`):

```sh
tlc-rs --tlcrs-llm -config examples/04-deadlock/DiningPhilosophers.cfg examples/04-deadlock/DiningPhilosophers.tla
```

In `State 4`, `state` equals `<<"hungry_with_left", "hungry_with_left", "hungry_with_left">>` and `forkHolder` equals `<<0, 1, 2>>`.  
Zero actions in `Next` can run from `State 4`, proving a total deadlock.

---

## 4. How to Fix It in Real Code

Sort lock IDs globally before acquiring them (`first = min(acctA, acctB)`, `second = max(acctA, acctB)`).  
When Worker `2` locks resource `0` before resource `2`, the circular wait breaks and `tlc-rs` exits with `0`.
