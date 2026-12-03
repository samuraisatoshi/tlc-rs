//! `FPSet`: o conjunto das impressões digitais dos estados vistos.

// A impressão inteira, com o bit mais alto, é a chave do estado. O jar usa `MultiFPSet` com
// `fpBits = 1` (`FPSetConfiguration.java:17`): o bit mais alto escolhe um de dois conjuntos
// aninhados, e cada um guarda `fp & 0x7FFF...` (`MultiFPSet.java:109`). Duas impressões que só
// diferem nesse bit são, portanto, dois estados, e a distância mínima de `checkFPs` é medida
// dentro de cada conjunto (CD-TLARS-109).
const INITIAL_CAPACITY: usize = 16;
const HASH_MULTIPLIER: u64 = 0x9E37_79B1_85EB_CA87;

#[derive(Debug)]
pub struct FingerprintSet {
    slots: Vec<u64>,
    used: Vec<u64>,
    len: usize,
}

impl Default for FingerprintSet {
    fn default() -> Self {
        FingerprintSet {
            slots: vec![0; INITIAL_CAPACITY],
            used: vec![0; INITIAL_CAPACITY.div_ceil(64)],
            len: 0,
        }
    }
}

impl FingerprintSet {
    pub fn new() -> FingerprintSet {
        FingerprintSet::default()
    }

    /// `FPSet.put`: devolve `true` se a impressão já estava no conjunto (estado visto); senão a
    /// insere e devolve `false`.
    pub fn put(&mut self, fingerprint: u64) -> bool {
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
