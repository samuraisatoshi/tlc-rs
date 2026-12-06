# Statechart Diagrams & Pre-Swarm Gate (ASD-STE100)

## Rules

1. Model concurrent state machines in PlusCal or TLA+ before launching parallel code subagents.
2. Require `WHAT=VALID_EXHAUSTIVE`, `exit=0`, `proof=yes`, `queue=0`, and `dead_count=0` before parallel coding.
3. Render Mermaid `stateDiagram-v2` natively with `tlc-rs --tlcrs-mermaid=trace.mmd <Spec>.tla` or read `"mermaid"` from MCP `tlcrs_check_run`.
4. Use `tlc-rs-mermaid` (`addons/statechart/trace-to-mermaid.py`) when converting full `-dump dot states.dot` graphs.
5. Include the Mermaid statechart in architecture reviews so engineers inspect transitions visually.
6. Do not rely on Java, `mise`, or `tla2tools.jar` when generating statecharts.

## Commands

| Goal | Command |
| :--- | :--- |
| Render native Mermaid statechart (`0` Python) | `tlc-rs --tlcrs-mermaid=trace.mmd <Spec>.tla` |
| Receive Mermaid via MCP (`0` disk writes) | Call `tlcrs_check_run` and read the `"mermaid"` JSON field |
| Export full reachable state graph | `tlc-rs -dump dot states.dot -config <Spec>.cfg <Spec>.tla` |
| Convert DOT graph to Mermaid | `tlc-rs-mermaid states.dot > states.mmd` |

## Mermaid Output Semantics

| Pattern | Visual Meaning |
| :--- | :--- |
| `[*] --> S1 : <Init>` | Initial state assignment from `steps[0].changes`. |
| `S1 --> S2 : Action` | Deterministic state delta from `steps[i].action`. |
| `Sk --> S_lasso : Back to step j` | Temporal liveness starvation cycle (`exit=13`). |
