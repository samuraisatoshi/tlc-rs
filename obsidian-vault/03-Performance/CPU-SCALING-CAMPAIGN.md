---
title: Multi-Core CPU Scaling Ledger
project: tlc-rs
version: v0.2.0
updated: 2026-12-08
---

# Multi-Core CPU Scaling Ledger (`Seed` to `H9`)

Hardware-counter benchmarks measure every multi-core `tlc-rs` optimization trial against the initial sequential/parallel port baseline.
Four lower-is-better metrics govern selection: `1W Inst`, `8W Cycles`, `8W CPU`, and `8W Wall`.
The benchmark runs `MCLamportMutex` (`724,274` distinct states, `2,729,079` generated) with `-fp 0 -seed 1` at `1` and `8` workers.

## 1. Seed Baseline (`Seed`)

- **Variant**: `b627ee3725e75c9e9b46ccaa5cb49aaac7b15b170c3976b663d9dab3241cc5b9`.
- **1 worker**: `20.77 s` wall, `20.67 s` user CPU, `276.57 B` instructions, `69.31 B` cycles.
- **8 workers**: `5.88 s` wall (`5.84 s` min), `45.84 s` total CPU, `277.07 B` instructions, `148.07 B` cycles.

## 2. Hypothesis Ledger (`Seed` to `H9`)

| Stage | Variant | Status | 1W Inst (`B`) | 1W Cycles (`B`) | 1W CPU (`s`) | 8W Cycles (`B`) | 8W CPU (`s`) | 8W Wall (`s`) | Architectural Change |
|---|---|---|---:|---:|---:|---:|---:|---:|---|
| **Seed** | `b627ee37...` | Superseded | `276.57` | `69.31` | `20.67` | `148.07` | `45.84` | `5.88` | Baseline `Seed` |
| **H1** | `3ed6e36b...` | Superseded | `262.34` | `64.74` | `19.26` | `141.66` | `44.21` | `5.72` | Borrow `Tuple.elems`, `SetEnum::with_elem`, in-place domain equality |
| **H2** | `4517c0b2...` | **Rejected** | `261.96` | `64.70` | `19.24` | `140.48` | `44.62` | `5.80` | Unconditional `32`-state delayed `enqueue_all` starved workers (`+0.27 s` wall, `+8 MB` RSS) |
| **H3** | `9b8571a1...` | Superseded | `216.67` | `51.04` | `15.29` | `97.49` | `30.80` | `4.10` | Stack 1/2-var quantifiers (`range_quant.rs`), borrowed `lookup_ref`, `FastOp::DotDot`, reuse `s1` |
| **H4** | `7a1ed660...` | Superseded | `183.11` | `40.66` | `12.14` | `87.39` | `26.99` | `3.52` | Stack `NextActs` (`40 B` `Copy`), `eval_borrowed` + `select_ref`, `enqueue_and_finish` |
| **H5** | `9d726e68...` | Superseded | `184.20` | `40.24` | `16.79` | `66.37` | `27.63` | `3.59` | Inline `8 B` `Copy` `ModelValue`, `Tool::worker_copy`, `SharedList` split above `256` refs |
| **H6** | `224d005f...` | Superseded | `172.31` | `38.51` | `12.10` | `66.38` | `27.64` | `3.60` | `Fp64::extend_ascii_str` `8 B` step, `fingerprint_plain`, `NodeInfo` slots, 1/2-level `EXCEPT` |
| **H7** | `3529d1c8...` | Superseded | `172.31` | `38.51` | `12.14` | `65.73` | `27.38` | `3.47` | `64` lock-free `AtomicFpShard` shards (`fp >> 58`) and parallel worker sort (`127.0 MB` RSS) |
| **H8** | `820cc186...` | Superseded | `172.06` | `38.51` | `12.14` | `54.25` | `22.59` | `2.86` | `128 B`-aligned `WorkerQueue` with level-ordered stealing (`3,592` vs `38,505` context switches) |
| **H9** | `d6bbf168...` | **Frontier** | **`171.62`** | **`38.51`** | **`12.14`** | **`38.96`** | **`16.22`** | **`2.05`** | Unshare `StateMut` on steal, unshare `Action.con`, borrow `&action.con`, batch counters (`98.8%` cycle efficiency) |

## 3. Parity Gates Verified on Frontier (`H9` / `v0.1.0`)

- `-workers 1` normalized output MD5 equals `a5873b981361887050cf2b804d6c18a3` (`0` diff lines against `Seed`).
- `cargo test -p tla-cli --test pool` passes across `1, 2, 4, 8` workers.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` exit `0`.
- All `5` PlusCal golden rulers (`pcal-port`, `pcal-labels`, `pcal-ast-raw`, `pcal-gen`, `pcal-crc`) pass `5 / 5`.

## 4. Subsequent `v0.2.0` Multi-Ten-Million-State Frontier

- `v0.2.0` extended `H9` with `1,024`-shard `2`-choice `AtomicFpShard`, bounded `SlabQueue` + `SchemaBook` + `pread`/`pwrite` spill, positional `u64` bitmask/`LET`/`StateIr`, and CoW `EXCEPT` (see [`PERFORMANCE-CENSUS.md`](PERFORMANCE-CENSUS.md)).
