# Counterexample JSON to Regression Test (ASD-STE100)

## Schema (`tlcrs.trace.v1`)

Generate structured counterexamples with `tlc-rs --tlcrs-trace-json=trace.json <Spec>.tla`:

| JSON Field | Type | Mapping to Production Test |
| :--- | :--- | :--- |
| `verdict` / `exit` | `string` / `int` | Test failure category (`11` deadlock, `12` invariant, `13` liveness). |
| `violated_property` | `string \| null` | Assertion name in the generated unit or integration test. |
| `steps[0].changes` | `object` | Initial fixture setup (`Arrange` state). |
| `steps[i].action` | `string` (`i >= 1`) | Function, method, or RPC call to invoke at step `i` (`Act`). |
| `steps[i].before` | `object` | Pre-transition guard values before step `i` executes. |
| `steps[i].changes` | `object` | Post-transition state deltas produced by step `i`. |
| `lasso_start_step` | `int \| null` | Cycle start index for starvation or liveness regression tests. |

## Synthesis Procedure

1. Delegate test generation to a subagent when the target codebase has many files.
2. Read `trace.json` and verify `proof == false` and `total_steps > 0`.
3. Map `steps[0].changes` to the test initial state constructor.
4. Translate each `steps[i]` (`i >= 1`) into the corresponding domain call in production code.
5. Assert the negation of the bug (`violated_property` holds) so the test fails before the fix and passes after.
6. Re-run both the production test suite and `tlc-rs` (`exit=0`, `proof=yes`) after applying the fix.
