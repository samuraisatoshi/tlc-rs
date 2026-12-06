# `tlc-rs` Examples — Practical Guide for Software Engineers

This guide explains TLA+ and `.cfg` files using standard backend engineering concepts. You do not need formal-methods training.

## 1. TLA+ Mapped to Everyday Software Concepts

| TLA+ / `.cfg` Construct | Software Engineering Equivalent | What `tlc-rs` Does With It |
|---|---|---|
| `VARIABLES` | Database columns or struct fields | Tracks every distinct combination of field values as one state |
| `CONSTANT` | Injected config or test-fixture inputs | Binds finite input sets from the `.cfg` file before execution |
| `Init` | Constructor or initial DB seed | Generates all valid starting states (`x \in {A, B}` branches into both) |
| `Next` | All API handlers, workers, and events | Explores every possible call order and concurrency interleaving |
| `x'` and `UNCHANGED y` | `SET x = new_val` (leaving `y` untouched) | Defines the exact field values in the next state |
| `INVARIANT` | Global `assert!()` after every commit | Fails with `exit=12` (`STEP_DELTA` trace) if any path breaks the rule |
| `PROPERTY` (`<>P`) | SLA / eventual completion guarantee | Fails with `exit=13` (`LASSO_START_STEP`) if a loop starves progress |

## 2. Rationale Behind Every `.cfg` Decision

Developers configure four knobs in a `.cfg` file and command line:

1. **`INIT` + `NEXT` vs `SPECIFICATION`**:
   - Use `INIT Init` and `NEXT Next` when checking safety invariants (`INVARIANT`) and deadlocks.
   - Use `SPECIFICATION Spec` only when checking temporal `PROPERTY` rules (`WF_vars` prevents false "system paused forever" failures).
2. **Minimal `CONSTANT` Sets (Small-Scope Rule)**:
   - Model checkers explore every combination, so never put `1..1000000` in a `.cfg` file.
   - Pick the smallest input set that can trigger a conflict: `2` workers for race conditions, `3` nodes for a deadlock cycle, or `1` representative value per tax/business branch.
3. **Deadlock Check (`ON` by default vs `-deadlock` flag)**:
   - By default, `tlc-rs` fails (`exit=11`) if any state has zero enabled transitions.
   - Add a `Terminated` / `Completed` self-loop (`UNCHANGED vars`) for valid end states so only unintended stalls fail as deadlocks.
4. **Vacuity Protection (`-coverage 1`)**:
   - A typo in an action guard can disable that action and produce a false `exit=0`.
   - Pass `-coverage 1` on passing models so `tlc-rs` flags actions with `0` generated states (`dead_actions`).

## 3. Catalog of Problem Examples

| Folder | Spec | `.cfg` Pattern | Exit | `5W2H` Verdict | Engineering Lesson |
|---|---|---|---:|---|---|
| [`01-valid-exhaustive/`](01-valid-exhaustive/README.md) | `TwoPhaseCommit.tla` | `RM = {r1, r2}` + `Terminated` | `0` | `VALID_EXHAUSTIVE` | `2` participants suffice to prove atomic commit agreement |
| [`02-vacuity-dead-action/`](02-vacuity-dead-action/README.md) | `PaymentEscrow.tla` | `INIT`/`NEXT` + `-coverage 1` | `0` | `VALID_EXHAUSTIVE` (warning) | Catches unreachable `RefundOnExpired` branch (`0` states) |
| [`03-invariant-violation/`](03-invariant-violation/README.md) | `BrokenMutex.tla` | `Proc = {p1, p2}` | `12` | `INVARIANT_VIOLATED` | Exposes check-then-act race in `5` `STEP_DELTA` transitions |
| [`04-deadlock/`](04-deadlock/README.md) | `DiningPhilosophers.tla` | `3` actors, no `Terminated` | `11` | `DEADLOCK_REACHED` | Minimal `3`-actor cycle reproduces lock-ordering deadlock |
| [`05-temporal-liveness-lasso/`](05-temporal-liveness-lasso/README.md) | `UnfairChannel.tla` | `SPECIFICATION` + `PROPERTY` | `13` | `TEMPORAL_VIOLATED` | Finds infinite drop/retry loop (`LASSO_START_STEP=2`) |
| [`06-live-query-and-limit/`](06-live-query-and-limit/README.md) | `UnboundedQueue.tla` | `--tlcrs-max-time 2s` | `4` | `LIMIT_STOPPED` | Live `query` (`5W2H`) and `watch` HUD on unbounded growth |
| [`07-sap-pricing-br-2027/`](07-sap-pricing-br-2027/README.md) | `SapPricingBr2027.tla` | `LegacyBaseBug = FALSE / TRUE` | `0` / `12` | `VALID` vs `VIOLATED` | Validates SAP `V/08` Pricing for Brazil `2027` Tax Reform |

## 4. Measured Oracle Parity (`tlc-rs` vs `tla2tools.jar v1.7.4`)

Oracle binary: `.refs/tla2tools.jar` (`TLC 2.19`, SHA-256 `936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`).

| Scenario (`-workers 1 -fp 0 -seed 1`) | Exit (`rs` / `jar`) | Generated / Distinct | Normalized Stdout | `tlc-rs` | `tla2tools.jar` |
|---|---|---|---:|---:|---:|
| `01-valid-exhaustive` | `0 / 0` | `61 / 29` | `BYTE-EXACT` | `4.7 ms` | `580.2 ms` |
| `02-vacuity-dead-action` | `0 / 0` | `4 / 3` | `BYTE-EXACT` | `11.2 ms` | `591.0 ms` |
| `03-invariant-violation` | `12 / 12` | `13 / 9` | `BYTE-EXACT` | `7.7 ms` | `575.4 ms` |
| `04-deadlock` | `11 / 11` | `27 / 14` | `BYTE-EXACT` | `11.3 ms` | `599.6 ms` |
| `05-temporal-liveness-lasso` | `13 / 13` | `5 / 4` | `BYTE-EXACT` | `9.9 ms` | `586.0 ms` |
| `06-live-query-and-limit` (`-dfid 6`) | `0 / 0` | `1 / 1` | `BYTE-EXACT` | `11.9 ms` | `155.7 ms` |
| `07-sap-pricing-br-2027` (compliant) | `0 / 0` | `180 / 144` | `BYTE-EXACT` | `5.5 ms` | `580.3 ms` |
| `07-sap-pricing-br-2027` (buggy `vBC`) | `12 / 12` | `41 / 41` | `BYTE-EXACT` | `11.3 ms` | `593.1 ms` |

Action-root coverage counts (`-coverage 1`) also match `100%` across `01`, `02`, and `07`.

## 5. Regenerate All Reports

```sh
./examples/generate-reports.sh
```
