# Chapter 7 — Guided Samples for Everyday Developers (No Math Required)

> **LLM Edition**: Read [`07-Guided-Samples-For-Developers-LLM`](./07-Guided-Samples-For-Developers-LLM) for the machine routing index across all nine runnable samples.

You do not need a mathematics degree or systems-theory background to find production bugs with `tlc-rs`.  
Treat `tlc-rs` as an automated concurrency and edge-case simulator for backend code.  
You sketch your variables and state transitions in `40` lines, and `tlc-rs` tests every possible race condition in milliseconds.

---

## 1. TLA+ Translated to Everyday Programming

TLA+ uses compact symbols instead of curly braces.  
Use this translation table whenever you read a `.tla` sample:

| What You See in `.tla` | TypeScript / Python / SQL Equivalent | Plain Developer Meaning |
| :--- | :--- | :--- |
| `VARIABLES status, balance` | `let status; let balance;` or DB columns | Fields stored in memory or a database row. |
| `CONSTANT Proc` | `env.WORKERS` or test parameter | Small fixed input injected from the `.cfg` file. |
| `Init == ...` | `constructor()` | Starting values before any request runs. |
| `Next == A \/ B` | `switch (event) { case A: ... case B: ... }` | Any enabled action that can execute next. |
| `/\` | `&&` (logical AND) | All listed guards and updates happen together in one atomic step. |
| `\/` | `\|\|` (logical OR) | Any one of the listed branches can run next. |
| `x = 10` vs `x' = 20` | `if (x === 10) { next.x = 20; }` | `x` is the value before the step, and `x'` is the value after. |
| `UNCHANGED <<a, b>>` | `next.a = a; next.b = b;` | Promises that `a` and `b` keep their current values during this step. |
| `[p \in Proc \|-> "idle"]` | `Object.fromEntries(Proc.map(p => [p, "idle"]))` | Builds a map giving every key `p` the value `"idle"`. |
| `[pc EXCEPT ![p] = "cs"]` | `{ ...pc, [p]: "cs" }` | Copies map `pc` and updates only key `p`. |
| `\E p \in Proc : Act(p)` | `Proc.some(p => Act(p))` | Picks any worker `p` whose guards allow `Act(p)` to run now. |
| `\A p \in Proc : Ok(p)` | `Proc.every(p => Ok(p))` | Requires every worker `p` to satisfy `Ok(p)`. |
| `A => B` | `if (A) { assert(B); }` | Whenever condition `A` holds, condition `B` must also hold. |
| `<>(delivered = TRUE)` | SLA timeout monitor | Along every execution path, `delivered` eventually becomes `TRUE`. |

---

## 2. Dedicated Step-by-Step Sample Pages

Open each dedicated page below for a line-by-line decomposition written for software developers:

| Sample | Dedicated Wiki Page | LLM Edition | Real-World Developer Bug | Verdict & Exit |
| :---: | :--- | :--- | :--- | :--- |
| **01** | [`Sample-01-Two-Phase-Commit`](./Sample-01-Two-Phase-Commit) | [`LLM`](./Sample-01-Two-Phase-Commit-LLM) | Flight booked while hotel payment aborts across microservices | `VALID_EXHAUSTIVE` (`0`) |
| **02** | [`Sample-02-Payment-Escrow-Dead-Code`](./Sample-02-Payment-Escrow-Dead-Code) | [`LLM`](./Sample-02-Payment-Escrow-Dead-Code-LLM) | Marketplace refund code passes tests only because the branch is unreachable | `VALID_EXHAUSTIVE` (`dead_count=1`) |
| **03** | [`Sample-03-Broken-Mutex-Race-Condition`](./Sample-03-Broken-Mutex-Race-Condition) | [`LLM`](./Sample-03-Broken-Mutex-Race-Condition-LLM) | Two users buy the last concert seat via check-then-act race | `INVARIANT_VIOLATED` (`12`) |
| **04** | [`Sample-04-Dining-Philosophers-Deadlock`](./Sample-04-Dining-Philosophers-Deadlock) | [`LLM`](./Sample-04-Dining-Philosophers-Deadlock-LLM) | Out-of-order database `SELECT FOR UPDATE` freezes all workers | `DEADLOCK_REACHED` (`11`) |
| **05** | [`Sample-05-Unfair-Channel-Livelock`](./Sample-05-Unfair-Channel-Livelock) | [`LLM`](./Sample-05-Unfair-Channel-Livelock-LLM) | Infinite network retry loop burns `100%` CPU with zero deliveries | `TEMPORAL_VIOLATED` (`13`) |
| **06** | [`Sample-06-Unbounded-Queue-Resource-Limits`](./Sample-06-Unbounded-Queue-Resource-Limits) | [`LLM`](./Sample-06-Unbounded-Queue-Resource-Limits-LLM) | Producer queue grows without bound and hits `--tlcrs-max-time` | `LIMIT_STOPPED` (`4`) |
| **07** | [`Sample-07-Tax-Reform-Pricing-Engine`](./Sample-07-Tax-Reform-Pricing-Engine) | [`LLM`](./Sample-07-Tax-Reform-Pricing-Engine-LLM) | Multi-state tax rounding, split payment, and premature credit bugs | `VALID` (`0`) / `VIOLATED` (`12`) |
| **08** | [`Sample-08-Engine-Self-Verification`](./Sample-08-Engine-Self-Verification) | [`LLM`](./Sample-08-Engine-Self-Verification-LLM) | `tlc-rs` checks its own worker pause and checkpoint protocol | `VALID` (`0`) / `VIOLATED` (`12`) |
| **09** | [`Sample-09-PlusCal-Token-Bucket`](./Sample-09-PlusCal-Token-Bucket) | [`LLM`](./Sample-09-PlusCal-Token-Bucket-LLM) | Off-by-one `<=` vs `<` burst bug in imperative PlusCal rate limiter | `VALID` (`0`) / `VIOLATED` (`12`) |

---

## 3. Four Practical Rules Before You Run Any Sample

1. Keep `CONSTANT` sets small in `.cfg` files (`2` or `3` workers expose almost all concurrency bugs).
2. Add `-coverage 1` on passing runs to detect dead actions that executed zero times.
3. Add a terminal self-loop (`UNCHANGED vars`) when a workflow stops intentionally at `"done"` or `"settled"`.
4. Use `SPECIFICATION Spec` with `WF_vars` only when checking `PROPERTY` liveness rules (`<>` eventual progress).
