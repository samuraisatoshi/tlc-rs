# Statechart Diagrams & Pre-Swarm Gate (ASD-STE100)

## Rules

1. Model concurrent state machines in PlusCal or TLA+ before launching parallel code subagents.
2. Inspect `INDEPENDENT_PAIRS` from `tlc-rs --tlcrs-sany --tlcrs-llm <Spec>.tla` to identify commutative disjoint actions.
3. Require `WHAT=VALID_EXHAUSTIVE`, `exit=0`, `proof=yes`, `queue=0`, and `dead_count=0` before parallel coding.
4. Render counterexample statecharts natively with `tlc-rs --tlcrs-mermaid=trace.mmd <Spec>.tla` or MCP `tlcrs_check_run`.
5. Export the full reachable BFS statechart natively with `tlc-rs --tlcrs-dump-mermaid=graph.mmd <Spec>.tla` (`0` Python).
6. Cap large BFS Mermaid diagrams safely with `--tlcrs-dump-mermaid-max=<N>` (default `200` states).
7. Include the Mermaid statechart in architecture reviews so engineers inspect transitions visually.
8. Do not rely on Java, Graphviz, or `tla2tools.jar` when generating statecharts.

## Commands

| Goal | Command |
| :--- | :--- |
| Check static action commutativity (`< 2 ms`) | `tlc-rs --tlcrs-sany --tlcrs-llm <Spec>.tla` |
| Render trace Mermaid statechart (`0` Python) | `tlc-rs --tlcrs-mermaid=trace.mmd <Spec>.tla` |
| Export full reachable BFS state graph (`0` Python) | `tlc-rs --tlcrs-dump-mermaid=graph.mmd <Spec>.tla` |
| Cap full-graph Mermaid nodes at `50` states | `tlc-rs --tlcrs-dump-mermaid=graph.mmd --tlcrs-dump-mermaid-max=50 <Spec>.tla` |
| Receive trace Mermaid via MCP (`0` disk writes) | Call `tlcrs_check_run` and read the `"mermaid"` JSON field |
| Export classic Graphviz DOT state graph | `tlc-rs -dump dot states.dot -config <Spec>.cfg <Spec>.tla` |

## Mermaid & Dependency Output Semantics

| Pattern | Meaning |
| :--- | :--- |
| `ACTION_READS` / `ACTION_WRITES` | Unprimed read variables and primed write variables per action (`UNCHANGED` excluded). |
| `INDEPENDENT_PAIRS` (`ActA:ActB`) | Action pairs with disjoint write/read-write sets safe for parallel subagents. |
| `[*] --> S1` | Initial reachable BFS state or initial trace step. |
| `Si --> Sj : Action` | Deduplicated reachable transition or trace delta labeled with `Action`. |
| `Sk --> S_lasso : Back to step j` | Temporal liveness starvation cycle (`exit=13`). |
| `note right of SN : Truncated at N of D states...` | Full BFS completed (`D` states), diagram capped at `N` nodes. |
