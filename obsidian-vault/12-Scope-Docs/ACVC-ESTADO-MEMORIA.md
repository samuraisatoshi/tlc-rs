---
title: ACVC campaign estado-memoria
card: CD-TLARS-112
status: implemented
updated: 2026-12-03
---

# ACVC campaign `estado-memoria`

Metric: `rss_mb`, lower is better. Load: `MCLamportMutex`, `-workers 1 -fp 0 -seed 1`, 724 274
distinct states.

## Seed

Variant `2975323a…`, tree of `v0.1.27`, 4990 files. **Score 107 MB.** On the frontier.

Claim: the peak RSS is dominated by per-state bookkeeping, so a denser representation of state values
cuts it.

## Variant A: denser state values — dead by construction

`Value = 16 bytes`, `Option<Value> = 16 bytes`, `Arc<u8> = 8 bytes`.

`Option<Value>` uses the niche: `Value` has fieldless variants, so the spare discriminant values hold
the `None`. Replacing `Option<Value>` with a bitmask and a bare slice saves **zero bytes** per
variable. The idea cannot pay, and it was never built.

Command: a scratch crate with `tla-value` as a path dependency, printing `size_of` for both.

## Variant B: bounded free lists — measured and rejected

Variant `0fa9a323…`, tree `9423…`, one file changed (`tla-cli/src/allocator.rs`): one object per
system call instead of carving a 32 KiB chunk, and at most 256 free blocks per class per thread, the
rest returned to the system.

| Run | RSS | CPU |
|---|---|---|
| 1 | 104 MB | 23,01 s |
| 2 | 105 MB | 23,28 s |
| Seed | 107 MB | 20,35 s |

**2,3% less memory for 13% more CPU.** Rejected in the graph with that motive. The 15% criterion was
written before the measurement.

## What the arithmetic still does not explain

| Structure | Account | MB |
|---|---|---|
| Trace, 32 B per state, 724 274 states | `f8 + Option<usize> + u32` | ~23 |
| Seen-set, one u64 per state plus control | ~25 | |
| Queue, frontier only | small | |
| **Attributed** | | **~50** |
| Measured | | 107 |
| **Unattributed** | | **~57** |

The next hypothesis needs an instrument, not a guess: the port already counts live bytes in
`tla-cli/src/allocator.rs` (`live_bytes`), but nothing prints it. A peak-live-bytes report turns the
attribution into a measurement.

## Housekeeping

`.acvc/` joins `.gitignore`: the store is local, like `.acvc-workspace` and `.acvc-index`, which were
already ignored.
