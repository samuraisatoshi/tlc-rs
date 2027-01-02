# Wave 5.2 Trace Conformance and MBT Checker

## 1. CLI Commands

1. Run `tlc-rs --tlcrs-trace-validate <trace> <Spec>.tla` to replay native `tlcrs.trace.v1` traces directly.
2. Add `--tlcrs-trace-map <map.json>` to map external JSONL fields and actions.
3. Run `tlc-rs --tlcrs-trace-map-init <map.json> <Spec>.tla` to emit a starter map file.
4. Pass `-` to `--tlcrs-trace-map-init` to write the map to stdout.

## 2. Exit Codes and Verdicts

| Exit | Verdict | Meaning |
| :---: | :--- | :--- |
| `0` | `TRACE_VALID_PREFIX` | Valid safety prefix (`proof=no`) |
| `2` | `TRACE_UNSOUND_PROJECTION` | `dropped_fields` omits an invariant variable |
| `2` | `TRACE_TEMPORAL_UNSUPPORTED` | Spec uses temporal or liveness properties |
| `5` | `TRACE_VACUOUS_COVERAGE` | Trace has fewer than `2` records |
| `7` | `TRACE_INCONCLUSIVE_BOUNDED` | Frontier or expansion cap truncated search |
| `15` | `TRACE_INVALID` | Step diverges or violates an invariant |
| `16` | `TRACE_REORDERED_LOG` | Sequence numbers decreased |

## 3. Bounds and Safety Rules

1. Keep `proof=no` for every trace conformance verdict.
2. Respect hard caps: `10000` frontier, `<= 4` silent depth, `4096` expansions/step, `100000` total.
3. Reject invalid UTF-8, duplicate JSON keys, and out-of-range numbers fail-closed.
4. Inspect `ONTOLOGY_DOMAIN_DRIFT` when `map.json` omits or splits `@domain` concepts.

## 4. Persistent MCP Batch Mode

1. Call `tlcrs_trace_validate` for a single confined file or inline JSONL payload.
2. Call `tlcrs_trace_validate_batch` for `1..=256` traces against one loaded spec.
3. Confine every file path inside `--tlcrs-mcp-root` via `policy.rs`.
