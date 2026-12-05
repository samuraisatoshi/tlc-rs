//! `FPSet`: o conjunto das impressões digitais dos estados vistos.

// A impressão inteira, com o bit mais alto, é a chave do estado. O jar usa `MultiFPSet` com
// `fpBits = 1` (`FPSetConfiguration.java:17`): o bit mais alto escolhe um de dois conjuntos
// aninhados, e cada um guarda `fp & 0x7FFF...` (`MultiFPSet.java:109`). Duas impressões que só
// diferem nesse bit são, portanto, dois estados, e a distância mínima de `checkFPs` é medida
// dentro de cada conjunto (CD-TLARS-109).
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

const INITIAL_CAPACITY: usize = 16;
const HASH_MULTIPLIER: u64 = 0x9E37_79B1_85EB_CA87;
/// Quantos fragmentos ordenados por faixa (`fp >> 58`) a busca paralela usa.
pub const PARALLEL_FP_SHARDS: usize = 64;
const SHARD_LEVEL0_CAP: usize = 32_768;

#[derive(Debug)]
pub struct FingerprintSet {
    slots: Vec<u64>,
    used: Vec<u64>,
    len: usize,
    sorted_shards: Option<Vec<Vec<u64>>>,
    cached_min_distance: Option<i64>,
}

impl Default for FingerprintSet {
    fn default() -> Self {
        FingerprintSet {
            slots: vec![0; INITIAL_CAPACITY],
            used: vec![0; INITIAL_CAPACITY.div_ceil(64)],
            len: 0,
            sorted_shards: None,
            cached_min_distance: None,
        }
    }
}

impl FingerprintSet {
    pub fn new() -> FingerprintSet {
        FingerprintSet::default()
    }

    /// Constrói o conjunto a partir dos 64 fragmentos já ordenados por faixa (`fp >> 58`) e da
    /// menor distância já calculada em paralelo.
    pub fn from_sorted_shards(
        shards: Vec<Vec<u64>>,
        min_distance: i64,
        len: usize,
    ) -> FingerprintSet {
        FingerprintSet {
            slots: Vec::new(),
            used: Vec::new(),
            len,
            sorted_shards: Some(shards),
            cached_min_distance: Some(min_distance),
        }
    }

    fn materialize_shards(&mut self) {
        let Some(shards) = self.sorted_shards.take() else {
            return;
        };
        self.cached_min_distance = None;
        let needed = (self.len.saturating_mul(10) / 7)
            .max(INITIAL_CAPACITY)
            .next_power_of_two();
        self.slots = vec![0; needed];
        self.used = vec![0; needed.div_ceil(64)];
        for shard in shards {
            for fp in shard {
                let slot = self.find_slot(fp);
                self.slots[slot] = fp;
                self.mark_used(slot);
            }
        }
    }

    /// `FPSet.put`: devolve `true` se a impressão já estava no conjunto (estado visto); senão a
    /// insere e devolve `false`.
    pub fn put(&mut self, fingerprint: u64) -> bool {
        if self.sorted_shards.is_some() {
            self.materialize_shards();
        }
        let mut slot = self.find_slot(fingerprint);
        if self.used_at(slot) {
            return true;
        }
        if self.len * 10 >= self.slots.len() * 7 {
            self.grow();
            slot = self.find_slot(fingerprint);
        }
        self.slots[slot] = fingerprint;
        self.mark_used(slot);
        self.len += 1;
        false
    }

    /// `FPSet.contains`.
    pub fn contains(&self, fingerprint: u64) -> bool {
        if let Some(shards) = &self.sorted_shards {
            let idx = (fingerprint >> 58) as usize;
            return shards
                .get(idx)
                .is_some_and(|s| s.binary_search(&fingerprint).is_ok());
        }
        let slot = self.find_slot(fingerprint);
        self.used_at(slot)
    }

    /// `FPSet.size`: quantas impressões distintas o conjunto tem (os estados distintos).
    pub fn len(&self) -> usize {
        self.len
    }

    /// Todas as impressões guardadas, em ordem: o que um ponto de checagem grava para o conjunto
    /// voltar idêntico (`recover`).
    pub fn fingerprints(&self) -> Vec<u64> {
        if let Some(shards) = &self.sorted_shards {
            let mut all = Vec::with_capacity(self.len);
            for shard in shards {
                all.extend_from_slice(shard);
            }
            return all;
        }
        let mut all = Vec::with_capacity(self.len);
        for (slot, fingerprint) in self.slots.iter().enumerate() {
            if self.used_at(slot) {
                all.push(*fingerprint);
            }
        }
        all.sort_unstable();
        all
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// `MultiFPSet.checkFPs`: o mínimo, entre os conjuntos aninhados, da menor distância entre duas
    /// impressões vizinhas do conjunto (`MultiFPSet.java:156-166`). O conjunto de uma impressão é o
    /// seu bit mais alto; a distância é medida só dentro do grupo. Um conjunto com menos de duas
    /// impressões devolve `Long.MAX_VALUE`, e o mínimo também.
    pub fn min_distance(&self) -> i64 {
        if let Some(dist) = self.cached_min_distance {
            return dist;
        }
        let sorted = self.fingerprints();
        sorted
            .windows(2)
            .filter(|pair| (pair[0] ^ pair[1]) >> 63 == 0)
            .map(|pair| (pair[1] - pair[0]) as i64)
            .min()
            .unwrap_or(i64::MAX)
    }

    #[inline]
    fn find_slot(&self, fingerprint: u64) -> usize {
        let mask = self.slots.len() - 1;
        let mut slot = (fingerprint.wrapping_mul(HASH_MULTIPLIER) >> 32) as usize & mask;
        while self.used_at(slot) {
            if self.slots[slot] == fingerprint {
                break;
            }
            slot = (slot + 1) & mask;
        }
        slot
    }

    #[inline]
    fn used_at(&self, slot: usize) -> bool {
        self.used[slot / 64] & (1u64 << (slot % 64)) != 0
    }

    #[inline]
    fn mark_used(&mut self, slot: usize) {
        self.used[slot / 64] |= 1u64 << (slot % 64);
    }

    fn grow(&mut self) {
        let capacity = self.slots.len() * 2;
        let old_slots = std::mem::replace(&mut self.slots, vec![0; capacity]);
        let old_used = std::mem::replace(&mut self.used, vec![0; capacity.div_ceil(64)]);
        for (slot, fingerprint) in old_slots.into_iter().enumerate() {
            if old_used[slot / 64] & (1u64 << (slot % 64)) != 0 {
                let new_slot = self.find_slot(fingerprint);
                self.slots[new_slot] = fingerprint;
                self.mark_used(new_slot);
            }
        }
    }
}

/// Um fragmento lock-free (`AtomicU64`) para a faixa `(fp >> 58) == shard_idx` da busca paralela.
pub struct AtomicFpShard {
    has_zero: AtomicBool,
    level0: Box<[AtomicU64]>,
    used_chunks: [AtomicU64; 8],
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
        let level0 = (0..SHARD_LEVEL0_CAP)
            .map(|_| AtomicU64::new(0))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        AtomicFpShard {
            has_zero: AtomicBool::new(false),
            level0,
            used_chunks: [const { AtomicU64::new(0) }; 8],
            overflow: Mutex::new(FingerprintSet::new()),
            finalized: Mutex::new((Vec::new(), i64::MAX)),
        }
    }

    #[inline]
    pub fn shard_index(fingerprint: u64) -> usize {
        (fingerprint >> 58) as usize
    }

    /// Insere `fingerprint` sem trava na tabela aberta `level0` (até 64 sondagens lineares);
    /// devolve `true` se já estava presente.
    #[inline]
    pub fn put(&self, fingerprint: u64) -> bool {
        if fingerprint == 0 {
            return self.has_zero.swap(true, Ordering::Relaxed);
        }
        let mask = SHARD_LEVEL0_CAP - 1;
        let mut slot = ((fingerprint.wrapping_mul(HASH_MULTIPLIER)) >> 16) as usize & mask;
        for _ in 0..64 {
            let cur = self.level0[slot].load(Ordering::Relaxed);
            if cur == fingerprint {
                return true;
            }
            if cur == 0 {
                loop {
                    match self.level0[slot].compare_exchange_weak(
                        0,
                        fingerprint,
                        Ordering::Relaxed,
                        Ordering::Relaxed,
                    ) {
                        Ok(_) => {
                            let block = slot >> 6;
                            self.used_chunks[block >> 6]
                                .fetch_or(1u64 << (block & 63), Ordering::Relaxed);
                            return false;
                        }
                        Err(actual) if actual == fingerprint => return true,
                        Err(0) => continue,
                        Err(_) => break,
                    }
                }
            }
            slot = (slot + 1) & mask;
        }
        self.overflow
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .put(fingerprint)
    }

    /// Extrai, ordena e calcula a menor distância interna deste fragmento (executado em paralelo
    /// pelos workers no fim da busca).
    pub fn finalize(&self) {
        let mut all = Vec::new();
        if self.has_zero.load(Ordering::Relaxed) {
            all.push(0);
        }
        for (chunk_idx, chunk_atom) in self.used_chunks.iter().enumerate() {
            let mut mask = chunk_atom.load(Ordering::Relaxed);
            while mask != 0 {
                let bit = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                let base = ((chunk_idx << 6) | bit) << 6;
                for slot in &self.level0[base..base + 64] {
                    let fp = slot.load(Ordering::Relaxed);
                    if fp != 0 {
                        all.push(fp);
                    }
                }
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

    pub fn take_finalized(&self) -> (Vec<u64>, i64) {
        std::mem::replace(
            &mut *self.finalized.lock().unwrap_or_else(|e| e.into_inner()),
            (Vec::new(), i64::MAX),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_tells_whether_the_fingerprint_was_already_there_and_counts_the_distinct_ones() {
        let mut set = FingerprintSet::new();
        assert!(set.is_empty());
        assert!(!set.put(42), "a primeira vez não estava");
        assert!(set.put(42), "a segunda vez já estava");
        assert!(!set.put(7));
        assert_eq!(set.len(), 2);
        assert!(set.contains(42) && set.contains(7) && !set.contains(8));
    }

    #[test]
    fn two_fingerprints_that_differ_only_in_the_highest_bit_are_two_states() {
        // `MultiFPSet` (fpBits = 1) manda a impressão para o conjunto aninhado `fp >>> 63`; cada
        // conjunto guarda `fp & 0x7FFF...`. Impressões que só diferem no bit mais alto caem em
        // conjuntos diferentes: são dois estados (`MultiFPSet.java:109`, `:150-166`).
        let mut set = FingerprintSet::new();
        assert!(!set.put(1));
        assert!(
            !set.put(1 | (1 << 63)),
            "só o bit mais alto difere: outro conjunto"
        );
        assert!(set.contains(1) && set.contains(1 | (1 << 63)));
        assert_eq!(set.len(), 2);
        assert!(set.put(1 | (1 << 63)), "a segunda vez já estava");
        assert!(set.put(1));
        assert_eq!(set.len(), 2);
    }

    #[test]
    fn the_minimum_distance_is_taken_inside_each_highest_bit_group_never_across_them() {
        // `MultiFPSet.checkFPs` é o mínimo dos `checkFPs` dos conjuntos aninhados; cada um ordena
        // as suas impressões já sem o bit mais alto. 5 e (1<<63)+6 ficariam a distância 1 numa
        // lista só com a máscara: o jar não os compara.
        let mut set = FingerprintSet::new();
        let _ = set.put(5);
        let _ = set.put((1 << 63) + 6);
        assert_eq!(
            set.min_distance(),
            i64::MAX,
            "uma impressão por conjunto: nenhum par"
        );
        let _ = set.put(9);
        assert_eq!(
            set.min_distance(),
            4,
            "5 e 9, os dois no conjunto do bit zero"
        );
        let _ = set.put((1 << 63) + 7);
        assert_eq!(
            set.min_distance(),
            1,
            "(1<<63)+6 e (1<<63)+7, no outro conjunto"
        );
    }

    #[test]
    fn the_minimum_distance_is_the_smallest_gap_between_sorted_fingerprints() {
        let mut set = FingerprintSet::new();
        assert_eq!(set.min_distance(), i64::MAX, "sem impressões");
        let _ = set.put(100);
        assert_eq!(set.min_distance(), i64::MAX, "com uma só");
        for fp in [10, 130, 103] {
            let _ = set.put(fp);
        }
        assert_eq!(set.min_distance(), 3, "100 e 103");
    }

    #[test]
    fn zero_and_the_extremes_are_ordinary_fingerprints() {
        let mut set = FingerprintSet::new();
        for fp in [0, u64::MAX, u64::MAX >> 1] {
            let _ = set.put(fp);
        }
        // `u64::MAX` e `u64::MAX >> 1` só diferem no bit mais alto: o jar os manda para dois
        // conjuntos aninhados, então são dois estados.
        assert_eq!(set.len(), 3);
        assert!(set.contains(0) && set.contains(u64::MAX) && set.contains(u64::MAX >> 1));
    }

    #[test]
    fn sequential_fingerprints_survive_many_collisions() {
        let mut set = FingerprintSet::new();
        for fingerprint in 0..100_000 {
            assert!(!set.put(fingerprint));
        }
        assert_eq!(set.len(), 100_000);
        for fingerprint in 0..100_000 {
            assert!(set.contains(fingerprint));
            assert!(set.put(fingerprint));
        }
        assert_eq!(set.len(), 100_000);
    }

    #[test]
    fn growth_doubles_the_capacity_and_preserves_every_entry() {
        let mut set = FingerprintSet::new();
        assert_eq!(set.slots.len(), INITIAL_CAPACITY);
        for fingerprint in 0..12 {
            assert!(!set.put(fingerprint));
        }
        assert_eq!(set.slots.len(), INITIAL_CAPACITY);
        assert!(!set.put(12));
        assert_eq!(set.slots.len(), INITIAL_CAPACITY * 2);
        for fingerprint in 0..13 {
            assert!(set.contains(fingerprint));
        }
        assert_eq!(set.len(), 13);
    }
}
