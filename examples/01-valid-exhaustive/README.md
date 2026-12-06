# Example 01 — The Honeymoon Booking Pact (`TwoPhaseCommit`)

Languages: **EN-US** | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. The Everyday Story: Flight + Hotel Without Heartbreak

Imagine planning your honeymoon. You need **both** a non-refundable flight (`r1`) **and** a beachfront hotel room (`r2`).
- If you buy the flight first and the hotel sells out a second later, you are stranded at the airport with nowhere to sleep.
- If you book the hotel first and the flight sells out, you pay for an empty room you cannot reach!

How does a smart travel agent (`TM`, the Transaction Manager) solve this? With a **Two-Phase Commit** handshake:
1. **Phase 1 — "Hold it, don't charge yet!" (`Prepare`)**: The agent calls the airline and the hotel: *"Put a temporary lock on the seat and room, and tell me if you can guarantee it."* Either vendor can still say *"Sorry, full!"* (`RMChooseToAbort`).
2. **Phase 2 — "All in, or call it off!" (`Commit` / `Abort`)**:
   - Only if **100% of vendors** answered `"prepared"` does the agent shout `"committed"`.
   - If **even one** vendor declined, the agent shouts `"aborted"` and everyone releases their hold.

---

## 2. Where This Shows Up in Real Backend Systems

Whenever you split a monolith into microservices — say **Order Service**, **Inventory Service**, and **Wallet Service** — an HTTP timeout halfway through checkout can charge the customer's wallet while cancelling the inventory reservation ("split-brain"). `TwoPhaseCommit.tla` proves that this coordinator handshake **never** leaves one service `"committed"` while another ends up `"aborted"`.

```mermaid
sequenceDiagram
    participant R1 as Airline (r1)
    participant TM as Travel Agent (TM)
    participant R2 as Hotel (r2)
    R1->>TM: RMPrepare(r1) ("Seat held!")
    R2->>TM: RMPrepare(r2) ("Room held!")
    Note over TM: tmPrepared == {r1, r2} (Everyone said YES!)
    TM->>R1: TMCommit -> RMRcvCommit(r1)
    TM->>R2: TMCommit -> RMRcvCommit(r2)
```

---

## 3. Decoding `TwoPhaseCommit.tla` into Everyday Code

| TLA+ Snippet in `TwoPhaseCommit.tla` | Plain Code Meaning |
|---|---|
| `rmState = [r \in RM \|-> "working"]` | `rmState = { r1: "working", r2: "working" }` |
| `tmPrepared' = tmPrepared \cup {r}` | `tmPrepared.add(r)` (adds vendor `r` to the set of "YES" votes) |
| `tmPrepared = RM` (inside `TMCommit`) | `tmPrepared.size === RM.size` (the gatekeeper: nobody commits until **all** voted yes!) |
| `\E r \in RM : rmState[r] = "aborted"` | `RM.some(r => rmState[r] === "aborted")` (a single veto cancels the whole trip) |
| `~(rmState[r1] = "committed" /\ rmState[r2] = "aborted")` | `! (rmState[r1] === "committed" && rmState[r2] === "aborted")` |

---

## 4. Why `TwoPhaseCommit.cfg` Is Written This Way

```text
INIT Init
NEXT Next
CONSTANT RM = {r1, r2}
INVARIANT TypeOK
INVARIANT TCConsistent
```

- **Why `CONSTANT RM = {r1, r2}` (only `2` vendors instead of `50`)?**: A split-brain disaster needs one service to commit while another aborts. Two services are enough to test every possible disagreement (`r1` says yes while `r2` says no, `r2` says yes while `r1` says no, both say yes, both say no) in just **`29` distinct states** (`6` ms)!
- **Why `INVARIANT TypeOK`?**: TLA+ is dynamically typed. `TypeOK` acts like TypeScript interfaces at runtime so a typo like `"commited"` (missing a `t`) fails loudly instead of silently breaking rules.
- **Why `Terminated` inside `Next`?**: Once both vendors finish (`"committed"` or `"aborted"`), the trip is booked! Without `Terminated` (`UNCHANGED vars`), `tlc-rs` would think the system froze at the finish line and raise a false deadlock.
- **Why pass `-coverage 1` on the CLI?**: Proves that commit paths **and** abort paths actually ran (`dead_count=0`).

---

## 5. Reading the Verdict (`report.tsv` & `report.html`)

- **`WHAT`**: `VALID_EXHAUSTIVE` (`exit=0`, `proof=yes`) — `tlc-rs` explored all `61` transitions and `29` reachable states up to `depth=8`.
- **`HOW_MUCH`**: `dead_count=0` — every single action (`RMPrepare`, `RMChooseToAbort`, `TMCommit`, `TMAbort`, `RMRcvCommit`, `RMRcvAbort`, `Terminated`) fired at least once. No blind spots!
