# `tlc-rs` Examples — TLA+ Without Tears (No PhD Required)

Languages: **EN-US** | [PT-BR](README.pt-BR.md) | [ES](README.es.md) | [FR](README.fr.md)

Most software engineers have never read Leslie Lamport's textbook, and you do not need to read it today.
Think of `tlc-rs` as **a flight simulator for your backend architecture**: you write a tiny `40`-line sketch of your state machine, and `tlc-rs` plays **every possible race condition, network drop, retry order, and edge case** in milliseconds before you write a single database migration.

---

## 1. The TLA+ Rosetta Stone (Symbols Translated to Everyday Code)

TLA+ looks intimidating at first only because it uses math symbols instead of curly braces. Here is the entire vocabulary used in this folder:

| What You See in `.tla` | Everyday TypeScript / Python / SQL Equivalent | Plain-English Meaning |
|---|---|---|
| `VARIABLES state, balance` | `let state; let balance;` / DB table columns | The fields stored in memory or your database |
| `CONSTANT Proc` | `env.WORKERS` / test fixture parameter | Fixed inputs injected from the `.cfg` file |
| `/\` (at the start of lines) | `&&` (logical AND) | **All** listed conditions and updates happen together |
| `\/` (at the start of lines) | `\|\|` (logical OR) | **Any** one of these branches may happen next |
| `x = 10` vs `x' = 20` | `if (x === 10) { next.x = 20; }` | `x` is the value **now**; `x'` (prime) is the value **after this step** |
| `UNCHANGED <<a, b>>` | `next.a = a; next.b = b;` | Explicitly promises `a` and `b` stay untouched in this step |
| `[p \in Proc \|-> "idle"]` | `Object.fromEntries(Proc.map(p => [p, "idle"]))` | Creates a map/dictionary giving every `p` the value `"idle"` |
| `[pc EXCEPT ![p] = "cs"]` | `{ ...pc, [p]: "cs" }` | Clones the `pc` map and updates only key `p` |
| `\E p \in Proc : Action(p)` | `Proc.some(p => Action(p))` | Pick **any** worker `p` that is allowed to run `Action(p)` right now |
| `\A p \in Proc : Cond(p)` | `Proc.every(p => Cond(p))` | **Every** worker `p` must satisfy `Cond(p)` |
| `A => B` | `if (A) assert(B)` | Whenever `A` is true, `B` **must** also be true |
| `<>(delivered = TRUE)` | SLA timeout monitor | Along every execution path, `delivered` **eventually** becomes `TRUE` |

---

## 2. How `.tla`, `.cfg`, and `tlc-rs` Fit Together

```mermaid
flowchart LR
    TLA["Spec (.tla)<br/>State machine + business rules"] --> BIN["tlc-rs<br/>Explores every interleaving"]
    CFG["Config (.cfg)<br/>Small test inputs + rules to check"] --> BIN
    BIN --> TSV["report.tsv (--tlcrs-llm)<br/>Compact 5W2H + STEP_DELTA for AI"]
    BIN --> HTML["report.html (--tlcrs-report-html)<br/>Visual timeline for engineers"]
    BIN --> LIVE["watch / query (--tlcrs-runs)<br/>Real-time HUD + KEEP/PAUSE/STOP"]
```

---

## 3. The Four Golden Rules of `.cfg` Configuration

Whenever you create a `.cfg` file, four simple rules save hours of confusion:

1. **`INIT` + `NEXT` vs `SPECIFICATION` (Safety vs Liveness)**:
   - Checking "bad things never happen" (`INVARIANT`, like negative balances or double-booking) or deadlocks? Use `INIT Init` and `NEXT Next`.
   - Checking "good things eventually happen" (`PROPERTY`, like eventual message delivery)? Use `SPECIFICATION Spec` so fairness (`WF_vars`) ignores a system that merely chooses to sit idle.
2. **The Small-Scope Rule (Keep `CONSTANT` Sets Tiny)**:
   - Unit tests try one happy path; `tlc-rs` tries **every combination**. Never put `1..1000000` in a `.cfg` file!
   - Two threads (`{p1, p2}`) catch a race condition; three philosophers (`0..2`) catch a circular deadlock; three tax classes catch an ERP pricing bug.
3. **Deadlock Check Is `ON` by Default**:
   - If your workflow reaches a natural end (like `"settled"` or `"committed"`), `tlc-rs` asks *"Now what?"* and reports a deadlock (`exit=11`) if no step is enabled.
   - Add a `Completed` / `Terminated` self-loop (`UNCHANGED vars`) for legitimate end states so `exit=11` fires **only** when your system genuinely freezes!
4. **Always Pass `-coverage 1` When Celebrating `exit=0`**:
   - A typo in an `if` guard (`status = "expired"` when nothing ever sets `"expired"`) makes a buggy rule pass silently because that branch ran `0` times!
   - `-coverage 1` exposes dead actions in `report.tsv` (`dead_actions=...`) and triggers a bright warning banner in `report.html`.

---

## 4. Tour of the Nine Stories

| Story | Spec | Playful Metaphor | Real Backend Bug | Exit | `5W2H` Verdict |
|---|---|---|---|---:|---|
| [`01-valid-exhaustive/`](01-valid-exhaustive/README.md) | `TwoPhaseCommit.tla` | Honeymoon Flight + Hotel group booking | Microservice split-brain commit | `0` | `VALID_EXHAUSTIVE` |
| [`02-vacuity-dead-action/`](02-vacuity-dead-action/README.md) | `PaymentEscrow.tla` | Fire alarm with a cut wire ("false green") | Unreachable marketplace refund branch | `0` | `VALID_EXHAUSTIVE` *(dead action!)* |
| [`03-invariant-violation/`](03-invariant-violation/README.md) | `BrokenMutex.tla` | Two fans buying the last VIP concert seat | Check-then-act race without `CAS` / lock | `12` | `INVARIANT_VIOLATED` |
| [`04-deadlock/`](04-deadlock/README.md) | `DiningPhilosophers.tla` | `3` philosophers, `3` chopsticks, `0` bites | Out-of-order Postgres `SELECT FOR UPDATE` | `11` | `DEADLOCK_REACHED` |
| [`05-temporal-liveness-lasso/`](05-temporal-liveness-lasso/README.md) | `UnfairChannel.tla` | Clumsy pizza courier dropping every box | Retry storm / livelock (`100%` CPU, `0` progress) | `13` | `TEMPORAL_VIOLATED` |
| [`06-live-query-and-limit/`](06-live-query-and-limit/README.md) | `UnboundedQueue.tla` | Bakery ticket roll with infinite paper | Unbounded counter / live `watch` & `query` | `4` | `LIMIT_STOPPED` |
| [`07-sap-pricing-br-2027/`](07-sap-pricing-br-2027/README.md) | `SapPricingBr2027.tla` | Soda truck across states & cities (`ICMS-ST` + `ISS-ST`) | SAP `V/08` Brazil `2027` `CBS`/`IBS` + `MVA Ajustada` | `0` / `12` | `VALID` vs `VIOLATED` |
| [`08-tlcrs-self-verification/`](08-tlcrs-self-verification/README.md) | `TlcrsPauseCheckpoint.tla` | Surgeon scanning their own heart (*dogfooding*) | `tlc-rs` proving its own parallel `pause` & `5W2H` gates | `0` / `12` | `VALID` vs `VIOLATED` |
| [`09-pluscal-agentic-workflow/`](09-pluscal-agentic-workflow/README.md) | `TokenBucket.tla` | API Gateway token bucket overflow | Zero-JVM PlusCal (`--tlcrs-pcal`) + SANY (`--tlcrs-sany`) | `0` / `12` | `VALID` vs `VIOLATED` |

---

## 5. Measured Parity Against the Original Java Oracle (`tla2tools.jar v1.7.4`)

Every example was executed on both `tlc-rs` and upstream `.refs/tla2tools.jar` (`TLC 2.19`, SHA-256 `936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`):

| Scenario (`-workers 1 -fp 0 -seed 1`) | Exit (`rs` / `jar`) | Generated / Distinct | Normalized Stdout | `tlc-rs` | `tla2tools.jar` |
|---|---|---|---:|---:|---:|
| `01-valid-exhaustive` | `0 / 0` | `61 / 29` | `BYTE-EXACT` | `~5 ms` | `~580 ms` |
| `02-vacuity-dead-action` | `0 / 0` | `4 / 3` | `BYTE-EXACT` | `~11 ms` | `~591 ms` |
| `03-invariant-violation` | `12 / 12` | `13 / 9` | `BYTE-EXACT` | `~8 ms` | `~575 ms` |
| `04-deadlock` | `11 / 11` | `27 / 14` | `BYTE-EXACT` | `~11 ms` | `~600 ms` |
| `05-temporal-liveness-lasso` | `13 / 13` | `5 / 4` | `BYTE-EXACT` | `~10 ms` | `~586 ms` |
| `06-live-query-and-limit` (`-dfid 6`) | `0 / 0` | `1 / 1` | `BYTE-EXACT` | `~12 ms` | `~156 ms` |
| `07-sap-pricing-br-2027` (compliant, `12` invariants) | `0 / 0` | `15,840 / 10,800` | `BYTE-EXACT` | `~200 ms` | `~1,113 ms` |
| `07-sap-pricing-br-2027` (temporal liveness `WF_vars`) | `0 / 0` | `15,840 / 10,800` | `BYTE-EXACT` | `~385 ms` | `~8,936 ms` |
| `07-sap-pricing-br-2027` (`SYMMETRY` `{w1, w2}`) | `0 / 0` | `16,560 / 10,800` | `BYTE-EXACT` | `~196 ms` | `~963 ms` |
| `07-sap-pricing-br-2027` (`VIEW` projection) | `0 / 0` | `8,280 / 5,400` | `BYTE-EXACT` | `~91 ms` | `~812 ms` |
| `07-sap-pricing-br-2027` (buggy `vBC` cascade) | `12 / 12` | `361 / 361` | `BYTE-EXACT` | `~12 ms` | `~672 ms` |
| `07-sap-pricing-br-2027` (buggy unpaid credit Art. 47) | `12 / 12` | `1,085 / 1,085` | `BYTE-EXACT` | `~40 ms` | `~743 ms` |
| `07-sap-pricing-br-2027` (buggy `4%` `FCI` & `Simples`) | `12 / 12` | `469 / 469` | `BYTE-EXACT` | `~25 ms` | `~709 ms` |
| `08-tlcrs-self-verification` (`pause` / `verdict` / `addon`) | `0 / 0` | `4,665 / 3,111` | `BYTE-EXACT` | `~22 ms` | `~1,838 ms` |
| `09-pluscal-agentic-workflow` (valid / buggy) | `0 / 12` | `20 / 16` | `BYTE-EXACT` | `~16 ms` | `~1,223 ms` |

## 6. Run and Verify Everything Yourself

```sh
./examples/generate-reports.sh
./examples/verify-oracle.sh
```
