---
tags:
    - architecture
    - store
    - hexagonal
    - performance
title: Frontier Store Architecture
---
# Frontier Store Architecture

## 1. Bounded Context

The Frontier Store bounded context (`tla-check/src/store`) stores unexpanded BFS states in RAM slabs and spills overflow slabs to disk.
All modules use zero external crates and stay at `LOC <= 540`.

## 2. Hexagonal Structure

| Layer | Module | Responsibility |
|---|---|---|
| Composition Root | `mod.rs` | Wire `SlabQueue` with `SegmentedSpillStore<Lz4BlockCodec, ProcessDiskMeter>`. |
| Domain Ports | `spill_port.rs` | Define `EncodedSlab`, `DiskSlabHandle`, `SpillError`, `RamSlabBudget`, `BlockCompressor`, `DiskMeter`, `SpillStore`. |
| Domain Wire | `wire.rs` | Encode and decode LEB128 varints, zigzag `i32`, and compact 1-byte value tags. |
| Domain Cache | `schema_cache.rs` | Intern record field schemas, function domains, and `ModelValue` atoms in thread-local caches. |
| Domain Encoder | `state_codec.rs` | Serialize states into compact slab bytes and scan `loc` offsets without full decoding. |
| Domain Decoder | `state_decode.rs` | Deserialize compact slab bytes back into `StateMut` batches using `EncodedSlab.level`. |
| Domain Aggregate | `slab_queue.rs` | Maintain FIFO BFS ordering across hot entries, RAM slabs, and the `SpillStore` port. |
| Compression Adapter | `lz4_block.rs` | Implement `BlockCompressor` using pure-Rust safe LZ4 raw block compression. |
| Disk Adapter | `slab_spill.rs` | Implement `SpillStore` over disposable 32 MiB sequential segments with `DiskMeter` accounting. |

## 3. Compact Wire Format

1. Hoist `level` to `EncodedSlab` because every record in one slab shares the same BFS level.
2. Frame each state record with `payload_len: var_u32`, `loc: var_u64`, `fp: u64`, `num_vars: var_u32`, and slot values.
3. Encode frequent TLA+ values as 1-byte inline tags:
   - `0x80..=0xBF`: integers `-16..=47`
   - `0xC0..=0xC7`: tuples of length `0..=7`
   - `0xC8..=0xCF`: normalized sets of length `0..=7`
   - `0xD0..=0xD7`: interned record schemas `0..=7`
   - `0xD8..=0xDF`: interned function domain schemas `0..=7`
   - `0xE0..=0xFF`: interned `ModelValue` atoms `0..=31`

## 4. Segmented Disk Spill and Quota Metering

1. Compress each spilled slab with `Lz4BlockCodec` when output is smaller than `93.75%` of raw length.
2. Call `DiskMeter::admit` before writing any bytes to disk.
3. Keep the slab in `ram_tail` when `SpillError::DiskLimitExceeded` occurs so FIFO order stays intact while workers stop.
4. Append slabs sequentially into unlinked 32 MiB segment files with zero slot padding and zero oversized-slab leaks.
5. Reclaim drained front segments immediately on `read_slab` and truncate a sole drained segment to `0` bytes.
6. Call `DiskMeter::release` inside `SpillSegment::drop` and `SpillSegment::reset` so metered bytes stay exact.
