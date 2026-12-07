# Sample 06 — Unbounded Queues and Resource Guardrails (`UnboundedQueue.tla`)

> **LLM Edition**: Read [`Sample-06-Unbounded-Queue-Resource-Limits-LLM`](./Sample-06-Unbounded-Queue-Resource-Limits-LLM) · **Back to Index**: [`07-Guided-Samples-For-Developers`](./07-Guided-Samples-For-Developers)

## 1. The Everyday Developer Problem

What happens if a background producer pushes auto-incrementing job IDs (`1, 2, 3, ...`) into an in-memory queue without a `MAX_QUEUE_SIZE` cap?  
In production, memory grows until the Linux OOM killer terminates your container.  
In a model checker, an unbounded counter creates infinitely many states (`nextId = 1, 2, 3, ...`).  
Unconstrained BFS runs forever unless you bound the model or apply `tlc-rs` resource limits.

---

## 2. Line-by-Line Decomposition (`examples/06-live-query-and-limit/UnboundedQueue.tla`)

| Lines in `UnboundedQueue.tla` | What It Means in Backend Code |
| :--- | :--- |
| `EXTENDS Naturals, Sequences` | Imports integers and list helpers (`<<>>` = `[]`, `Append`, `Len`, `Tail`). |
| `VARIABLES queue, nextId` | `queue`: array of pending job IDs; `nextId`: monotonically increasing integer (`1, 2, 3, ...`). |
| `Produce` | `queue.push(nextId)` and `nextId += 1` **with zero maximum capacity check**. |
| `Consume` | If `queue.length > 0`, pop the oldest item (`Tail(queue)`). |
| `MonotonicIds` | Invariant checking that every item currently inside `queue` is smaller than `nextId`. |

---

## 3. Two Safe Ways to Analyze an Unbounded Model in `tlc-rs`

| Technique | Command Flag | When a Developer Uses It |
| :--- | :--- | :--- |
| **Resource Guardrails** | `--tlcrs-max-time 2s` or `--tlcrs-max-memory 256MiB` | Safely explore an unfamiliar model in CI or an AI agent without risking runaway CPU or RAM (`exit=4`, `WHAT=LIMIT_STOPPED`). |
| **Bounded Depth Search** | `-dfid 6` | Exhaustively check every execution path up to `6` steps deep (`exit=0`, `WHAT=DFID_BOUNDED_VALID`). |

---

## 4. Run Both Modes Locally

1. Run bounded depth-first iterative deepening (`-dfid 6`) to verify all paths up to depth `6`.
2. Run unconstrained BFS with `--tlcrs-max-time 2s` to observe a clean cooperative stop (`exit=4`).

```sh
tlc-rs -dfid 6 --tlcrs-llm -config examples/06-live-query-and-limit/UnboundedQueue.cfg examples/06-live-query-and-limit/UnboundedQueue.tla
tlc-rs --tlcrs-max-time 2s --tlcrs-llm -config examples/06-live-query-and-limit/UnboundedQueue.cfg examples/06-live-query-and-limit/UnboundedQueue.tla
```

To make the queue finite in production and in TLA+, add a backpressure guard (`Len(queue) < MaxCapacity`) and wrap or bound `nextId` via a `CONSTRAINT` in `.cfg`.
