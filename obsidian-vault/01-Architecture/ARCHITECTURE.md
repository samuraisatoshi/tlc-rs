---
title: System Architecture and Crate Reference
project: tlc-rs
version: v0.1.0
updated: 2026-12-04
---

# System Architecture

`tlc-rs` organizes the compiler, evaluator, model checker, and verification harness into `11` Rust crates (`Cargo.toml:3`).
`Cargo.lock` contains `0` external crates from `crates.io` or Git repositories.

## 1. Workspace Crates

| Crate | Path | Responsibility |
|---|---|---|
| `tla-intern` | `tla-intern/src/lib.rs` | Assigns sequential `Tok` IDs (`1..N`) matching Java `UniqueString` intern order |
| `tla-msg` | `tla-msg/src/lib.rs` | Stores generated `EC` codes, `MP` message templates, and execution limit types |
| `tla-syntax` | `tla-syntax/src/lib.rs` | Tokenizes TLA+, parses modules (`TLAplusParser`), embeds `10` standard modules, and reads `.cfg` |
| `tla-pcal` | `tla-pcal/src/lib.rs` | Parses PlusCal (`c`-syntax and `p`-syntax), renames labels, emits TLA+, and checks CRC-32 |
| `tla-sema` | `tla-sema/src/lib.rs` | Builds the `Sema` node arena (`Nid`), resolves `EXTENDS`/`INSTANCE`, and checks levels |
| `tla-value` | `tla-value/src/lib.rs` | Implements `16 B` `Value`, `SharedList<T>`, `Fp64` hashing, and column pretty-printing |
| `tla-eval` | `tla-eval/src/lib.rs` | Pre-resolves `Resolved` metadata and evaluates constants, states, actions, and `ENABLED` |
| `tla-check` | `tla-check/src/lib.rs` | Runs sequential BFS, multi-worker BFS (`pool.rs`), DFID (`dfid.rs`), and liveness (`liveness/`) |
| `tla-seal` | `tla-seal/src/lib.rs` | Verifies SHA-256 integrity digests over embedded LLM help topics before printing |
| `tla-cli` | `tla-cli/src/main.rs` | Exposes `tlc-rs`, slab allocator, `--tlcrs-*` preflight (`pcal`/`sany`), `tlcrs.trace.v1`, and STDIO MCP |
| `xtask` | `xtask/src/cli/mod.rs` | Runs oracle dumps, corpus filters, normalizers, and `12` parity rulers |

## 2. Execution Pipeline

| Stage | Entry Point | Output |
|---|---|---|
| **1. Syntax & PlusCal** | `tla-syntax`, `tla-pcal` | Produces `SyntaxTree`, `.cfg` AST, and `pcal.Validator` warnings |
| **2. Semantic Graph** | `tla-sema/src/analysis.rs` | Produces an arena of `Node` items indexed by `Copy` `Nid` handles |
| **3. Constant Freeze** | `tla-eval/src/tool/resolved.rs:69` | Evaluates constant definitions once and freezes `Resolved` (`NodeInfo` per `Nid`) |
| **4. Value & `Fp64`** | `tla-value/src/value.rs:27` | Represents values in `16 B` and computes `64-bit` Rabin fingerprints (`Fp64`) |
| **5. State Exploration** | `tla-check/src/checker/` | Explores states via sequential BFS, `8`-worker BFS, DFID, or tableau/SCC liveness |

## 3. Front-End Design (`tla-syntax`, `tla-pcal`, `tla-sema`)

- **Generated parser**: `xtask/generators/translate_parser.py` translates `97` productions and `349` lookahead routines from `TLAplusParser.java` into `tla-syntax/src/parser/generated/`.
- **Parser stack**: `tla-syntax` runs parsing on a `512 MiB` stack thread for inputs exceeding OS default stacks (`Bug156/TE.tla`, `2.9 MB`).
- **Configuration reader**: `tla-syntax` ports `tlc2.tool.impl.ModelConfig` directly using the `SPEC` lexer state rather than `javacc/config.jj`.
- **Cyclic semantic arena**: `tla-sema` stores nodes in a flat arena indexed by `Nid` (`Nid::NULL` models Java `null` without `Rc` cycles).
- **Java `Hashtable` order**: `tla-sema` emulates Java `Hashtable` capacity `11`, load factor `0.75`, head insertion, and `2n + 1` rehash order.
- **Exception boundary**: Expected Java runtime faults (`NullPointerException`, `ArrayIndexOutOfBoundsException`, `NumberFormatException`) map to `Verdict::Exception`, whereas unexpected panics produce `Verdict::Defect`.

## 4. Value Representation and Lock-Free Storage (`tla-value`)

- **Register-sized `Value`**: `enum Value` (`tla-value/src/value.rs:27`) occupies `16 B`, and `Option<Value>` also occupies `16 B` via discriminant niche optimization.
- **Stack scalar variants**: `Bool`, `Int`, `Str(Tok)`, `Interval`, and `ModelValue` (`8 B` `Copy`) allocate `0 B` on the heap.
- **Sealed `SharedList<T>`**: `SharedList<T>` (`tla-value/src/shared.rs:11`, `48 B` inline) pairs `Spin<Box<[T]>>` with `OnceLock<Box<[T]>>` for function domains and record field names.
- **Lock-free domain reads**: After `normalize()` calls `seal()`, `SharedList::with` reads `OnceLock` directly with `0` locks and `0` atomic writes.
- **Bounded reference splitting**: `FcnRcd` and `Record` split shared `Arc<SharedList<T>>` pointers past `256` active owners using a `16`-slot thread cache.
- **Wide ASCII fingerprinting**: `Fp64::extend_ascii_str` (`tla-value/src/fp64.rs:161`) hashes `STRINGVALUE`, `4 B` length, and `3` ASCII bytes in one `8 B` step.
- **Lazy source tracking**: `tla-value` enables `source::guard` only during fault replay to build `FingerprintException` stacks at `0` hot-path cost.

## 5. Zero-Allocation Hot-Path Evaluator (`tla-eval`)

- **Pre-resolved `NodeInfo`**: `Resolved` (`tla-eval/src/tool/resolved.rs:20`) caches built-in opcodes, state variable slots, literals, constants, and pure integer IR (`tool/compiled.rs`).
- **Stack action continuations**: `NextActs<'a>` (`tla-eval/src/tool/next.rs:28`, `Copy`, `40 B`) chains `/\` and `UNCHANGED` slices on the call stack without heap nodes.
- **Direct quantifier loops**: `tla-eval/src/tool/range_quant.rs` iterates 1-variable and 2-variable quantifiers directly on the stack without `ContextEnumerator` heap allocations.
- **Borrowed lookups**: `eval_borrowed`, `Context::lookup_ref`, and `FcnRcd::select_ref` borrow `&Value` from states, contexts, and `Resolved` constants without `Arc` clones.
- **Direct `EXCEPT`**: `tla-eval` executes 1-level and 2-level `EXCEPT` updates on `FcnRcd` without allocating path vectors or `ValueExcept` wrappers.
- **Allocation-free state hashing**: `StateMut::fingerprint_plain` (`tla-eval/src/state.rs:151`) hashes `&self.values` in place without temporary `Vec<Value>` buffers.

## 6. Sequential, Parallel, and Temporal Search (`tla-check`)

- **Worker thread ceiling**: `pool.rs` sets `MAX_USEFUL_THREADS = 8` (`tla-check/src/checker/pool.rs:35`) and spawns each worker with a `512 MiB` stack (`WORKER_STACK_BYTES`).
- **Per-worker unsharing**: Each worker clones independent `Tool` (`Tool::worker_copy`, `tla-eval/src/tool/mod.rs:150`) and `Action` contexts (`Action::unshared_copy`, `tla-eval/src/action.rs:69`).
- **Work-stealing queues**: `WorkerQueue` (`tla-check/src/checker/pool.rs:40`, `#[repr(align(128))]`) exposes `front_level: AtomicU32` for level-ordered stealing in batches of `32` (`BATCH`).
- **State unsharing on steal**: Workers call `StateMut::unshared_copy` (`tla-eval/src/state.rs:120`) when stealing entries across threads to prevent cross-core `Arc` refcount contention.
- **Lock-free fingerprint shards**: `AtomicFpShard` (`tla-check/src/store/fingerprints.rs:194`) partitions fingerprints across `64` shards by `fp >> 58` using `Relaxed` reads and `CAS` inserts.
- **Deterministic fault replay**: On any invariant, action-property, or deadlock violation, `fault::replay` (`tla-check/src/checker/fault.rs:48`) replays the trace sequentially on the main thread.
- **Temporal liveness**: `tla-check/src/liveness/` constructs the temporal tableau product graph and checks `WF`/`SF` fairness over strongly connected components (`SCC`).
