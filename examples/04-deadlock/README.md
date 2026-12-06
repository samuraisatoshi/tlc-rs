# Example 04 — Circular-Wait Deadlock (`DiningPhilosophers`)

## 1. Engineering Problem

Three workers acquire two shared locks in a cycle (`0 -> 1`, `1 -> 2`, `2 -> 0`). When every worker grabs its first lock before any worker grabs its second lock, the entire system freezes.

## 2. `.cfg` Configuration Rationale (`DiningPhilosophers.cfg`)

- **`INIT Init` and `NEXT Next`**: Uses `3` workers (`0..2`) because `3` is the smallest ring where left and right resources are distinct.
- **`INVARIANT NoSharedFork`**: Holds in every state (`exit` is not `12`), proving safety alone does not guarantee progress!
- **Default Deadlock Check Enabled (No `-deadlock` flag)**: Do not pass `-deadlock` here. Keeping TLC's default deadlock check active catches the frozen ring in `4` steps (`exit=11`, `DEADLOCK_REACHED`).
