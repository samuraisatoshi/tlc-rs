---
title: Operator Purity by Call-Graph SCC
project: tlc-rs
version: v0.4.0
updated: 2026-12-19
---

# Operator Purity by Call-Graph SCC

Issue: `#94`.

## 1. Problem

1. The strict-parameter analysis walked into each callee body to a depth of `28`.
2. A `RECURSIVE` operator never finished this walk, so it was impure.
3. Each caller of a recursive operator was impure too.
4. These calls took the lazy `get_op_context` path, with one `LazyValue` per argument.

## 2. Change

| Step | Action |
| :--- | :--- |
| 1 | `OpPurity::build` checks each user operator body one time, with the `is_pure_s0_expr` rules. |
| 2 | A call to a user operator is an edge. The local walk does not go into the callee. |
| 3 | An iterative Tarjan pass finds the strongly connected components (SCC). |
| 4 | An SCC is pure only when each member body is locally pure and each successor SCC is pure. |
| 5 | `detect_strict_params` asks `OpPurity::is_pure` for each callee. |
| 6 | `detect_let_masks` keeps the depth-bounded callee walk. Its verdicts do not change. |
| 7 | `\cdot` (`OPCODE_CDOT`) joins the list of impure operators. |

The depth limit `28` applies only to the walk of one body. The Tarjan pass has no recursion, so a deep call graph cannot overflow the stack.

## 3. Rules that do not change

1. A body with `'`, `UNCHANGED`, `ENABLED`, `[A]_e`, `<<A>>_e`, `\cdot` or a temporal operator is impure.
2. A call to `Print`, `PrintT`, `Assert`, `TLCGet`, `TLCSet`, `RandomElement` or another non-pure Java override is impure.
3. An SCC that reaches one of these is impure, and each caller of that SCC is impure.
4. An operator reached through `INSTANCE` substitution or an override keeps the verdict of the lookup.
5. The strict path stays off under coverage and call-stack recording.
6. `try_borrow_arg` keeps fallible arguments lazy.
7. `scan_infallible_prefix_u64` does not change.

## 4. Evidence

| Check | Result |
| :--- | :--- |
| Unit tests | `tla-eval/src/tool/op_purity_tests.rs` |
| Operators with strict parameters, TLC test corpus | `12976` before, `12983` after (`267` specs) |
| Operators with strict parameters, `xtask/eval-fixtures` | `3837` before, `3846` after (`63` specs) |
| Micro-benchmark, `Sum(x, 24)` invariant, `200000` evaluations | `4.2` us before, `2.7` us after, for each evaluation |
| Goldens (TLC `1.7.4`) | `RecOpError`, `RecOpArgError`, `RecOpNextError`, `RecOpPrintPair`, `RecOpPrimed` |
| Micro-benchmark | `bench_a_recursive_sum_in_an_invariant` (`#[ignore]`) |
