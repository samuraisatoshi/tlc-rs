use tla_ext::BigRationalAdapter;
use tla_value::exact_i128::CoreI128Exact;
use tla_value::exact_num::{ExactError, ExactNumberPort, ExactRatio};

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn gen_range(&mut self, bound: usize) -> usize {
        (self.next_u64() as usize) % bound
    }

    fn gen_i128_component(&mut self) -> i128 {
        match self.gen_range(10) {
            0 => 0,
            1 => 1,
            2 => -1,
            3 => i32::MIN as i128,
            4 => i32::MAX as i128,
            _ => {
                let raw = (self.next_u64() % 2_000_000_001) as i128;
                raw - 1_000_000_000
            }
        }
    }

    fn gen_nonzero_den(&mut self) -> i128 {
        let mut d = self.gen_i128_component();
        if d == 0 {
            d = 1;
        }
        d
    }
}

fn assert_result_matches(
    label: &str,
    idx: usize,
    core: Result<ExactRatio, ExactError>,
    big: Result<ExactRatio, ExactError>,
) {
    match (core, big) {
        (Err(ExactError::Overflow(_)), _) => {}
        (Ok(c), Ok(b)) => assert_eq!(c, b, "{label} case {idx} mismatch"),
        (Err(ExactError::DivisionByZero), Err(ExactError::DivisionByZero)) => {}
        (Err(ExactError::InvalidInput(_)), Err(ExactError::InvalidInput(_))) => {}
        (c, b) => panic!("{label} case {idx} error mismatch: core={c:?} big={b:?}"),
    }
}

#[test]
fn fuzz_core_i128_matches_big_rational_1500_cases() {
    let core = CoreI128Exact;
    let big = BigRationalAdapter;
    let mut rng = SplitMix64(0x003B_EAAC_1280_1500);

    for idx in 0..1500usize {
        let a = ExactRatio::from_i128(rng.gen_i128_component(), rng.gen_nonzero_den()).unwrap();
        let b = ExactRatio::from_i128(rng.gen_i128_component(), rng.gen_nonzero_den()).unwrap();

        assert_result_matches("normalize", idx, core.normalize(&a), big.normalize(&a));
        assert_result_matches("add", idx, core.add(&a, &b), big.add(&a, &b));
        assert_result_matches("sub", idx, core.sub(&a, &b), big.sub(&a, &b));
        assert_result_matches("mul", idx, core.mul(&a, &b), big.mul(&a, &b));
        assert_result_matches("div", idx, core.div(&a, &b), big.div(&a, &b));

        match (core.cmp_exact(&a, &b), big.cmp_exact(&a, &b)) {
            (Err(ExactError::Overflow(_)), _) => {}
            (Ok(c), Ok(g)) => assert_eq!(c, g, "cmp_exact case {idx}"),
            (c, g) => panic!("cmp_exact case {idx}: core={c:?} big={g:?}"),
        }

        let ia = ExactRatio::from_i128(rng.gen_i128_component(), 1).unwrap();
        let ib = ExactRatio::from_i128(rng.gen_i128_component(), 1).unwrap();
        match (core.floor_div_mod(&ia, &ib), big.floor_div_mod(&ia, &ib)) {
            (Err(ExactError::Overflow(_)), _) => {}
            (Ok(c), Ok(g)) => assert_eq!(c, g, "floor_div_mod case {idx}"),
            (Err(ExactError::DivisionByZero), Err(ExactError::DivisionByZero)) => {}
            (Err(ExactError::InvalidInput(_)), Err(ExactError::InvalidInput(_))) => {}
            (c, g) => panic!("floor_div_mod case {idx}: core={c:?} big={g:?}"),
        }
    }
}

fn gen_huge_ratio(rng: &mut SplitMix64) -> ExactRatio {
    let neg = if rng.gen_range(2) == 0 { "-" } else { "" };
    let mut num = String::from(neg);
    num.push((b'1' + (rng.gen_range(9) as u8)) as char);
    for _ in 0..44 {
        num.push((b'0' + (rng.gen_range(10) as u8)) as char);
    }
    let den = (1 + rng.gen_range(999_999)).to_string();
    ExactRatio::new(num, den).unwrap()
}

#[test]
fn fuzz_big_rational_exceeds_i128_300_chains() {
    let core = CoreI128Exact;
    let big = BigRationalAdapter;
    let mut rng = SplitMix64(0x00B1_6128_0000_0300);

    for idx in 0..300usize {
        let a = gen_huge_ratio(&mut rng);
        let b = gen_huge_ratio(&mut rng);
        let c = gen_huge_ratio(&mut rng);

        assert!(
            matches!(core.normalize(&a), Err(ExactError::Overflow(_))),
            "chain {idx}: core should overflow on >i128 numerator"
        );

        let an = big.normalize(&a).unwrap();
        let bn = big.normalize(&b).unwrap();
        let cn = big.normalize(&c).unwrap();

        let sum = big.add(&an, &bn).unwrap();
        let roundtrip_add = big.sub(&sum, &bn).unwrap();
        assert_eq!(roundtrip_add, an, "chain {idx}: (a + b) - b != a");

        let prod = big.mul(&an, &bn).unwrap();
        let roundtrip_mul = big.div(&prod, &bn).unwrap();
        assert_eq!(roundtrip_mul, an, "chain {idx}: (a * b) / b != a");

        let ab = big.cmp_exact(&an, &bn).unwrap();
        let bc = big.cmp_exact(&bn, &cn).unwrap();
        let ac = big.cmp_exact(&an, &cn).unwrap();
        if ab == std::cmp::Ordering::Less && bc == std::cmp::Ordering::Less {
            assert_eq!(ac, std::cmp::Ordering::Less, "chain {idx}: transitivity");
        }
        if ab == std::cmp::Ordering::Greater && bc == std::cmp::Ordering::Greater {
            assert_eq!(ac, std::cmp::Ordering::Greater, "chain {idx}: transitivity");
        }
    }
}
