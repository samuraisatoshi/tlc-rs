---
title: ACVC campaign cpu-scaling
card: CD-TLARS-129
status: implemented
updated: 2026-12-04
---

# ACVC campaign `cpu-scaling`

Tracked with [**ACVC** (`samuraisatoshi/acvc`)](https://github.com/samuraisatoshi/acvc).
Metrics: `inst_b`, `cycles_8w_b`, `cpu_8w_s`, `wall_8w_s` (lower is better).
Load: `MCLamportMutex` (`724,274` distinct states, `2,729,079` generated), `-fp 0 -seed 1`, 1 worker and 8 workers.

## Seed (`v0.3.0`, commit `6224b7d`)

Variant `b627ee3725e75c9e9b46ccaa5cb49aaac7b15b170c3976b663d9dab3241cc5b9`.
- 1 worker: `20.77 s` wall, `20.67 s` user, `276.57B` instructions, `69.31B` cycles.
- 8 workers: `5.88 s` wall (`5.84 s` min), `45.84 s` CPU, `277.07B` instructions, `148.07B` cycles.

## Tested Hypotheses

| Stage | Variant | Status | 1W Inst (`B`) | 1W Cycles (`B`) | 1W CPU (`s`) | 8W Cycles (`B`) | 8W CPU (`s`) | 8W Wall (`s`) | Summary |
|---|---|---|---:|---:|---:|---:|---:|---:|---|
| **Seed** | `b627ee37...` | Superseded | `276.57` | `69.31` | `20.67` | `148.07` | `45.84` | `5.88` | Baseline `v0.3.0` |
| **H1** | `3ed6e36b...` | Superseded | `262.34` | `64.74` | `19.26` | `141.66` | `44.21` | `5.72` | Zero-clone `Tuple.elems`, `SetEnum::with_elem`, in-place domain comparisons |
| **H2** | `4517c0b2...` | **Rejected** | `261.96` | `64.70` | `19.24` | `140.48` | `44.62` | `5.80` | Delayed `enqueue_all` across 32 states starved worker threads (`+0.27 s` median wall, `+8 MB` RSS) |
| **H3** | `9b8571a1...` | Superseded | `216.67` | `51.04` | `15.29` | `97.49` | `30.80` | `4.10` | Stack quantifier iteration (1-var/2-var), borrowed `Context::lookup_ref`, `FastOp::DotDot`, reuse `s1` |
| **H4** | `7a1ed660...` | Superseded | `183.11` | `40.66` | `12.14` | `87.39` | `26.99` | `3.52` | Stack `NextActs` (zero `Arc<Item>`), `eval_borrowed` + `FcnRcd::select_ref`, `enqueue_and_finish`, 16 shards/thread |
| **H5** | `9d726e68...` | Superseded | `184.20` | `40.24` | `16.79`* | `66.37` | `27.63`* | `3.59` | Inline `8 B` `Copy` `ModelValue`, per-worker `ToolInner::worker_copy`, bounded `SharedList` refcount splitting (`>256`), batched `trace` lock |
| **H6** | `224d005f...` | Superseded | `172.31` | `38.51` | `16.04` (`12.1` cool) | `66.38` | `27.64` | `3.60` | `Fp64::extend_ascii_str` 8-byte step, direct normalized slice iteration, zero-alloc `fingerprint_plain`, pre-resolved `NodeInfo` opcodes/slots, zero-alloc 1/2-level `EXCEPT` |
| **H7** | `3529d1c8...` | Superseded | `172.31` | `38.51` | `12.14` | `65.73` | `27.38` | `3.47` | Lock-free `AtomicU64` range-partitioned (`fp >> 58`) fingerprint shards (`64` shards) + parallel 8-worker shard sort/min-distance (`127.0 MB` RSS, `-12 MB` vs H6) |
| **H8** | `820cc186...` | Superseded | `172.06` | `38.51` | `12.14` | `54.25` | `22.59` (`0.05 s` sys) | `2.86` | `128 B`-aligned per-worker state queues (`WorkerQueue`) with level-ordered work stealing + adaptive 32-state batch `trace` and queue commits (`3,592` involuntary ctx switches vs `38,505` in Seed, `-91%`) |
| **H9** | `d6bbf168...` | **Frontier** | **`171.62`** | **`38.51`** | **`12.14`** | **`38.96`** (`40.88` med) | **`16.22`** (`17.03` med, `0.04 s` sys) | **`2.05`** (`2.20` med) | Unshare `StateMut` on work-stealing + unshare `Action.con` (`Context::unshared_copy`) per worker + borrow `&action.con` when `substs.is_empty()` + batch `generated`/`distinct` in `commit_batch` (**`98.8%` 8-core cycle efficiency vs 1W!**) |

*\*Note: In interleaved 8-worker runs inside the sandbox (`base, h6, h7, h8, h8, h7, h6, base`), `Base` ran at `7.27 s` wall / `57.20 s` CPU (`0.34 s` sys) / `137.34B` cycles / `38,505` involuntary context switches, while `H8` ran at `2.86 s` wall (`-60.7%`) / `22.59 s` CPU (`0.05 s` sys, `-85%` sys) / `54.25B` cycles (`-60.5%`) / `3,592` involuntary context switches (`-91%`) / `126.8 MB` RSS.*

## Parity Verification

- `-workers 1` normalized output MD5: `a5873b981361887050cf2b804d6c18a3` (0 diff lines against `v0.3.0`).
- `cargo test -p tla-cli --test pool`: green (`1, 2, 4, 8` workers match state counts, depth, and fault traces).
- `cargo fmt --all --check`: green.
- `cargo clippy --workspace --all-targets -- -D warnings`: green.
- `cargo test --workspace`: green.
- PlusCal rulers (`pcal-port`, `pcal-labels`, `pcal-ast-raw`, `pcal-gen`, `pcal-crc`): 5/5 green.

## Remaining Architectural Opportunity

1. Unshare or arena-allocate `StateMut` variables across sibling states (`UNCHANGED`) when crossing worker threads via work-stealing.
