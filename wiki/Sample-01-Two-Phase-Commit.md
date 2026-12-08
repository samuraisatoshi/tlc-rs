# Sample 01 — Two-Phase Commit (`TwoPhaseCommit.tla`)

> **LLM Edition**: Read [`Sample-01-Two-Phase-Commit-LLM`](./Sample-01-Two-Phase-Commit-LLM) · **Back to Index**: [`07-Guided-Samples-For-Developers`](./07-Guided-Samples-For-Developers)

## 1. The Everyday Developer Problem

Imagine a travel checkout API that books both a **Flight Service** and a **Hotel Service**.  
If the Flight commits its database transaction while the Hotel declines the card, the customer pays for a useless flight.  
Two-Phase Commit (`2PC`) solves this split-brain problem by splitting checkout into a **Prepare** vote phase and a **Commit/Abort** decision phase.

---

## 2. Line-by-Line Decomposition (`examples/01-valid-exhaustive/TwoPhaseCommit.tla`)

| Lines in `TwoPhaseCommit.tla` | What It Means in Backend Code |
| :--- | :--- |
| `CONSTANTS RM` | List of participating microservices (`RM = {r1, r2}` in `.cfg`, such as Flight and Hotel). |
| `VARIABLES rmState, tmState, tmPrepared` | `rmState`: map of each service status; `tmState`: coordinator status; `tmPrepared`: set of services that voted YES. |
| `Init` (`rmState = [r \in RM \|-> "working"]`) | Constructor: every service starts `"working"`, coordinator starts `"init"`, and `tmPrepared` is empty `{}`. |
| `RMPrepare(r)` | Service `r` locks seats/rooms locally and updates `rmState[r]` from `"working"` to `"prepared"`. |
| `RMChooseToAbort(r)` | Service `r` hits an error while `"working"` and flips `rmState[r]` to `"aborted"`. |
| `TMRcvPrepared(r)` | Coordinator records service `r` inside `tmPrepared` (`tmPrepared \cup {r}` = `set.add(r)`). |
| `TMCommit` (`tmPrepared = RM`) | Coordinator switches `tmState` to `"committed"` **only when every service in `RM` is inside `tmPrepared`**. |
| `TMAbort` (`\E r \in RM : rmState[r] = "aborted"`) | If any service `r` aborted, coordinator switches `tmState` to `"aborted"`. |
| `RMRcvCommit(r)` / `RMRcvAbort(r)` | Each service copies the coordinator's final `"committed"` or `"aborted"` decision. |
| `Terminated` (`UNCHANGED vars`) | Clean end-of-workflow self-loop once all services finish in `"committed"` or `"aborted"`. |
| `TCConsistent` | Safety assertion: no pair of services `r1, r2` can finish with one `"committed"` and the other `"aborted"`. |

---

## 3. Inside `TwoPhaseCommit.cfg`

| `.cfg` Line | Purpose for Junior Developers |
| :--- | :--- |
| `CONSTANT RM = {r1, r2}` | Creates two distinct service IDs (`r1` = Flight, `r2` = Hotel). |
| `INIT Init` / `NEXT Next` | Tells `tlc-rs` where the state machine starts and which event loop runs. |
| `INVARIANT TypeOK` | Checks data types on every reachable state (like runtime TypeScript type guards). |
| `INVARIANT TCConsistent` | Fails immediately with `exit=12` if split-brain ever occurs in any interleaving. |

---

## 4. Run It and Read the Output

1. Run `tlc-rs` with action coverage enabled from the repository root.
2. Confirm `WHAT=VALID_EXHAUSTIVE`, `exit=0`, `states_distinct=29`, and `dead_count=0`.

```sh
tlc-rs -coverage 1 --tlcrs-llm -config examples/01-valid-exhaustive/TwoPhaseCommit.cfg examples/01-valid-exhaustive/TwoPhaseCommit.tla
```

`tlc-rs` explores all `61` transitions and `29` distinct states in milliseconds and proves zero split-brain paths exist.
