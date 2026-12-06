# `tlc-rs` Problem Examples and Generated Reports

Each subfolder models one engineering failure mode or verification goal and stores its generated `tlc-rs` reports.

## 1. Catalog of Examples

| Folder | Specification | Exit Code | `5W2H` `WHAT` Verdict | What the Example Demonstrates |
|---|---|---:|---|---|
| `01-valid-exhaustive/` | `TwoPhaseCommit.tla` | `0` | `VALID_EXHAUSTIVE` (`proof=yes`) | Exhaustive safety proof of atomic `2PC` commitment with `0` dead actions |
| `02-vacuity-dead-action/` | `PaymentEscrow.tla` | `0` | `VALID_EXHAUSTIVE` + vacuity warning | Catches an unreachable `RefundOnExpired` guard (`0` generated states under `-coverage 1`) |
| `03-invariant-violation/` | `BrokenMutex.tla` | `12` | `INVARIANT_VIOLATED` (`proof=no`) | Minimal `STEP_DELTA` trace of a check-then-act race breaking `MutualExclusion` |
| `04-deadlock/` | `DiningPhilosophers.tla` | `11` | `DEADLOCK_REACHED` (`proof=no`) | Circular-wait fork acquisition leading to a 4-step deadlock state |
| `05-temporal-liveness-lasso/` | `UnfairChannel.tla` | `13` | `TEMPORAL_VIOLATED` (`proof=no`) | Temporal counterexample cycle (`LASSO_START_STEP`) violating `<>(delivered = TRUE)` |
| `06-live-query-and-limit/` | `UnboundedQueue.tla` | `4` | `LIMIT_STOPPED` (`proof=no`) | Real-time `live-query.tsv` (`5W2H`), `live-watch.txt` HUD, and `--tlcrs-max-time` stop |
| `07-sap-pricing-br-2027/` | `SapPricingBr2027.tla` | `0` / `12` | `VALID_EXHAUSTIVE` and `INVARIANT_VIOLATED` | SAP S/4HANA Pricing rules for Brazil 2027 Tax Reform (`CBS`, `IBS 0.1%`, `IS`, Split Payment) |

## 2. Generated Artifacts per Folder

- **`report.tsv`**: Token-efficient ASD-STE100 `5W2H` + `STEP_DELTA` output for LLM agents (`--tlcrs-llm=report.tsv`).
- **`report.html`**: Self-contained HTML report for software engineers (`--tlcrs-report-html report.html`).
- **`stdout.txt`**: Byte-for-byte standard `TLC 2.19` output.
- **`live-query.tsv` / `live-watch.txt`** (`06-live-query-and-limit/`): Live `query` and `watch --once` snapshots captured mid-run.
- **`report-buggy.tsv` / `report-buggy.html`** (`07-sap-pricing-br-2027/`): Counterexample when `ICMS` contaminates the `2027` `CBS`/`IBS` base.

## 3. Regenerate All Reports

Run this script from the repository root:

```sh
./examples/generate-reports.sh
```
