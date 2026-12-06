# Example 06 — Unbounded State Space, Live Query, and Limits (`UnboundedQueue`)

## 1. Engineering Problem

If a developer forgets to cap a counter (`nextId' = nextId + 1`) or queue length in a specification, the state space is infinite. Without execution limits and live telemetry, the checker runs until host RAM is exhausted.

## 2. `.cfg` and CLI Configuration Rationale (`UnboundedQueue.cfg`)

- **Intentionally Missing `CONSTRAINT`**: Demonstrates what happens when `nextId` grows without an upper bound.
- **`--tlcrs-history` + `--tlcrs-max-time 2s`**: Bounds wall-clock execution (`exit=4`, `LIMIT_STOPPED`, `proof=no`) and activates `incoming/<run>/live.tsv` every `250 ms`.
- **Live Decision Outputs**:
  - `live-query.tsv`: Captured mid-run via `tlc-rs --tlcrs-runs query`, giving an LLM `states_s`, `d_queue_s`, `novelty_pct`, and `DECISION`.
  - `live-watch.txt`: Captured via `tlc-rs --tlcrs-runs watch --once` for human engineers.
