# Sample 09 — Imperative PlusCal Rate Limiter (`TokenBucket.tla`)

> **LLM Edition**: Read [`Sample-09-PlusCal-Token-Bucket-LLM`](./Sample-09-PlusCal-Token-Bucket-LLM) · **Back to Index**: [`07-Guided-Samples-For-Developers`](./07-Guided-Samples-For-Developers)

## 1. For Developers Who Prefer `while` and `if` Over TLA+ Operators

If raw TLA+ primed variables (`x'`) still feel unfamiliar on day one, you can write **PlusCal** instead!  
PlusCal looks like C, JavaScript, or Python pseudocode (`variables`, `while`, `if`, `either / or`, `:=`) embedded inside a comment at the top of a `.tla` file.  
`tlc-rs --tlcrs-pcal` compiles your PlusCal block into TLA+ automatically in `< 5 ms` with zero Java required.

---

## 2. Line-by-Line Decomposition (`examples/09-pluscal-agentic-workflow/TokenBucket.tla`)

`TokenBucket.tla` models an API Gateway token-bucket rate limiter (`MaxBurst = 3`):

| PlusCal Lines (`6..28` of `TokenBucket.tla`) | Plain JavaScript / Python Meaning |
| :--- | :--- |
| `variables tokens = MaxBurst, served = 0;` | `let tokens = MaxBurst; let served = 0;` |
| `while (served < 4) { ... }` | Process up to `4` incoming API requests in this test scenario. |
| `either { when tokens > 0; tokens := tokens - 1; served := served + 1; }` | **Branch 1 (Serve Request)**: If at least `1` token is available, consume `1` token and serve the request. |
| `or { if (BuggyRefill) { when tokens <= MaxBurst; tokens := tokens + 1; } ... }` | **Branch 2 (Refill Timer)**: Off-by-one bug! Using `<= MaxBurst` instead of `< MaxBurst` refills when already full (`3 -> 4` tokens!). |
| `NeverExceedMaxBurst == tokens <= MaxBurst` | Invariant at the bottom of the file: bucket capacity cannot exceed `MaxBurst` (`3`). |

---

## 3. Translate PlusCal and Check Both Profiles

1. Validate PlusCal translation sync (`--tlcrs-pcal --check`) and SANY semantics (`--tlcrs-sany`).
2. Run the fixed rate limiter (`TokenBucket.cfg`, `BuggyRefill = FALSE`) and confirm `exit=0`.
3. Run the off-by-one rate limiter (`TokenBucket_Buggy.cfg`, `BuggyRefill = TRUE`) and watch `tlc-rs` catch `tokens = 4 > 3` in `9 ms` (`exit=12`).

```sh
tlc-rs --tlcrs-pcal --check --tlcrs-llm examples/09-pluscal-agentic-workflow/TokenBucket.tla
tlc-rs -coverage 1 --tlcrs-llm -config examples/09-pluscal-agentic-workflow/TokenBucket.cfg examples/09-pluscal-agentic-workflow/TokenBucket.tla
tlc-rs --tlcrs-llm -config examples/09-pluscal-agentic-workflow/TokenBucket_Buggy.cfg examples/09-pluscal-agentic-workflow/TokenBucket.tla
```

---

## 4. Takeaway for Junior Developers

Start with `25` lines of PlusCal (`while`, `if`, `either / or`, `:=`) whenever you build a rate limiter, retry backoff, circuit breaker, or job queue.  
Run `tlc-rs --tlcrs-translate <Spec.tla>` to translate and verify your algorithm in one command.
