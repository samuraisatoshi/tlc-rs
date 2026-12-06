# Example 03 — Invariant Violation (`BrokenMutex`)

## 1. Engineering Problem

Two threads check a boolean flag (`ObserveFree`) in one step and set `lockFree = FALSE` (`EnterCS`) in a later step without atomic compare-and-swap (`CAS`). Both threads enter the critical section together.

## 2. `.cfg` Configuration Rationale (`BrokenMutex.cfg`)

- **`INIT Init` and `NEXT Next`**: Explores all thread interleavings between `ObserveFree`, `EnterCS`, and `ExitCS`.
- **`CONSTANT Proc = {p1, p2}`**: Two concurrent threads are the minimum needed to collide inside a critical section. Adding `p3` multiplies states without changing the root cause.
- **`INVARIANT MutualExclusion`**: Fails immediately (`exit=12`) when `p1` and `p2` both reach `"cs"`.
- **Reading `report.tsv`**: `STEP_DELTA` strips unchanged fields so you see only `pc` and `lockFree` changing across `5` steps.
