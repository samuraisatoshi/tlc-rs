# Example 06 — The Infinite Bakery Ticket Roll (`UnboundedQueue`)

Languages: **EN-US** | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | [FR](README.fr.md)

---

## 1. The Playful Story: A Ticket Dispenser That Never Runs Out of Paper

Walk into a busy neighborhood bakery. By the door stands a red paper ticket dispenser (`#1`, `#2`, `#3`...).
Every time a customer walks in (`Produce`), the machine prints `nextId` and increments the counter (`nextId' = nextId + 1`).
Even if the baker serves everyone (`Consume`) and the counter line becomes empty (`queue = <<>>`), **the paper counter never resets** — the next customer gets `#4`, `#5`, ..., `#999,999`!

Now ask poor `tlc-rs` to check *"every possible state of this bakery"*:
- Empty line with `nextId = 1`? New state!
- Empty line with `nextId = 2`? New state!
- Empty line with `nextId = 10,000,000`? Still a brand-new state!

Every newcomer writes this bug on their very first TLA+ model. Without safety rails, a traditional model checker quietly eats `64 GiB` of RAM until your laptop freezes!

---

## 2. How `tlc-rs` Protects Engineers and AI Agents in Real Time

Instead of flying blind while a process burns CPU in the background, `tlc-rs` gives both **humans** and **LLMs** a live cockpit (`live.tsv` refreshed every `250 ms` with zero worker locks) plus cooperative brakes:

```mermaid
flowchart LR
    RUN["tlc-rs --tlcrs-history<br/>--tlcrs-max-time 2s"] -->|"every 250 ms"| LIVE["live.tsv<br/>(lock-free telemetry)"]
    LIVE --> AGENT["AI Agent:<br/>tlc-rs --tlcrs-runs query"]
    LIVE --> HUMAN["Engineer:<br/>tlc-rs --tlcrs-runs watch"]
    AGENT -->|"DECISION = KEEP / PAUSE / STOP"| CTRL["pause (saves checkpoint)<br/>or stop (clean exit=4)"]
    HUMAN --> CTRL
```

---

## 3. Decoding `UnboundedQueue.tla` into Everyday Code

| TLA+ Snippet in `UnboundedQueue.tla` | Plain Code Meaning |
|---|---|
| `queue = <<>>` | `queue = []` (an empty array/sequence; `<<1, 2>>` is `[1, 2]`) |
| `Append(queue, nextId)` | `[...queue, nextId]` (pushes a ticket to the back of the line) |
| `Len(queue) > 0` & `Tail(queue)` | `if (queue.length > 0) queue = queue.slice(1)` (pops the front customer) |
| `nextId' = nextId + 1` | **The culprit!** No `nextId <= MAX_ID` guard means infinitely many states |
| `\A i \in 1..Len(queue) : queue[i] < nextId` | TLA+ arrays are `1`-indexed! Every ticket in line has an ID smaller than `nextId` |

---

## 4. Why `UnboundedQueue.cfg` + CLI Flags Work Together

```text
INIT Init
NEXT Next
INVARIANT MonotonicIds
```

- **Why is there no `CONSTRAINT` in `UnboundedQueue.cfg`?**: On purpose! We left `nextId` uncapped so you can see what runaway state growth looks like in [`live-query.tsv`](live-query.tsv), [`live-watch.txt`](live-watch.txt), and [`report.tsv`](report.tsv).
- **How `--tlcrs-max-time 2s` saves your machine**: Stops cleanly after `2` seconds with **`exit=4` (`LIMIT_STOPPED`)** and stamps **`proof=no`** so neither a human nor an LLM mistakes a time-boxed run for an exhaustive proof!
- **How to bound it properly when you want an exhaustive proof (`exit=0`)**: Add `StateConstraint == nextId <= 5 /\ Len(queue) <= 3` to the `.tla` file and `CONSTRAINT StateConstraint` to the `.cfg` file (or pass `-dfid 6` for bounded depth-first search, as `verify-oracle.sh` does!).

---

## 5. Reading the Live Telemetry & Final Report

1. **Mid-flight AI Query ([`live-query.tsv`](live-query.tsv))**:
   - In `7` ASD-STE100 lines, an LLM sees `states_s=273370`, `d_queue_s=+705` (the queue is growing by `+705` states/sec instead of draining to `0`!), `novelty_pct=50`, `b_per_state=105`, and exact `pause` / `stop` commands.
2. **Engineer Terminal HUD ([`live-watch.txt`](live-watch.txt))**:
   - Shows stage, BFS depth `388..389`, worker efficiency `100%`, RAM `3 MiB`, and throughput at a glance.
3. **Final Report ([`report.tsv`](report.tsv))**:
   - `WHAT: LIMIT_STOPPED`, `exit=4`, `proof=no` after exploring `146,790` distinct states in `2.0 s` with `0` invariant violations.
