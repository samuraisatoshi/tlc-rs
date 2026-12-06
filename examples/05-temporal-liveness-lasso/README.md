# Example 05 — Temporal Liveness and Lasso Loop (`UnfairChannel`)

## 1. Engineering Problem

A message queue retries lost packets (`DropPacket` -> `Retransmit`). Safety never breaks, and the system never deadlocks because `Retransmit` stays enabled, yet the message may loop forever without reaching `Deliver`.

## 2. `.cfg` Configuration Rationale (`UnfairChannel.cfg`)

- **`SPECIFICATION Spec` (Instead of `INIT`/`NEXT`)**: Temporal checks require `WF_vars(Next)` inside `Spec` so the checker ignores trivial idle stuttering and tests real execution loops.
- **`PROPERTY EventualDelivery` (`<>(delivered = TRUE)`)**: Asserts that every execution path eventually delivers the packet. Because `Spec` lacks strong fairness `SF_vars(Deliver)`, `DropPacket` and `Retransmit` can alternate forever (`exit=13`).
- **CLI flags `-deadlock -lncheck final`**: `-deadlock` skips deadlock checks after terminal delivery (`chan = "done"`), and `-lncheck final` runs the strongly connected component (`SCC`) cycle check once BFS completes.
- **Reading `report.tsv`**: `LASSO_START_STEP	2` marks where the infinite `in_transit <-> lost` loop closes back onto Step `2`.
