# 09 — PlusCal & Zero-JVM Agentic Workflow (`TokenBucket`)

**Languages:** **English** | [Português (BR)](README.pt-BR.md) | [Español](README.es.md) | [Français](README.fr.md)

---

## Why Coding Agents Love PlusCal

Many engineers and AI coding agents think procedurally (`while`, `if/else`, `:=`) before writing declarative TLA+ next-state predicates (`tokens' = tokens + 1 /\ UNCHANGED served`).  
Historically, using **PlusCal** forced you to install a Java Runtime and run `java -cp tla2tools.jar pcal.trans` before calling `tlc2.TLC`.

With **`tlc-rs`**, the entire authoring loop runs in milliseconds inside one standalone Rust binary (`0` JVM):

1. **Translate PlusCal (`--tlcrs-pcal`)**: inserts or updates the `BEGIN/END TRANSLATION` block with `chksum(pcal)` and `chksum(tla)`.
2. **Validate Semantics (`--tlcrs-sany`)**: checks syntax, levels, imports, and `.cfg` bindings in `< 2 ms` (`proof=no`).
3. **One-Shot Translate + Prove (`--tlcrs-translate`)**: translates PlusCal and runs exhaustive model checking in a single command.

## Real-World Analogy: API Gateway Token Bucket

Imagine an API Gateway protecting a payment service with `MaxBurst = 2` tokens:
- Serving a request consumes `1` token (`when tokens > 0; tokens := tokens - 1`).
- A background refill timer adds `1` token, **provided** the bucket is below capacity.
- **Classic Junior/LLM Off-by-One Bug (`BuggyRefill = TRUE`)**: writing `when tokens <= MaxBurst` instead of `when tokens < MaxBurst` lets the bucket overflow to `MaxBurst + 1 = 3`, violating `NeverExceedMaxBurst`!

## Try It Yourself (`0` Java Required)

```sh
# 1. Translate PlusCal into TLA+ (or check drift with --check)
tlc-rs --tlcrs-pcal TokenBucket.tla
tlc-rs --tlcrs-pcal --check TokenBucket.tla

# 2. Sub-2ms static SANY + config preflight
tlc-rs --tlcrs-sany --tlcrs-llm TokenBucket.tla

# 3. Catch the off-by-one refill bug (exit=12, INVARIANT_VIOLATED)
tlc-rs --tlcrs-translate --tlcrs-explain -config TokenBucket_Buggy.cfg TokenBucket.tla

# 4. Prove the fixed guard exhaustively (exit=0, proof=yes)
tlc-rs --tlcrs-translate --tlcrs-llm -config TokenBucket.cfg TokenBucket.tla
```
