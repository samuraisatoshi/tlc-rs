//! Tabelas de chave inteira (números de nó e nomes internados) com um hash multiplicativo no lugar do SipHash, que protege contra chaves escolhidas por um atacante e aqui só custa tempo: as chaves são números que o próprio programa dá.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// A constante do hash multiplicativo de Fibonacci para 64 bits.
const MULTIPLIER: u64 = 0x517c_c1b7_2722_0a95;

/// O hash de uma chave inteira: um passo de rotação e multiplicação por inteiro escrito.
#[derive(Default, Clone, Copy)]
pub struct IdHasher(u64);

impl IdHasher {
    #[inline]
    fn add(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(MULTIPLIER);
    }
}

impl Hasher for IdHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.add(u64::from(*byte));
        }
    }

    #[inline]
    fn write_u32(&mut self, value: u32) {
        self.add(u64::from(value));
    }

    #[inline]
    fn write_u64(&mut self, value: u64) {
        self.add(value);
    }

    #[inline]
    fn write_usize(&mut self, value: usize) {
        self.add(value as u64);
    }
}

/// Uma `HashMap` com o hash acima.
pub type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<IdHasher>>;

/// Uma tabela de chave `Nid` (ou outro número pequeno) em vetor: o número do nó é o índice, e só o
/// que passa do tamanho inicial vai para uma `FastMap`. A leitura é um índice, sem hash.
pub struct DenseMap<V> {
    dense: Vec<Option<V>>,
    sparse: FastMap<u32, V>,
}

impl<V: Clone> DenseMap<V> {
    /// Uma tabela com espaço para as chaves de 0 a `capacity - 1`.
    pub fn with_capacity(capacity: usize) -> DenseMap<V> {
        DenseMap {
            dense: (0..capacity).map(|_| None).collect(),
            sparse: FastMap::default(),
        }
    }

    #[inline]
    pub fn get(&self, key: u32) -> Option<V> {
        match self.dense.get(key as usize) {
            Some(slot) => slot.clone(),
            None => self.sparse.get(&key).cloned(),
        }
    }

    pub fn insert(&mut self, key: u32, value: V) {
        match self.dense.get_mut(key as usize) {
            Some(slot) => *slot = Some(value),
            None => {
                self.sparse.insert(key, value);
            }
        }
    }

    pub fn remove(&mut self, key: u32) {
        match self.dense.get_mut(key as usize) {
            Some(slot) => *slot = None,
            None => {
                self.sparse.remove(&key);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_behaves_like_a_hash_map_for_integer_keys() {
        let mut map: FastMap<u32, u32> = FastMap::default();
        for key in 0..10_000u32 {
            map.insert(key, key * 2);
        }
        assert_eq!(map.len(), 10_000);
        assert!((0..10_000u32).all(|key| map.get(&key) == Some(&(key * 2))));
        assert_eq!(map.get(&10_000), None);
        map.remove(&7);
        assert_eq!(map.get(&7), None);
        assert_eq!(map.len(), 9_999);
    }

    #[test]
    fn the_dense_map_reads_writes_and_removes_inside_and_outside_its_capacity() {
        let mut map: DenseMap<&str> = DenseMap::with_capacity(4);
        assert_eq!(map.get(2), None);
        map.insert(2, "dentro");
        map.insert(1_000_000, "fora");
        assert_eq!(
            (map.get(2), map.get(1_000_000)),
            (Some("dentro"), Some("fora"))
        );
        map.insert(2, "outro");
        assert_eq!(map.get(2), Some("outro"));
        map.remove(2);
        map.remove(1_000_000);
        assert_eq!((map.get(2), map.get(1_000_000)), (None, None));
    }

    #[test]
    fn nearby_keys_do_not_all_land_in_the_same_bucket() {
        let hash = |key: u32| {
            let mut hasher = IdHasher::default();
            hasher.write_u32(key);
            hasher.finish()
        };
        let top: std::collections::HashSet<u64> = (0..256u32).map(|key| hash(key) >> 57).collect();
        assert!(top.len() > 64, "os bits altos variam: {}", top.len());
    }
}
