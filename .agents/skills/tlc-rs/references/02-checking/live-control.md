# Live Telemetry, Pause, Stop, and Recovery (ASD-STE100)

## Rules

1. Pass `--tlcrs-history` when starting long runs to enable `250 ms` `live.tsv` telemetry.
2. Poll active runs with `tlc-rs --tlcrs-runs query [<run>]` instead of tailing `stdout.txt`.
3. Follow the deterministic `DECISION` field returned in the `HOW` line of `query`.
4. Run `tlc-rs --tlcrs-runs pause [<run>]` to write an atomic checkpoint and halt (`exit=4`).
5. Resume a paused run losslessly with `tlc-rs -recover <checkpoint_dir> -config <Cfg> <Spec>`.

## Decision Table (`query`)

| `DECISION` | Telemetry Condition | Agent Action |
| :--- | :--- | :--- |
| `KEEP` | Healthy novelty and bounded queue | Wait and poll again after `2..5` seconds. |
| `PAUSE` | `ram_eta_s < 45` or memory pressure | Run `tlc-rs --tlcrs-runs pause <run>` immediately. |
| `STOP_OR_PAUSE` | Monotonic queue growth + `< 5%` novelty | Pause to inspect bounds or tighten `CONSTRAINT`. |
| `STOP` | Divergent unbounded state explosion | Run `tlc-rs --tlcrs-runs stop <run>` and Bound `CONSTANTS`. |

## Commands

| Goal | Command |
| :--- | :--- |
| List active and saved runs | `tlc-rs --tlcrs-runs list` |
| Query live `5W2H` + `DECISION` | `tlc-rs --tlcrs-runs query` |
| Snapshot terminal HUD once | `tlc-rs --tlcrs-runs watch --once` |
| Cooperative pause + checkpoint | `tlc-rs --tlcrs-runs pause` |
| Cooperative stop (no checkpoint) | `tlc-rs --tlcrs-runs stop` |
