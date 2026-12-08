use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use super::fingerprints::{FingerprintSet, PARALLEL_FP_SHIFT};

const HASH_MIX1_L0: u64 = 0x9E37_79B1_85EB_CA87;
const HASH_MIX2_L0: u64 = 0xD1B5_4A32_D192_ED03;
const SHARD_LEVEL0_CAP: usize = 4_096;
const BUCKET_WAYS: usize = 8;
const EXTRA_TIERS: usize = 4;
const EXTRA_CAPS: [usize; EXTRA_TIERS] = [16_384, 65_536, 262_144, 1_048_576];
const EXTRA_MIX1: [u64; EXTRA_TIERS] = [
    0xC2B2_AE3D_27D4_EB4F,
    0x85EB_CA77_C2B2_AE63,
    0x94D0_49BB_1331_11EB,
    0xD6E8_FEB8_6659_FD93,
];
const EXTRA_MIX2: [u64; EXTRA_TIERS] = [
    0x1656_67B1_9E37_79F9,
    0x27D4_EB2F_1656_67C5,
    0xBF58_476D_1CE4_E5B9,
    0xA5A3_5625_E3C1_9B4D,
];

struct FpTier {
    slots: Box<[AtomicU64]>,
    used_chunks: Box<[AtomicU64]>,
    mix1: u64,
    mix2: u64,
}

impl FpTier {
    fn new(cap: usize, mix1: u64, mix2: u64) -> FpTier {
        let slots = (0..cap)
            .map(|_| AtomicU64::new(0))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let chunk_words = cap.div_ceil(4096);
        let used_chunks = (0..chunk_words)
            .map(|_| AtomicU64::new(0))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        FpTier {
            slots,
            used_chunks,
            mix1,
            mix2,
        }
    }

    #[inline]
    fn probe_bucket(&self, base: usize, fingerprint: u64) -> Option<bool> {
        let group = &self.slots[base..base + BUCKET_WAYS];
        for (offset, atom) in group.iter().enumerate() {
            let cur = atom.load(Ordering::Acquire);
            if cur == fingerprint {
                return Some(true);
            }
            if cur == 0 {
                loop {
                    match atom.compare_exchange_weak(
                        0,
                        fingerprint,
                        Ordering::AcqRel,
                        Ordering::Acquire,
                    ) {
                        Ok(_) => {
                            let slot = base + offset;
                            let block = slot >> 6;
                            let word = &self.used_chunks[block >> 6];
                            let bit = 1u64 << (block & 63);
                            if (word.load(Ordering::Relaxed) & bit) == 0 {
                                word.fetch_or(bit, Ordering::Relaxed);
                            }
                            return Some(false);
                        }
                        Err(actual) if actual == fingerprint => return Some(true),
                        Err(0) => continue,
                        Err(_) => break,
                    }
                }
            }
        }
        None
    }

    #[inline]
    fn try_put(&self, fingerprint: u64) -> Option<bool> {
        let bucket_mask = (self.slots.len() - 1) & !(BUCKET_WAYS - 1);
        let folded = fingerprint ^ (fingerprint >> 32);
        let b1 = ((folded.wrapping_mul(self.mix1)) >> 32) as usize & bucket_mask;
        if let Some(res) = self.probe_bucket(b1, fingerprint) {
            return Some(res);
        }
        let b2 = ((folded.wrapping_mul(self.mix2)) >> 32) as usize & bucket_mask;
        if b2 != b1 {
            if let Some(res) = self.probe_bucket(b2, fingerprint) {
                return Some(res);
            }
        }
        None
    }

    fn collect_into(&self, all: &mut Vec<u64>) {
        let cap = self.slots.len();
        for (chunk_idx, chunk_atom) in self.used_chunks.iter().enumerate() {
            let mut mask = chunk_atom.load(Ordering::Relaxed);
            while mask != 0 {
                let bit = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                let base = ((chunk_idx << 6) | bit) << 6;
                let end = (base + 64).min(cap);
                for slot in &self.slots[base..end] {
                    let fp = slot.load(Ordering::Relaxed);
                    if fp != 0 {
                        all.push(fp);
                    }
                }
            }
        }
    }

    fn clear_memory(&mut self) {
        self.slots = Box::new([]);
        self.used_chunks = Box::new([]);
    }
}

pub struct AtomicFpShard {
    has_zero: AtomicBool,
    tier0: FpTier,
    extra: [OnceLock<FpTier>; EXTRA_TIERS],
    overflow: Mutex<FingerprintSet>,
    finalized: Mutex<(Vec<u64>, i64)>,
}

impl Default for AtomicFpShard {
    fn default() -> Self {
        Self::new()
    }
}

impl AtomicFpShard {
    pub fn new() -> AtomicFpShard {
        AtomicFpShard {
            has_zero: AtomicBool::new(false),
            tier0: FpTier::new(SHARD_LEVEL0_CAP, HASH_MIX1_L0, HASH_MIX2_L0),
            extra: [const { OnceLock::new() }; EXTRA_TIERS],
            overflow: Mutex::new(FingerprintSet::new()),
            finalized: Mutex::new((Vec::new(), i64::MAX)),
        }
    }

    #[inline]
    pub fn shard_index(fingerprint: u64) -> usize {
        (fingerprint >> PARALLEL_FP_SHIFT) as usize
    }

    #[inline]
    pub fn put(&self, fingerprint: u64) -> bool {
        if fingerprint == 0 {
            return self.has_zero.swap(true, Ordering::Relaxed);
        }
        if let Some(seen) = self.tier0.try_put(fingerprint) {
            return seen;
        }
        for (idx, slot) in self.extra.iter().enumerate() {
            let tier =
                slot.get_or_init(|| FpTier::new(EXTRA_CAPS[idx], EXTRA_MIX1[idx], EXTRA_MIX2[idx]));
            if let Some(seen) = tier.try_put(fingerprint) {
                return seen;
            }
        }
        self.overflow
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .put(fingerprint)
    }

    pub fn finalize(&self) {
        let mut all = Vec::new();
        if self.has_zero.load(Ordering::Relaxed) {
            all.push(0);
        }
        self.tier0.collect_into(&mut all);
        for slot in &self.extra {
            if let Some(tier) = slot.get() {
                tier.collect_into(&mut all);
            }
        }
        let overflow =
            std::mem::take(&mut *self.overflow.lock().unwrap_or_else(|e| e.into_inner()));
        if !overflow.is_empty() {
            all.extend(overflow.fingerprints());
        }
        all.sort_unstable();
        let min_dist = all
            .windows(2)
            .map(|pair| (pair[1] - pair[0]) as i64)
            .min()
            .unwrap_or(i64::MAX);
        *self.finalized.lock().unwrap_or_else(|e| e.into_inner()) = (all, min_dist);
    }

    pub fn finalize_and_free(&mut self) -> (Vec<u64>, i64) {
        let mut all = Vec::new();
        if self.has_zero.load(Ordering::Relaxed) {
            all.push(0);
        }
        self.tier0.collect_into(&mut all);
        self.tier0.clear_memory();
        for slot in &mut self.extra {
            if let Some(mut tier) = slot.take() {
                tier.collect_into(&mut all);
                tier.clear_memory();
            }
        }
        let overflow = std::mem::take(self.overflow.get_mut().unwrap_or_else(|e| e.into_inner()));
        if !overflow.is_empty() {
            all.extend(overflow.fingerprints());
        }
        all.sort_unstable();
        let min_dist = all
            .windows(2)
            .map(|pair| (pair[1] - pair[0]) as i64)
            .min()
            .unwrap_or(i64::MAX);
        (all, min_dist)
    }

    pub fn take_finalized(&self) -> (Vec<u64>, i64) {
        std::mem::replace(
            &mut *self.finalized.lock().unwrap_or_else(|e| e.into_inner()),
            (Vec::new(), i64::MAX),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    use super::*;

    #[test]
    fn concurrent_inserts_scale_across_lock_free_tiers_without_overflow_or_duplicates() {
        let shard = Arc::new(AtomicFpShard::new());
        let unseen = Arc::new(AtomicUsize::new(0));
        let total_distinct = 120_000u64;
        let mut handles = Vec::new();
        for tid in 0..4u64 {
            let shard = Arc::clone(&shard);
            let unseen = Arc::clone(&unseen);
            handles.push(std::thread::spawn(move || {
                let mut local_unseen = 0usize;
                for i in 0..total_distinct {
                    let key = ((i + tid * 30_000) % total_distinct)
                        .wrapping_mul(17)
                        .wrapping_add(1);
                    if !shard.put(key) {
                        local_unseen += 1;
                    }
                }
                unseen.fetch_add(local_unseen, Ordering::Relaxed);
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        assert_eq!(unseen.load(Ordering::Relaxed), total_distinct as usize);
        assert!(shard.overflow.lock().unwrap().is_empty());
        shard.finalize();
        let (sorted, _) = shard.take_finalized();
        assert_eq!(sorted.len(), total_distinct as usize);
    }
}
