# Sample 08 — Verifying Our Own Engine (`TlcrsPauseCheckpoint.tla`)

> **LLM Edition**: Read [`Sample-08-Engine-Self-Verification-LLM`](./Sample-08-Engine-Self-Verification-LLM) · **Back to Index**: [`07-Guided-Samples-For-Developers`](./07-Guided-Samples-For-Developers)

## 1. The Everyday Developer Problem

Suppose a multi-threaded background worker is processing a batch of `128` jobs when the user clicks **Pause & Save Checkpoint**:

1. If the worker drops the remaining jobs in its local batch (`restBatch`), resuming from the checkpoint silently loses work!
2. If a watchdog timer hard-kills the process **while** the checkpoint file is writing to disk, the checkpoint corrupts!

Before writing that Rust concurrency logic, we used `tlc-rs` itself to verify our cooperative pause and checkpoint state machine (`TlcrsPauseCheckpoint.tla`).

---

## 2. Line-by-Line Decomposition (`examples/08-tlcrs-self-verification/TlcrsPauseCheckpoint.tla`)

| Lines in `TlcrsPauseCheckpoint.tla` | What It Means in Rust Systems Code |
| :--- | :--- |
| `CONSTANT BuggyProtocol` | Boolean toggle: `FALSE` runs the fixed `tlc-rs` design; `TRUE` activates the naive buggy design. |
| `VARIABLES pc, current, fps, queue, restBatch, ...` | Worker loop program counter (`pc`), global fingerprint set (`fps`), shared `queue`, and unexpanded local batch (`restBatch`). |
| `PopState` -> `PutSuccessorInFps` -> `ResolveSuccessorStep` | Models the exact `3` micro-steps inside a worker thread expanding one state. |
| `RequestPause` / `TripTimeLimit` | External signal arriving asynchronously at **any** micro-step (`pop`, `put_fps`, or `enqueue_succ`). |
| `FlushRestBatch` (`queue' = queue \cup restBatch`) | Worker returns all unexpanded `restBatch` items back to the main queue before entering `"checkpoint"`. |
| `WriteCheckpointOrKill` | Writes the checkpoint cleanly when `stage = "checkpoint"` without allowing watchdog hard-kill (`hardKilled = FALSE`). |

---

## 3. Run Both the Fixed and Buggy Engine Designs

1. Run `TlcrsPauseCheckpoint.cfg` (`BuggyProtocol = FALSE`) to confirm `exit=0` across all `24` reachable interleavings.
2. Run with a buggy override (`BuggyProtocol = TRUE`) to see `tlc-rs` catch lost states or mid-checkpoint hard-kills (`exit=12`).

```sh
tlc-rs -coverage 1 --tlcrs-llm -config examples/08-tlcrs-self-verification/TlcrsPauseCheckpoint.cfg examples/08-tlcrs-self-verification/TlcrsPauseCheckpoint.tla
```

---

## 4. Takeaway for Junior Developers

Whenever you design a multi-step worker loop (Kafka consumers, background jobs, or Kubernetes `SIGTERM` shutdown), sketch its stages in TLA+ first.  
`tlc-rs` will test `SIGTERM` arriving between **every single pair of lines** for you automatically.
