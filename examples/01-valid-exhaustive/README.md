# Example 01 — Exhaustive Safety Proof (`TwoPhaseCommit`)

## 1. Engineering Problem

Distributed transactions fail if one service commits an order while another aborts it. `TwoPhaseCommit.tla` models a Transaction Manager (`TM`) coordinating Resource Managers (`RM`).

## 2. `.cfg` Configuration Rationale (`TwoPhaseCommit.cfg`)

- **`INIT Init` and `NEXT Next`**: We check safety invariants and deadlock freedom, so temporal fairness is unnecessary.
- **`CONSTANT RM = {r1, r2}`**: Why only `2` services instead of `10`? Any split-brain bug requires at least one service to commit and one to abort. Two services (`29` distinct states) expose every conflict pattern without state explosion.
- **`INVARIANT TypeOK`**: Catches invalid enum strings or malformed sets early, like a runtime type checker.
- **`INVARIANT TCConsistent`**: Asserts that `r1` and `r2` never hold `"committed"` and `"aborted"` at the same time.
- **`Terminated` action + default deadlock check**: Legitimate end states loop in `Terminated`, so any unexpected stall still triggers a deadlock error.
- **CLI flag `-coverage 1`**: Confirms every protocol step fired at least once (`dead_count=0` in `report.tsv`).
