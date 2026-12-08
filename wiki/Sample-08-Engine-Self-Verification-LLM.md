# Sample 08 — Engine Self-Verification (`Sample-08-Engine-Self-Verification-LLM`)

> **Human Edition**: [`Sample-08-Engine-Self-Verification`](./Sample-08-Engine-Self-Verification) · **Router**: [`07-Guided-Samples-For-Developers-LLM`](./07-Guided-Samples-For-Developers-LLM)

## 1. `5W2H` Context Header

```text
WHO=llm-agent
WHAT=SAMPLE_08_ENGINE_SELF_VERIFICATION_DOGFOODING
WHEN=verifying-graceful-shutdown-worker-pause-or-checkpoint-protocols
WHERE=examples/08-tlcrs-self-verification
WHY=prove-zero-lost-frontier-states-and-zero-corrupt-checkpoints-on-pause
HOW=tlc-rs -coverage 1 --tlcrs-llm -config TlcrsPauseCheckpoint.cfg TlcrsPauseCheckpoint.tla
HOW_MUCH=exit=0,generated=37,distinct=24,dead_count=0
```

## 2. Sub-Specifications in `examples/08-tlcrs-self-verification/`

| Spec File | Subsystem Verified | Verified Count (`gen / dist`) |
| :--- | :--- | :---: |
| `TlcrsPauseCheckpoint.tla` | Cooperative worker pause, `restBatch` requeue, and watchdog disarming during checkpoint | `37 / 24` (`exit=0`) |
| `TlcrsVerdictGate.tla` | Deterministic `5W2H` verdict classification (`proof=yes` iff exhaustive, `queue=0`, `dead_count=0`) | `20 / 15` (`exit=0`) |
| `TlcrsAddonIsolation.tla` | Classic CLI sovereignty (`0%` interference from `--tlcrs-mcp` and optional harness plugins) | `4,608 / 3,072` (`exit=0`) |

## 3. Agent Rules

1. Model asynchronous interrupt signals (`SIGTERM`, `pause`, `timeout`) as independent `Next` disjuncts enabled at every micro-step `pc`.
2. Verify both `BuggyProtocol = TRUE` (`exit=12`) and `BuggyProtocol = FALSE` (`exit=0`, `dead_count=0`).
