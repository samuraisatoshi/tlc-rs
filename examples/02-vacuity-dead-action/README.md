# Example 02 — Dead-Action Vacuity Detection (`PaymentEscrow`)

## 1. Engineering Problem

A model can pass with `exit=0` simply because a bug in an `if` condition prevented a risky code path from ever running. In `PaymentEscrow.tla`, `RefundOnExpired` waits for `status = "expired"`, which no transition ever sets.

## 2. `.cfg` Configuration Rationale (`PaymentEscrow.cfg`)

- **`INIT Init` and `NEXT Next`**: Explores the payment lifecycle (`created -> funded -> settled`).
- **`INVARIANT ConservationOfFunds`**: Verifies `buyer + seller + escrow = 100` in every reachable state.
- **No `CONSTANT` needed**: Fixed integer balances (`100` units) suffice because the bug is in state-machine reachability, not arithmetic edge cases.
- **CLI flag `-coverage 1` (Mandatory Here)**: Without `-coverage 1`, TLC reports a silent pass. With `-coverage 1`, `tlc-rs` populates `dead_actions=RefundOnExpired` in `report.tsv` and renders a prominent **Vacuity Warning** in `report.html`.
