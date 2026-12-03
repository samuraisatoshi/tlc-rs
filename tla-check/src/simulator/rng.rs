//! O gerador do simulador: o `RandomGenerator` do jar, que é o `java.util.Random` com o contador
//! `aril` e o sorteio de um primo, mais a semente de cada worker.
//!
//! Derivado de `tlc2/util/RandomGenerator.java` e `tlc2/tool/SimulationWorker.java` do TLA+ Tools,
//! tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use tla_eval::modules::JavaRandom;

use super::primes::PRIMES;

/// `tlc2.util.RandomGenerator`: o `java.util.Random` com o contador de `nextDouble` (o `aril` que a
/// linha de fim imprime) e o sorteio do primo que percorre as ações.
pub struct SimulationRandom {
    rng: JavaRandom,
    aril: i64,
}

impl SimulationRandom {
    /// `new RandomGenerator(seed)`.
    pub fn new(seed: i64) -> SimulationRandom {
        SimulationRandom {
            rng: JavaRandom::new(seed),
            aril: 0,
        }
    }

    /// `RandomGenerator.setSeed(seed, cnt)`: a semente avançada `cnt` sorteios (`-aril`).
    pub fn seeded(seed: i64, aril: i64) -> SimulationRandom {
        let mut random = SimulationRandom::new(seed);
        for _ in 0..aril {
            random.next_double();
        }
        random
    }

    /// `RandomGenerator.getAril`.
    pub fn aril(&self) -> i64 {
        self.aril
    }

    /// `RandomGenerator.nextDouble`: avança o contador.
    pub fn next_double(&mut self) -> f64 {
        self.aril += 1;
        self.rng.next_double()
    }

    /// `RandomGenerator.nextLong`: a semente do worker (não conta no `aril`).
    pub fn next_long(&mut self) -> i64 {
        self.rng.next_long()
    }

    /// `RandomGenerator.nextPrime`: o primo do passo entre as ações.
    pub fn next_prime(&mut self) -> i32 {
        let length = PRIMES.len();
        let mut index = length;
        while index == length {
            index = (self.next_double() * length as f64).floor() as usize;
        }
        PRIMES[index]
    }
}

/// `(int) Math.floor(rng.nextDouble() * len)`: o índice sorteado em `randomState` e em
/// `randomNextStates`.
pub fn pick_index(random: &mut SimulationRandom, length: usize) -> usize {
    (random.next_double() * length as f64).floor() as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Os valores medidos no jar (`jshell` com o `tla2tools.jar` pinado, classe
    /// `tlc2.util.RandomGenerator`): a semente 1 é a mesma do caso dirigido.
    #[test]
    fn the_generator_repeats_the_jar_for_the_same_seed() {
        let mut random = SimulationRandom::new(1);
        assert_eq!(random.next_double(), 0.7308781907032909);
        assert_eq!(random.next_double(), 0.41008081149220166);
        assert_eq!(random.next_double(), 0.20771484130971707);
        assert_eq!(random.next_long(), 6137546356583794141);
        assert_eq!(random.aril(), 3, "só nextDouble conta no aril");

        // O worker do simulador recebe o primeiro `nextLong` do gerador da linha: com `-seed 1`,
        // esse é o valor que o jar usa (e o traço que ele gera prova).
        let mut outer = SimulationRandom::new(1);
        assert_eq!(outer.next_long(), -4964420948893066024);
        assert_eq!(outer.aril(), 0, "nextLong não conta no aril");
    }

    /// `setSeed(seed, cnt)` avança `cnt` sorteios, e o `aril` impresso é esse `cnt`.
    #[test]
    fn the_aril_adjustment_advances_the_stream() {
        let mut plain = SimulationRandom::new(99);
        let mut adjusted = SimulationRandom::seeded(99, 3);
        assert_eq!(adjusted.aril(), 3);
        for _ in 0..3 {
            plain.next_double();
        }
        assert_eq!(plain.next_double(), adjusted.next_double());
    }

    /// Medido no jar: `new RandomGenerator(7).nextPrime()` dá 1290631 e conta um `nextDouble`.
    #[test]
    fn the_prime_step_comes_from_the_table_and_counts_one_draw() {
        let mut random = SimulationRandom::new(7);
        assert_eq!(random.next_prime(), 1290631);
        assert_eq!(random.aril(), 1);
        assert_eq!(PRIMES.len(), 1341);
        assert_eq!((PRIMES[0], PRIMES[1340]), (1277011, 1295953));
    }

    #[test]
    fn the_picked_index_stays_inside_the_length() {
        let mut random = SimulationRandom::new(1);
        for length in 1..5 {
            for _ in 0..20 {
                assert!(pick_index(&mut random, length) < length);
            }
        }
    }
}
