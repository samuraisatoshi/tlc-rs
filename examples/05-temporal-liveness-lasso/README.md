# Example 05 — The Clumsy Pizza Courier (`UnfairChannel`)

Languages: **EN-US** | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. The Playful Story: `100%` Busy, `0%` Fed (Livelock vs Deadlock)

In **Example 04 (`DiningPhilosophers`)**, everyone froze like statues (`CPU = 0%`).
Now imagine the opposite disaster: **everybody is sprinting around sweating (`CPU = 100%`), zero errors are logged, and you still starve!**

You order a hot pizza (`Send` -> `"in_transit"`).
1. A clumsy courier hops on a scooter, hits a pothole outside the restaurant, and drops your pizza on the street (`DropPacket` -> `"lost"`).
2. The kitchen sees the alert and immediately bakes a replacement pizza (`Retransmit` -> `"in_transit"`).
3. The courier hops back on the scooter, hits the **exact same pothole**, and drops the replacement pizza (`DropPacket` -> `"lost"`)!

Is the restaurant frozen? **No** — ovens are roaring and scooters are moving nonstop (no deadlock!).
Did anyone steal money or corrupt an order? **No** — every safety rule holds!
Yet midnight arrives, `2,000` pizzas lie on the asphalt, and your dinner (`delivered = TRUE`) **never** arrives.
In TLA+, that infinite hamster wheel is called a **Lasso Counterexample** (a straight path leading into a loop that repeats forever).

```mermaid
flowchart LR
    S1["Step 1: ready<br/>delivered = FALSE"] -->|Send| S2["Step 2: in_transit<br/>(LASSO START!)"]
    S2 -->|DropPacket| S3["Step 3: lost"]
    S3 -->|Retransmit| S2
    S2 -. "Deliver (possible, never chosen!)" .-> S4["done<br/>delivered = TRUE"]
```

---

## 2. Where This Burns Cloud Bills in Real Backend Systems

Think of a Kafka consumer or webhook worker with an aggressive retry policy and **no backoff / dead-letter limit**, or two optimistic-lock workers constantly aborting each other's transactions:
- Kubernetes health checks report `200 OK`.
- Grafana shows `50,000` retries/min (`0` crashes, `0` deadlocks).
- Meanwhile, customer webhooks sit stuck in an infinite `in_transit <-> lost` retry storm!

---

## 3. Decoding `UnfairChannel.tla` into Everyday Code

| TLA+ Snippet in `UnfairChannel.tla` | Plain Code Meaning |
|---|---|
| `Spec == Init /\ [][Next]_vars /\ WF_vars(Next)` | Start at `Init`, take `Next` steps, and **don't allow the system to just sit idle forever** (`WF_vars` = Weak Fairness) |
| `EventualDelivery == <>(delivered = TRUE)` | The diamond `<>` means **"Eventually"**: every execution timeline must sooner or later hit `delivered = TRUE` |
| Why `WF_vars(Next)` is not enough | `WF_vars(Next)` only says *"keep taking steps"*. Bouncing `DropPacket <-> Retransmit` **is** taking steps! To force `Deliver` to eventually win when it keeps becoming available, you need **Strong Fairness**: `SF_vars(Deliver)`! |

---

## 4. Why `UnfairChannel.cfg` Looks Different from Safety Configs

```text
SPECIFICATION Spec
PROPERTY EventualDelivery
```

1. **Why `SPECIFICATION Spec` instead of `INIT` / `NEXT`?**: Without fairness (`WF_vars`), TLC would complain *"What if the universe simply stops ticking at Step 1?"* Using `SPECIFICATION Spec` filters out fake "frozen universe" complaints so `tlc-rs` only reports **real action loops** (`DropPacket <-> Retransmit`).
2. **Why `PROPERTY` instead of `INVARIANT`?**: An `INVARIANT` checks **one snapshot** at a time (*"Is `balance >= 0` right now?"*). You cannot tell if a pizza will *eventually* arrive by looking at one photo! `PROPERTY` inspects **entire timelines** for infinite cycles (`exit=13`).
3. **Why `-deadlock -lncheck final` on the CLI?**: Once the pizza is delivered (`chan = "done"`), our toy story ends (`-deadlock` skips adding a dummy self-loop), and `-lncheck final` checks all graph cycles in one fast pass at the end.

---

## 5. Reading the Lasso in `report.tsv`

Look at line `8` of [`report.tsv`](report.tsv):
- **`WHAT`**: `TEMPORAL_VIOLATED` (`exit=13`, `proof=no`).
- **`LASSO_START_STEP 2`**: Tells you and your LLM agent **without guessing** where the infinite loop closes!
  - **Step 1 (`<Init>`)**: `chan="ready"`, `delivered=FALSE`.
  - **Step 2 (`Send`)** *(Lasso Start)*: `chan="in_transit"`.
  - **Step 3 (`DropPacket`)**: `chan="lost"` -> `Retransmit` jumps right back to **Step 2 (`chan="in_transit"`)** forever!
- **How to fix it**: Either bound retries (`retries < 3`, just like a Dead-Letter Queue in production) or add `/\ SF_vars(Deliver)` to `Spec` when modeling a channel that cannot drop 100% of packets forever!
