# Sample 02 — Dead Code and False Green (`PaymentEscrow.tla`)

> **LLM Edition**: Read [`Sample-02-Payment-Escrow-Dead-Code-LLM`](./Sample-02-Payment-Escrow-Dead-Code-LLM) · **Back to Index**: [`07-Guided-Samples-For-Developers`](./07-Guided-Samples-For-Developers)

## 1. The Everyday Developer Problem

Every developer has seen a unit test suite pass `100%` green only because an `if` condition had a typo and skipped the buggy function.  
In formal verification, this "false green" bug is called **vacuity** (dead actions).  
In `PaymentEscrow.tla`, a marketplace escrow service defines a `RefundOnExpired` handler, yet forgot to write the timeout action that sets `status = "expired"`.

---

## 2. Line-by-Line Decomposition (`examples/02-vacuity-dead-action/PaymentEscrow.tla`)

| Lines in `PaymentEscrow.tla` | What It Means in Backend Code |
| :--- | :--- |
| `VARIABLES status, buyer, seller, escrow` | Order row columns: workflow `status` plus three integer wallet balances (`buyer = 100`, `seller = 0`, `escrow = 0`). |
| `FundEscrow` | Moves `100` from `buyer` into `escrow` and updates `status` from `"created"` to `"funded"`. |
| `ReleaseEscrow` | Moves `escrow` into `seller`, zeroes `escrow`, and updates `status` from `"funded"` to `"settled"`. |
| `RefundOnExpired` (`status = "expired"`) | **The hidden bug**: waits for `status = "expired"`, which no action in `PaymentEscrow.tla` ever assigns. |
| `Completed` (`status \in {"settled", "refunded"}`) | End-of-order self-loop so finished orders do not trigger deadlock alerts. |
| `ConservationOfFunds` (`buyer + seller + escrow = 100`) | Accounting assertion: money is neither created nor destroyed in any reachable state. |

---

## 3. Why `-coverage 1` Catches What `exit=0` Alone Misses

Without `-coverage 1`, `ConservationOfFunds` passes with `exit=0` across `3` states (`created -> funded -> settled`).  
A developer might ship broken refund math inside `RefundOnExpired` believing `tlc-rs` verified it!  
Passing `-coverage 1` makes `tlc-rs` count how many times every action fired and report `RefundOnExpired: 0` (`dead_count=1`).

---

## 4. Run It and Fix It

1. Run `PaymentEscrow.tla` with `-coverage 1` and `--tlcrs-llm` to inspect dead actions.
2. Observe `exit=0` together with `dead_count=1` (`RefundOnExpired`).
3. Add an `ExpireEscrow` action (`status = "funded" /\ status' = "expired" /\ UNCHANGED <<buyer, seller, escrow>>`) to make `dead_count=0`.

```sh
tlc-rs -coverage 1 --tlcrs-llm -config examples/02-vacuity-dead-action/PaymentEscrow.cfg examples/02-vacuity-dead-action/PaymentEscrow.tla
```
