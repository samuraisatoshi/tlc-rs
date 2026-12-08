# Sample 05 — Infinite Retry Storm and Livelock (`UnfairChannel.tla`)

> **LLM Edition**: Read [`Sample-05-Unfair-Channel-Livelock-LLM`](./Sample-05-Unfair-Channel-Livelock-LLM) · **Back to Index**: [`07-Guided-Samples-For-Developers`](./07-Guided-Samples-For-Developers)

## 1. The Everyday Developer Problem

A deadlock freezes your server at `0%` CPU, whereas a **livelock** (retry storm) burns `100%` CPU while accomplishing zero work.  
Imagine a webhook sender that transmits a packet, hits a flaky proxy that drops the packet, and retries forever in a loop:

`in_transit -> lost -> in_transit -> lost -> ...`

No safety assertion crashes, and the server does not deadlock because `DropPacket` and `Retransmit` stay active forever.  
`UnfairChannel.tla` shows how a **temporal liveness property** (`PROPERTY EventualDelivery`) catches infinite loops (`exit=13`).

---

## 2. Line-by-Line Decomposition (`examples/05-temporal-liveness-lasso/UnfairChannel.tla`)

| Lines in `UnfairChannel.tla` | What It Means in Backend Code |
| :--- | :--- |
| `VARIABLES chan, delivered` | `chan`: `"ready"`, `"in_transit"`, `"lost"`, or `"done"`; `delivered`: boolean completion flag. |
| `Send` | Moves `chan` from `"ready"` to `"in_transit"`. |
| `DropPacket` | Proxy drops packet: `chan` moves from `"in_transit"` to `"lost"`. |
| `Retransmit` | Retry worker resends packet: `chan` moves from `"lost"` back to `"in_transit"`. |
| `Deliver` | Happy path: `chan` moves from `"in_transit"` to `"done"` and sets `delivered' = TRUE`. |
| `Spec == Init /\ [][Next]_vars /\ WF_vars(Next)` | Weak fairness on `Next`: requires the system to keep taking steps instead of idling voluntarily. |
| `EventualDelivery == <>(delivered = TRUE)` | SLA guarantee (`<>` means "eventually"): every execution path must eventually reach `delivered = TRUE`. |

---

## 3. Run It and Read the "Lasso" Counterexample

1. Run `UnfairChannel.tla` (note that `.cfg` uses `SPECIFICATION Spec` and `PROPERTY EventualDelivery`).
2. Inspect the cyclic counterexample (`WHAT=TEMPORAL_VIOLATED`, `exit=13`).

```sh
tlc-rs --tlcrs-llm -config examples/05-temporal-liveness-lasso/UnfairChannel.cfg examples/05-temporal-liveness-lasso/UnfairChannel.tla
```

`tlc-rs` prints a **lasso trace** (`State 1: ready -> State 2: in_transit -> State 3: lost -> Back to state 2`), proving the retry loop can spin forever without delivering.

---

## 4. How to Fix It in Real Code

Bound retries (`retries < MaxRetries`) and route exhausted messages to a Dead-Letter Queue.  
Alternatively, specify strong fairness (`SF_vars(Deliver)`) when modeling a network that delivers under repeated retries.
