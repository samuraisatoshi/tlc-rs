//! Os pedaços da biblioteca de Java cuja ordem de iteração a análise semântica deixa escapar: o
//! `String.hashCode` e a `Hashtable`, que o SANY usa para o contexto de cada módulo. As listas de
//! constantes e variáveis de um módulo saem na ordem da `Hashtable`, e o exportador XML as
//! escreve nessa ordem; reproduzi-la é parte da paridade.
//!
//! Derivado de `java.util.Hashtable` (OpenJDK) e do uso que `tla2sany/semantic/Context.java` do
//! TLA+ Tools, tag v1.7.4 (commit 5a47802b), faz dela. Licença MIT do original: veja NOTICE.

/// `String.hashCode()`: a soma polinomial base 31 sobre as unidades UTF-16.
pub fn string_hash(text: &str) -> i32 {
    text.encode_utf16().fold(0i32, |hash, unit| {
        hash.wrapping_mul(31).wrapping_add(i32::from(unit))
    })
}

/// Uma chave de `JavaHashtable`: o `hashCode()` e a igualdade de Java.
pub trait JavaKey: Clone + PartialEq {
    fn java_hash(&self) -> i32;
}

#[derive(Debug, Clone)]
struct Entry<K, V> {
    hash: i32,
    key: K,
    value: V,
}

/// `java.util.Hashtable` com capacidade inicial 11 e fator de carga 0,75: o encadeamento por
/// balde, a inserção na cabeça da cadeia, o `rehash` para `2n + 1` (que inverte cada cadeia) e a
/// enumeração do último balde para o primeiro.
#[derive(Debug, Clone)]
pub struct JavaHashtable<K, V> {
    /// Cada balde é a cadeia, da cabeça para a cauda.
    buckets: Vec<Vec<Entry<K, V>>>,
    count: usize,
    threshold: usize,
}

const INITIAL_CAPACITY: usize = 11;
const LOAD_FACTOR: f64 = 0.75;

impl<K: JavaKey, V> Default for JavaHashtable<K, V> {
    fn default() -> Self {
        JavaHashtable::new()
    }
}

impl<K: JavaKey, V> JavaHashtable<K, V> {
    pub fn new() -> Self {
        JavaHashtable {
            buckets: (0..INITIAL_CAPACITY).map(|_| Vec::new()).collect(),
            count: 0,
            threshold: (INITIAL_CAPACITY as f64 * LOAD_FACTOR) as usize,
        }
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    fn index_of(&self, hash: i32) -> usize {
        (hash & 0x7FFF_FFFF) as usize % self.buckets.len()
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        let hash = key.java_hash();
        self.buckets[self.index_of(hash)]
            .iter()
            .find(|entry| entry.hash == hash && entry.key == *key)
            .map(|entry| &entry.value)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    /// `put`: troca o valor de uma chave que já existe (a posição não muda) ou insere na cabeça.
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        let hash = key.java_hash();
        let index = self.index_of(hash);
        if let Some(entry) = self.buckets[index]
            .iter_mut()
            .find(|entry| entry.hash == hash && entry.key == key)
        {
            return Some(std::mem::replace(&mut entry.value, value));
        }
        if self.count >= self.threshold {
            self.rehash();
        }
        let index = self.index_of(hash);
        self.buckets[index].insert(0, Entry { hash, key, value });
        self.count += 1;
        None
    }

    fn rehash(&mut self) {
        let new_capacity = self.buckets.len() * 2 + 1;
        let mut new_buckets: Vec<Vec<Entry<K, V>>> =
            (0..new_capacity).map(|_| Vec::new()).collect();
        let old = std::mem::take(&mut self.buckets);
        for chain in old.into_iter().rev() {
            for entry in chain {
                let index = (entry.hash & 0x7FFF_FFFF) as usize % new_capacity;
                new_buckets[index].insert(0, entry);
            }
        }
        self.buckets = new_buckets;
        self.threshold = (new_capacity as f64 * LOAD_FACTOR) as usize;
    }

    /// `elements()`: os valores na ordem de enumeração de Java.
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.buckets
            .iter()
            .rev()
            .flat_map(|chain| chain.iter().map(|entry| &entry.value))
    }

    /// `keys()`: as chaves na ordem de enumeração de Java.
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.buckets
            .iter()
            .rev()
            .flat_map(|chain| chain.iter().map(|entry| &entry.key))
    }
}

impl JavaKey for String {
    fn java_hash(&self) -> i32 {
        string_hash(self)
    }
}

/// `UniqueString.hashCode()` é o `String.hashCode()` do texto.
impl JavaKey for std::sync::Arc<str> {
    fn java_hash(&self) -> i32 {
        string_hash(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_string_hash_is_the_one_of_java() {
        assert_eq!(string_hash(""), 0);
        assert_eq!(string_hash("a"), 97);
        assert_eq!(string_hash("hello"), 99_162_322);
        assert_eq!(
            string_hash("The quick brown fox jumps over the lazy dog"),
            -609_428_141
        );
        assert_eq!(string_hash("\\in"), 91_777);
    }

    #[test]
    fn enumeration_goes_from_the_last_bucket_to_the_first() {
        let mut table: JavaHashtable<String, i32> = JavaHashtable::new();
        // hashes 97, 98, 99 caem nos baldes 9, 10 e 0 (módulo 11)
        for (i, name) in ["a", "b", "c"].iter().enumerate() {
            table.put((*name).to_string(), i as i32);
        }
        let order: Vec<&String> = table.keys().collect();
        assert_eq!(order, ["b", "a", "c"]);
    }

    #[test]
    fn the_order_after_several_rehashes_is_the_one_of_java() {
        let mut table: JavaHashtable<String, usize> = JavaHashtable::new();
        for i in 0..40 {
            table.put(format!("key{i}"), i);
        }
        // Ordem medida com java.util.Hashtable (JDK 27): capacidades 11, 23 e 47.
        let expected = "key31,key30,key9,key8,key7,key6,key5,key4,key3,key2,key1,key0,key29,key28,key27,\
            key26,key25,key24,key23,key22,key21,key20,key19,key18,key17,key16,key15,key14,key13,key12,\
            key11,key10,key39,key38,key37,key36,key35,key34,key33,key32";
        let order: Vec<&str> = table.keys().map(String::as_str).collect();
        assert_eq!(order.join(","), expected);
    }

    #[test]
    fn operator_names_come_out_in_the_order_of_java() {
        let mut table: JavaHashtable<String, ()> = JavaHashtable::new();
        for key in [
            "Nat", "+", "-", "*", "^", "<", ">", "\\leq", "\\geq", "%", "\\div", "..", "x", "y",
            "Init", "Next", "TypeOK", "Spec",
        ] {
            table.put(key.to_string(), ());
        }
        let order: Vec<&str> = table.keys().map(String::as_str).collect();
        assert_eq!(
            order.join("|"),
            "-|+|*|%|\\div|y|\\leq|x|Spec|\\geq|..|>|TypeOK|Nat|<|Next|^|Init"
        );
    }

    #[test]
    fn putting_an_existing_key_replaces_the_value_in_place() {
        let mut table: JavaHashtable<String, i32> = JavaHashtable::new();
        table.put("x".to_string(), 1);
        assert_eq!(table.put("x".to_string(), 2), Some(1));
        assert_eq!(table.len(), 1);
        assert_eq!(table.get(&"x".to_string()), Some(&2));
    }
}
