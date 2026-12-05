//! A impressão digital de 64 bits: um polinômio irredutível de grau 64 sobre GF(2) e a tabela de restos por byte, com as extensões por byte, caractere, inteiro, inteiro longo e cadeia.
//!
//! Derivado de `tlc2/util/FP64.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::generated::fp64_polys::POLYS;

/// O bit mais alto: o polinômio `1` na representação do original.
const ONE: u64 = 0x8000_0000_0000_0000;
/// O bit mais baixo: o coeficiente de `x^63`.
const X63: u64 = 1;

/// `FP64` depois de `Init(poly)`: o polinômio que serve de semente e a tabela `ByteModTable_7`.
/// No original isso é estado estático; aqui é um valor, que quem calcula impressões digitais
/// recebe.
pub struct Fp64 {
    irred_poly: u64,
    /// `tables[0]` is `ByteModTable_7`; the others serve the wide steps.
    tables: [[u64; 256]; 8],
}

impl Fp64 {
    /// `FP64.Init(int n)`: o polinômio de índice `n` de `Polys`; `None` fora da tabela.
    pub fn from_index(n: usize) -> Option<Fp64> {
        POLYS.get(n).map(|&poly| Fp64::from_poly(poly))
    }

    /// `FP64.Init(long poly)`.
    pub fn from_poly(poly: u64) -> Fp64 {
        // potências de x até a máxima necessária: 127 - 7 * 8 = 71
        let mut power_table = [0u64; 72];
        let mut t = ONE;
        for entry in power_table.iter_mut() {
            *entry = t;
            let mask = if t & X63 != 0 { poly } else { 0 };
            t = (t >> 1) ^ mask;
        }
        let mut tables = [[0u64; 256]; 8];
        for (j, entry) in tables[0].iter_mut().enumerate() {
            let mut v = 0u64;
            for k in 0..=7 {
                if j & (1 << k) != 0 {
                    v ^= power_table[127 - 7 * 8 - k];
                }
            }
            *entry = v;
        }
        // tables[k] is tables[0] followed by k zero-byte steps; the wide steps use them
        for k in 1..8 {
            let (done, rest) = tables.split_at_mut(k);
            for (j, entry) in rest[0].iter_mut().enumerate() {
                let prev = done[k - 1][j];
                *entry = (prev >> 8) ^ done[0][usize::from(prev as u8)];
            }
        }
        Fp64 {
            irred_poly: poly,
            tables,
        }
    }

    /// `FP64.New()`: a impressão digital da sequência vazia.
    pub fn new_fp(&self) -> u64 {
        self.irred_poly
    }

    /// `FP64.getIrredPoly()`.
    pub fn irred_poly(&self) -> u64 {
        self.irred_poly
    }

    /// A extensão por um byte: o corpo comum de todas as sobrecargas de `FP64.Extend`.
    fn step(&self, fp: u64, byte: u8) -> u64 {
        (fp >> 8) ^ self.tables[0][usize::from(byte ^ fp as u8)]
    }

    /// `FP64.Extend(long fp, byte b)`.
    pub fn extend_byte(&self, fp: u64, b: u8) -> u64 {
        self.step(fp, b)
    }

    /// `FP64.Extend(long fp, char c)`: só o byte baixo do caractere entra.
    pub fn extend_char(&self, fp: u64, c: u16) -> u64 {
        self.step(fp, c as u8)
    }

    /// `FP64.Extend(long fp, int x)`: os quatro bytes, do mais baixo ao mais alto.
    pub fn extend_int(&self, fp: u64, x: i32) -> u64 {
        self.slice::<4>(fp, u64::from(x as u32))
    }

    /// `FP64.Extend(long fp, long x)`: os oito bytes, do mais baixo ao mais alto.
    pub fn extend_long(&self, fp: u64, x: i64) -> u64 {
        self.slice::<8>(fp, x as u64)
    }

    /// `FP64.Extend(long fp, String s)`: cada unidade UTF-16 da cadeia, pelo byte baixo.
    pub fn extend_str(&self, fp: u64, s: &str) -> u64 {
        let mut fp = fp;
        let mut word = 0u64;
        let mut filled = 0u32;
        for unit in s.encode_utf16() {
            word |= u64::from(unit as u8) << (8 * filled);
            filled += 1;
            if filled == 8 {
                fp = self.slice::<8>(fp, word);
                word = 0;
                filled = 0;
            }
        }
        for i in 0..filled {
            fp = self.step(fp, (word >> (8 * i)) as u8);
        }
        fp
    }

    /// The same as extending by each byte of `bytes`, eight bytes per table step.
    #[inline]
    pub fn extend_bytes(&self, fp: u64, bytes: &[u8]) -> u64 {
        let mut fp = fp;
        let (words, rest) = bytes.as_chunks::<8>();
        for c in words {
            let word = u64::from_le_bytes(*c);
            fp = self.slice::<8>(fp, word);
        }
        match rest.len() {
            0 => fp,
            1 => self.step(fp, rest[0]),
            2 => self.slice::<2>(fp, u64::from(u16::from_le_bytes([rest[0], rest[1]]))),
            3 => self.slice::<3>(
                fp,
                u64::from(rest[0]) | (u64::from(rest[1]) << 8) | (u64::from(rest[2]) << 16),
            ),
            4 => self.slice::<4>(
                fp,
                u64::from(u32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]])),
            ),
            5 => self.slice::<5>(
                fp,
                u64::from(u32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]))
                    | (u64::from(rest[4]) << 32),
            ),
            6 => self.slice::<6>(
                fp,
                u64::from(u32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]))
                    | (u64::from(u16::from_le_bytes([rest[4], rest[5]])) << 32),
            ),
            7 => self.slice::<7>(
                fp,
                u64::from(u32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]))
                    | (u64::from(u16::from_le_bytes([rest[4], rest[5]])) << 32)
                    | (u64::from(rest[6]) << 48),
            ),
            _ => unreachable!(),
        }
    }

    /// Estende `fp` com `kind::STRINGVALUE`, o comprimento `bytes.len()` e os bytes ASCII de uma
    /// cadeia, combinando o cabeçalho de 5 bytes com os primeiros até 3 caracteres num único passo.
    #[inline]
    pub fn extend_ascii_str(&self, fp: u64, kind: u8, bytes: &[u8]) -> u64 {
        let len = bytes.len();
        let header = u64::from(kind) | (u64::from(len as u32) << 8);
        match len {
            0 => self.slice::<5>(fp, header),
            1 => self.slice::<6>(fp, header | (u64::from(bytes[0]) << 40)),
            2 => self.slice::<7>(
                fp,
                header | (u64::from(bytes[0]) << 40) | (u64::from(bytes[1]) << 48),
            ),
            3 => self.slice::<8>(
                fp,
                header
                    | (u64::from(bytes[0]) << 40)
                    | (u64::from(bytes[1]) << 48)
                    | (u64::from(bytes[2]) << 56),
            ),
            _ => {
                let first = self.slice::<8>(
                    fp,
                    header
                        | (u64::from(bytes[0]) << 40)
                        | (u64::from(bytes[1]) << 48)
                        | (u64::from(bytes[2]) << 56),
                );
                self.extend_bytes(first, &bytes[3..])
            }
        }
    }

    /// A kind byte and then an int, the most common pair in a state: five bytes in one step.
    pub fn extend_byte_int(&self, fp: u64, kind: u8, x: i32) -> u64 {
        self.slice::<5>(fp, u64::from(kind) | (u64::from(x as u32) << 8))
    }

    /// Extends `fp` by the low `N` bytes of `x`, low byte first, in one table step (`N` is 1 to 8).
    /// The step is linear, so it equals `N` single-byte steps; `tables[k]` is the zero-byte step `k` times.
    #[inline(always)]
    fn slice<const N: usize>(&self, fp: u64, x: u64) -> u64 {
        let y = fp ^ x;
        let mut out = fp.checked_shr(8 * N as u32).unwrap_or(0);
        for i in 0..N {
            out ^= self.tables[N - 1 - i][((y >> (8 * i)) & 0xff) as usize];
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fp64() -> Fp64 {
        Fp64::from_index(0).expect("o polinômio 0 existe")
    }

    #[test]
    fn the_fingerprint_of_nothing_is_the_seed_polynomial() {
        assert_eq!(fp64().new_fp(), 0x9114_98ae_0e66_bad6);
    }

    #[test]
    fn an_index_outside_the_table_has_no_polynomial() {
        assert!(Fp64::from_index(131).is_none());
        assert!(Fp64::from_index(130).is_some());
    }

    #[test]
    fn extending_by_an_int_is_extending_by_its_four_bytes_low_first() {
        let fp64 = fp64();
        let by_bytes = [0x78u8, 0x56, 0x34, 0x12]
            .iter()
            .fold(fp64.new_fp(), |fp, &b| fp64.extend_byte(fp, b));
        assert_eq!(fp64.extend_int(fp64.new_fp(), 0x1234_5678), by_bytes);
    }

    #[test]
    fn a_char_enters_by_its_low_byte_only() {
        let fp64 = fp64();
        assert_eq!(
            fp64.extend_char(fp64.new_fp(), 0x0141),
            fp64.extend_char(fp64.new_fp(), 0x0041)
        );
    }

    #[test]
    fn a_string_is_its_utf16_units() {
        let fp64 = fp64();
        let by_units = "aé😀"
            .encode_utf16()
            .fold(fp64.new_fp(), |fp, unit| fp64.extend_char(fp, unit));
        assert_eq!(fp64.extend_str(fp64.new_fp(), "aé😀"), by_units);
    }

    /// The byte path is the reference: it is the rule measured against the jar values.
    fn by_bytes(fp64: &Fp64, mut fp: u64, bytes: &[u8]) -> u64 {
        for &byte in bytes {
            fp = fp64.extend_byte(fp, byte);
        }
        fp
    }

    /// xorshift64: a fixed stream, so a failure repeats.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        fn bytes(&mut self, len: usize) -> Vec<u8> {
            (0..len).map(|_| (self.next() >> 24) as u8).collect()
        }
    }

    #[test]
    fn wide_steps_equal_the_byte_path_for_every_length_up_to_64_and_every_start_state() {
        let fp64 = fp64();
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        for len in 0..=64 {
            for prefix in 0..16 {
                let start = by_bytes(&fp64, fp64.new_fp(), &rng.bytes(prefix));
                let data = rng.bytes(len);
                assert_eq!(
                    fp64.extend_bytes(start, &data),
                    by_bytes(&fp64, start, &data),
                    "length {len} after a prefix of {prefix} bytes"
                );
            }
        }
    }

    #[test]
    fn wide_steps_equal_the_byte_path_on_random_inputs_up_to_4_kib() {
        let fp64 = fp64();
        let mut rng = Rng(0xD1B5_4A32_D192_ED03);
        for _ in 0..4000 {
            let start = rng.next();
            let len = (rng.next() % 4097) as usize;
            let data = rng.bytes(len);
            assert_eq!(
                fp64.extend_bytes(start, &data),
                by_bytes(&fp64, start, &data)
            );
        }
    }

    #[test]
    fn the_empty_input_leaves_the_fingerprint_alone() {
        let fp64 = fp64();
        assert_eq!(fp64.extend_bytes(fp64.new_fp(), &[]), fp64.new_fp());
        assert_eq!(fp64.extend_str(fp64.new_fp(), ""), fp64.new_fp());
    }

    #[test]
    fn int_long_and_kind_with_int_equal_the_byte_path_from_any_state() {
        let fp64 = fp64();
        let mut rng = Rng(0x2545_F491_4F6C_DD1D);
        for _ in 0..20_000 {
            let start = rng.next();
            let int = rng.next() as i32;
            let long = rng.next() as i64;
            let kind = (rng.next() >> 8) as u8;
            assert_eq!(
                fp64.extend_int(start, int),
                by_bytes(&fp64, start, &int.to_le_bytes())
            );
            assert_eq!(
                fp64.extend_long(start, long),
                by_bytes(&fp64, start, &long.to_le_bytes())
            );
            let mut five = vec![kind];
            five.extend_from_slice(&int.to_le_bytes());
            assert_eq!(
                fp64.extend_byte_int(start, kind, int),
                by_bytes(&fp64, start, &five)
            );
        }
    }

    #[test]
    fn a_string_of_any_length_equals_its_units_by_the_byte_path() {
        let fp64 = fp64();
        let mut rng = Rng(0x94D0_49BB_1331_11EB);
        for len in 0..=40 {
            let text: String = (0..len)
                .map(|_| char::from_u32(0x20 + (rng.next() % 0x2000) as u32).unwrap_or('?'))
                .collect();
            let start = rng.next();
            let by_units = text
                .encode_utf16()
                .fold(start, |fp, unit| fp64.extend_char(fp, unit));
            assert_eq!(fp64.extend_str(start, &text), by_units, "length {len}");
        }
    }
}
