use std::sync::OnceLock;

use super::{with_random, JavaRandom};

const PRIME_START: i32 = 1_277_011;
const PRIME_END: i32 = 1_295_953;

fn is_prime(n: i32) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 {
        return true;
    }
    if n % 2 == 0 {
        return false;
    }
    let mut d = 3;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 2;
    }
    true
}

fn tlc_primes() -> &'static [i32] {
    static PRIMES: OnceLock<Vec<i32>> = OnceLock::new();
    PRIMES.get_or_init(|| (PRIME_START..=PRIME_END).filter(|&n| is_prime(n)).collect())
}

fn next_prime(rng: &mut JavaRandom) -> i32 {
    let primes = tlc_primes();
    let mut idx = primes.len();
    while idx == primes.len() {
        idx = (rng.next_double() * primes.len() as f64).floor() as usize;
    }
    primes[idx]
}

fn prime_factors(mut v: i64) -> Vec<i64> {
    let mut factors = Vec::new();
    while v % 2 == 0 {
        factors.push(2);
        v /= 2;
    }
    let mut d = 3;
    while d * d <= v {
        while v % d == 0 {
            factors.push(d);
            v /= d;
        }
        d += 2;
    }
    if v > 1 {
        factors.push(v);
    }
    factors
}

fn compute_optimal_m_and_a(n: i32) -> (i64, i64) {
    let mut m = i64::from(n.max(9));
    loop {
        let factors = prime_factors(m);
        if m % 4 != 0 && factors.windows(2).any(|w| w[0] == w[1]) {
            let mut a: i64 = 1;
            let mut prev = 0;
            for p in factors {
                if p != prev {
                    a *= p;
                    prev = p;
                }
            }
            return (m, a + 1);
        }
        m += 1;
    }
}

pub(super) struct SubsetIndices {
    m: i64,
    a: i64,
    c: i64,
    index: i64,
    n: i32,
    k: i32,
    i: i32,
}

impl SubsetIndices {
    pub(super) fn new(k: i32, n: i32) -> SubsetIndices {
        if n <= 0 {
            return SubsetIndices {
                m: 1,
                a: 1,
                c: 0,
                index: 0,
                n: 0,
                k: 0,
                i: 0,
            };
        }
        let (m, a) = compute_optimal_m_and_a(n);
        let (index, c) = with_random(|rng| {
            let index = i64::from(rng.next_int_bound(n));
            let c = i64::from(next_prime(rng));
            (index, c)
        });
        SubsetIndices {
            m,
            a,
            c,
            index,
            n,
            k,
            i: 0,
        }
    }

    pub(super) fn next(&mut self) -> Option<i32> {
        if self.i >= self.k {
            return None;
        }
        if self.n <= 0 {
            self.i += 1;
            return Some(0);
        }
        loop {
            self.index = (self.a * self.index + self.c) % self.m;
            if self.index < i64::from(self.n) {
                break;
            }
        }
        self.i += 1;
        Some(self.index as i32)
    }
}
