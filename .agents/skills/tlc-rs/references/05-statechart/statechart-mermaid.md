# Statechart Diagrams & Pre-Swarm Gate (ASD-STE100)

## Rules

1. Model concurrent state machines in PlusCal or TLA+ before launching parallel code subagents.
2. Require `WHAT=VALID_EXHAUSTIVE`, `exit=0`, `proof=yes`, `queue=0`, and `dead_count=0` before parallel coding.
3. Generate `trace.json` (`--tlcrs-trace-json=trace.json`) or DOT graphs (`-dump dot states.dot`) from `tlc-rs`.
4. Render Mermaid `stateDiagram-v2` charts with `python3 addons/statechart/trace-to-mermaid.py trace.json`.
5. Include the Mermaid statechart in architecture reviews so engineers inspect transitions visually.
6. Do not rely on Java, `mise`, or `tla2tools.jar` when generating statecharts.

## Commands

| Goal | Command |
| :--- | :--- |
| Render counterexample statechart | `python3 addons/statechart/trace-to-mermaid.py trace.json` |
| Export full reachable state graph | `tlc-rs -dump dot states.dot -config <Spec>.cfg <Spec>.tla` |
| Convert DOT graph to Mermaid | `python3 addons/statechart/trace-to-mermaid.py states.dot` |

## Mermaid Output Semantics

| Pattern | Visual Meaning |
| :--- | :--- |
| `[*] --> S1 : <Init>` | Initial state assignment from `steps[0].changes`. |
| `S1 --> S2 : Action` | Deterministic state delta from `steps[i].action`. |
| `Sk --> S_lasso : Back-edge (LASSO)` | Temporal liveness starvation cycle (`exit=13`). |
