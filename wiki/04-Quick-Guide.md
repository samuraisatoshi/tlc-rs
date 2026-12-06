# Chapter 4 — Quick Guide (`5 Minutes`)

> **LLM Edition**: Read [`04-Quick-Guide-LLM`](./04-Quick-Guide-LLM) for the deterministic `5W2H` verification loop and validity proof gates.

Verify your first TLA+ or PlusCal specification end-to-end in six short steps.

---

## 1. Create a Minimal Specification (`Counter.tla` and `Counter.cfg`)

1. Save `Counter.tla` in an empty working directory:
   ```tla
   ---- MODULE Counter ----
   EXTENDS Naturals
   VARIABLE x
   Init == x = 0
   Next == x < 3 /\ x' = x + 1
   Inv  == x <= 3
   ====
   ```
2. Save `Counter.cfg` next to `Counter.tla`:
   ```cfg
   INIT Init
   NEXT Next
   INVARIANT Inv
   ```

---

## 2. Step-by-Step Verification Workflow

1. **Check syntax, semantics, and `.cfg` bindings in milliseconds (`SANY` preflight)**:
   ```sh
   tlc-rs --tlcrs-sany Counter.tla
   ```
2. **Translate PlusCal algorithms in-place (when your `.tla` contains `(* --algorithm ... *)`)**:
   ```sh
   tlc-rs --tlcrs-pcal SpecWithPlusCal.tla
   ```
3. **Run classic exhaustive model checking (`100%` Java `tla2tools.jar` output parity)**:
   ```sh
   tlc-rs -deadlock -workers auto Counter.tla
   ```
   > Note: State `x = 3` in `Counter.tla` has no outgoing transition. Omit `-deadlock` to observe deadlock detection (exit `11`), or pass `-deadlock` to disable deadlock checking (exit `0`).
4. **Emit deterministic `ASD-STE100 5W2H` telemetry and `tlcrs.trace.v1` JSON**:
   ```sh
   tlc-rs --tlcrs-llm --tlcrs-trace-json=trace.json Counter.tla
   ```
5. **Render a Mermaid `stateDiagram-v2` natively in Rust (`0` Python required)**:
   ```sh
   tlc-rs --tlcrs-mermaid=counter-trace.mmd Counter.tla
   ```
6. **Inspect sealed exit-code documentation or run Developer Coach explanations**:
   ```sh
   tlc-rs --help-llm exit-codes
   tlc-rs --tlcrs-explain=human Counter.tla
   ```

---

## 3. MCP Tool Reference (`For AI Harnesses`)

When an AI harness connects to `tlc-rs --tlcrs-mcp`, five structured tools become available:

| MCP Tool | Purpose | Available in `readonly` Mode |
| :--- | :--- | :---: |
| `tlcrs_sany_check` | Parse and type-check module imports and `.cfg` bindings via SANY. | Yes |
| `tlcrs_pcal_translate` | Translate PlusCal to TLA+ or check CRC-32 drift (`check_only: true` in `readonly`). | Yes (`check_only`) |
| `tlcrs_check_run` | Run bounded model checking returning `5W2H`, `tlcrs.trace.v1`, and native `mermaid` `stateDiagram-v2`. | Yes |
| `tlcrs_runs_query` | Query `250 ms` live worker telemetry and `DECISION` (`KEEP\|PAUSE\|STOP`) for async runs. | `full` only |
| `tlcrs_runs_control` | Send cooperative `pause` (atomic checkpoint), `stop`, or `list` commands to active runs. | `full` only |

---

## 4. Essential Exit Codes

| Exit Code | Meaning | Immediate Action |
| :---: | :--- | :--- |
| **`0`** | Model check completed with zero errors | Inspect `queue=0` and `dead_count=0` before claiming exhaustive validity. |
| **`2`** | CLI flag or configuration error | Check `tlc-rs -help` and `.cfg` syntax. |
| **`11`** | Deadlock reached | Inspect the final trace state or add explicit stuttering (`UNCHANGED vars`) if terminal states are intentional. |
| **`12`** | Safety invariant or action property violated | Read the minimal counterexample trace (`State 1 .. State k`) or render `tlc-rs-mermaid`. |
| **`13`** | Temporal liveness property violated (lasso) | Inspect the stem and `Back to state k` cycle in `trace.json`. |
| **`150`** | TLA+ specification syntax or semantic error | Fix the reported `line:col` syntax or operator arity error first. |
| **`151`** | `.cfg` configuration parse or binding error | Check `SPECIFICATION`, `INIT`, `NEXT`, `INVARIANT`, and `CONSTANT` bindings. |
