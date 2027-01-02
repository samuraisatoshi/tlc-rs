# Wave 5.1 Blueprint, Witness, and Refinement Guide (ASD-STE100)

## 1. Native Line Directives (`\* @...`)

Put directives in single-line `\* @...` comments before `====`.
`tlc-rs` ignores directives in `(* ... *)` blocks, strings, and under `--tlcrs-ext=off`.

| Directive | Purpose |
| :--- | :--- |
| `\* @role history <var>` | Checks the Lamport History Theorem fail-closed. |
| `\* @domain <Target> <Concept>` | Tags domain terms for glossary and drift checks. |
| `\* @seam fault\|command <Action>` | Marks action role in blueprint summaries. |
| `\* @mitigates <Property> <Hazard>` | Links invariants or properties to hazards. |

History variables must satisfy all four rules:

1. Declare `<var>` in `VARIABLES`.
2. Do not use `<var>` in `CONSTRAINT`, `ACTION_CONSTRAINT`, `VIEW`, `SYMMETRY`, `WF_`, or `SF_`.
3. Assign `<var>` totally in `Init` and every `Next` disjunct without `CHOOSE`.
4. Do not read `<var>` in original conjuncts.

## 2. Blueprint JSON and Transitive `evidence_hash`

1. Run `tlc-rs --tlcrs-blueprint-json -config <Cfg>.cfg <Spec>.tla` for a `<= 400`-token `tlcrs.blueprint.v1` summary.
2. Add `--tlcrs-blueprint-full` to disable compact truncation.
3. Run `tlc-rs --tlcrs-metrics-json` to emit `tlcrs.metrics.v1` counts only.
4. Expect `evidence_hash` to cover sorted `EXTENDS`/`INSTANCE` user modules, normalized `.cfg`, directives, release, and semantic flags.
5. Ignore prose comment edits when comparing `evidence_hash` values.

## 3. Multi-Waypoint Witness (`--tlcrs-witness`)

1. Run `tlc-rs --tlcrs-witness P1,P2 -config <Cfg>.cfg <Spec>.tla`.
2. Pass `1` to `8` ordered constant or state-level predicates.
3. Use `--tlcrs-witness-full` for uncapped `STEP_DELTA` (default `<= 300` tokens).
4. Use `--tlcrs-witness-max-states <N>` or `-depth <D>` to bound BFS.

| Exit | Verdict | Meaning |
| :---: | :--- | :--- |
| `0` | `WITNESS_FOUND` | Ordered waypoints reached (`proof=no`). |
| `7` | `WITNESS_INCONCLUSIVE_BOUNDED` | Search truncated by depth, states, time, or constraints. |
| `8` | `WITNESS_UNREACHABLE_EXHAUSTIVE` | Complete product space explored (`queue=0`). |

## 4. Refinement Gate and `MITIGATION_VERIFIED`

1. Run `tlc-rs --tlcrs-check-refinement -config <Cfg>.cfg <Spec>.tla`.
2. Expect `exit 0` (`REFINEMENT_OK`), `exit 5` (`REFINEMENT_VACUOUS`), or `exit 9` (`REFINEMENT_FAILED`).
3. Expect `ONTOLOGY_DOMAIN_DRIFT` when `Impl` drops or splits an abstract `@domain` concept.
4. Expect `MITIGATION_VERIFIED` only for `VALID_EXHAUSTIVE`, `proof=yes`, `vacuity == 0`, and zero constraints.

## 5. MCP v2 Tools (`readonly` Safe Unless Noted)

| Tool | Notes |
| :--- | :--- |
| `tlcrs_blueprint` | Emits blueprint or metrics JSON with `evidence_hash`. |
| `tlcrs_witness` | Accepts `waypoints` as array or comma-separated string. |
| `tlcrs_check_refinement` | Returns `tlcrs.refinement.v1` JSON (`0`/`5`/`9`). |
| `tlcrs_inductive_check` | Rejects `smt_out` and `proof_cert_out` in `readonly` mode. |
| `tlcrs_symbolic_check` | Runs `--tlcrs-engine=symbolic` (`max_depth` `1..=64`). |

