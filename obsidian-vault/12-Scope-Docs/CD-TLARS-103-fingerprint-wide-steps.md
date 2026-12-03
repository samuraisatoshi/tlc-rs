---
card: CD-TLARS-103
date: "2026-12-01"
epic: EP-TLARS-PERF2
sprint: SP-TLARS-081
status: validated
---
# CD-TLARS-103: the fingerprint steps several bytes at a time

Card CD-TLARS-103, cardtask T01, sprint SP-TLARS-081, branch `sprint/SP-TLARS-081`. Files: `tla-value/src/fp64.rs`, `tla-value/src/fingerprint.rs`.

## Problem
The fingerprint ran one table step per byte, about 2.3 ns per byte. Each byte depends on the previous one, so a state of about 556 bytes (MCLamportMutex) is a chain of dependent table loads. The fingerprint was 11.5% of CPU.

## Rule used
The FP64 step is linear over GF(2). For `n` bytes `x` (low byte first), one step is:

`out = (fp >> 8n) ^ XOR_{i<n} tables[n-1-i][((fp ^ x) >> 8i) & 0xff]`

`tables[0]` is `ByteModTable_7`. `tables[k]` is `tables[0]` followed by `k` zero-byte steps. `Fp64` holds 8 tables (16 KiB).

## What changed
- `Fp64::extend_int` (4 bytes), `extend_long` (8 bytes) and `extend_str` (8 characters at a time) use the wide step.
- New `extend_byte_int` (a kind byte and an int, 5 bytes) and `extend_bytes` (8 bytes per step).
- `fingerprint.rs` calls `extend_byte_int` at the 11 sites where a kind byte and an int follow each other. The signatures that thread the fingerprint did not change, so `tla-eval` and `tla-check` are untouched.
- The byte path (`extend_byte`) stays. It is the reference of the tests.

## Evidence
- Differential tests (in `fp64.rs`): every length 0 to 64 after 16 prefix states, 4000 random inputs up to 4 KiB, 20,000 random int, long and kind+int cases, strings of length 0 to 40, the empty input.
- Mutation check: a wrong table index fails 5 of 10 `fp64` tests.
- `cargo test --workspace`: 1167 passed, 0 failed. Clippy clean. `cargo fmt --all --check` exit 0.
- Paired A/B against the `v0.1.22` PGO build, MCLamportMutex, one worker, 5 interleaved repetitions: CPU median 19.75 s to 18.04 s (0.913x), minimum 19.54 s to 17.85 s (0.914x), noise floor 1.6%. Distinct 724274, depth 61, output equal to the jar.

## Limits
- The window was not quiet (load 4.4 to 37.7, foreign processes up to 53% CPU). The pair shares the interference. Absolute times are noisy.
- The gain is 8.7%, as predicted (about 8%). A fused call for the string header and a buffered accumulator could give more; they are not done here.
- Origin of the idea: the packed-state spike (context note ca0d6afd and e5c69c6d). The spike reached 4.8x on the table steps with 8-byte steps.
