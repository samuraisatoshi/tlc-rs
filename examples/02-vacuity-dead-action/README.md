# Example 02 — The Unplugged Fire Alarm (`PaymentEscrow`)

Languages: **EN-US** | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. The Everyday Story: A `100%` Green Test That Tested Nothing

Picture a safety inspector testing a hotel's emergency fire sprinklers.
The inspector walks into the lobby, stares at the ceiling for five minutes, sees zero water leaks, stamps **"PASSED — `0` ERRORS"**, and goes home.
What nobody noticed: **the wire behind the red "PULL IN CASE OF FIRE" glass box was never connected!**

In formal verification (and in unit testing!), engineers call this trap **vacuity**: a rule passes `100%` only because a bug prevented the risky code path from ever executing!

---

## 2. Where This Bites You in Real Backend Systems

Look at `PaymentEscrow.tla` — a marketplace checkout holding `$100` in escrow between a `buyer` and a `seller`:
1. Buyer deposits `$100` into escrow (`status`: `"created"` -> `"funded"`).
2. Happy path: Seller ships the package and receives `$100` (`status`: `"funded"` -> `"settled"`).
3. Refund path (`RefundOnExpired`): If the seller ghosts the buyer and `status = "expired"`, refund the `$100` back to the buyer!

**Spot the sneaky bug**: Look through the entire `.tla` file. **Nobody ever wrote the timeout action that changes `status` from `"funded"` to `"expired"`!**

```mermaid
flowchart LR
    C["created<br/>buyer=100, escrow=0"] -->|FundEscrow| F["funded<br/>buyer=0, escrow=100"]
    F -->|ReleaseEscrow| S["settled<br/>seller=100, escrow=0"]
    E["expired<br/>(UNREACHABLE ISLAND!)"] -.->|"RefundOnExpired (0 runs!)"| R["refunded"]
```

If you had written a double-refund bug inside `RefundOnExpired` (`buyer' = buyer + 99999`), `ConservationOfFunds` would **still pass with `exit=0`** because `RefundOnExpired` never runs!

---

## 3. Decoding `PaymentEscrow.tla` into Everyday Code

| TLA+ Snippet in `PaymentEscrow.tla` | Plain Code Meaning |
|---|---|
| `buyer' = buyer - 100 /\ escrow' = escrow + 100` | Atomic ledger debit + credit in the same DB transaction |
| `UNCHANGED seller` | `next.seller = seller` (seller's balance does not move yet) |
| `status = "expired"` (line `30`) | `if (status === "expired")` — a guard condition waiting for a state that never exists! |
| `ConservationOfFunds == buyer + seller + escrow = 100` | Accounting assertion: money is never created out of thin air or lost |

---

## 4. Why `PaymentEscrow.cfg` + `-coverage 1` Matter Together

```text
INIT Init
NEXT Next
INVARIANT ConservationOfFunds
```

- **Why no `CONSTANT` in `.cfg`?**: A fixed `$100` balance is enough here because we are hunting a **state-reachability bug**, not a rounding bug.
- **Why `-coverage 1` on the CLI is your lifesaver**:
  - Without `-coverage 1`, both Java TLC and `tlc-rs` say *"Model checking completed. No error has been found."*
  - With `-coverage 1`, `tlc-rs` counts how many states each action produced, spots `0` on `RefundOnExpired`, and shouts a warning right inside the `5W2H` summary and HTML report!

---

## 5. Reading the Verdict (`report.tsv` & `report.html`)

Look at lines `2`, `5`, `6`, and `7` of `report.tsv`:
- **`WHAT`**: `VALID_EXHAUSTIVE` (`exit=0`, `proof=yes`) — none of the `3` reachable states lost money.
- **`WHY`**: `Configured properties hold. Warning: 1 action(s) generated 0 states (RefundOnExpired).`
- **`WHO`**: `dead_actions=RefundOnExpired` (`dead_count=1`).
- **How to fix it**: Add an `ExpireOrder` action (`status = "funded" /\ status' = "expired" /\ UNCHANGED <<buyer, seller, escrow>>`) so the timeout branch is actually reachable and tested!
