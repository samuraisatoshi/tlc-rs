//! Os construtores dos literais (`NumeralNode`, `DecimalNode`) e do `@` (`AtNode`).
//!
//! Derivado de `NumeralNode`, `DecimalNode` e `AtNode` em `tla2sany/semantic` do TLA+ Tools, tag
//! v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use crate::ast::*;
use crate::errors::AbortException;
use crate::graph::*;
use crate::sema::Sema;
use crate::syntax::Stn;

/// O valor decimal, em texto, de uma sequência de dígitos na base `radix` (o `BigInteger`).
fn digits_to_decimal(digits: &str, radix: u32) -> String {
    // blocos de 9 dígitos decimais, do menos significativo para o mais
    let mut blocks: Vec<u64> = vec![0];
    for ch in digits.chars() {
        let mut carry = ch
            .to_digit(radix)
            .unwrap_or_else(|| panic!("NumberFormatException: For input string: \"{digits}\""))
            as u64;
        for block in blocks.iter_mut() {
            let value = *block * u64::from(radix) + carry;
            *block = value % 1_000_000_000;
            carry = value / 1_000_000_000;
        }
        if carry > 0 {
            blocks.push(carry);
        }
    }
    let mut text = blocks.last().map_or(String::new(), |b| b.to_string());
    for block in blocks.iter().rev().skip(1) {
        text.push_str(&format!("{block:09}"));
    }
    text
}

impl Sema {
    /// `new NumeralNode(s, stn)`.
    pub fn new_numeral(&mut self, image: &str, stn: Stn) -> Result<Nid, AbortException> {
        let lower = image.to_lowercase();
        let mut radix = 10;
        let mut digits = lower.as_str();
        if digits.starts_with('\\') {
            radix = match digits.chars().nth(1) {
                Some('b') => 2,
                Some('o') => 8,
                Some('h') => 16,
                _ => return Err(AbortException),
            };
            digits = &digits[2..];
        }
        let fits = i32::from_str_radix(digits, radix);
        let (value, big) = match fits {
            Ok(value) => (value, None),
            Err(_) if radix == 10 => (0, Some(digits_to_decimal(digits, 10))),
            Err(_) => panic!("NumberFormatException: For input string: \"{image}\""),
        };
        Ok(self.new_node(
            NUMERAL_KIND,
            Some(stn),
            Data::Numeral(Numeral {
                value,
                big,
                image: image.to_string(),
            }),
        ))
    }

    /// `new DecimalNode(a, b, stn)`.
    pub fn new_decimal(&mut self, a: &str, b: &str, stn: Stn) -> Nid {
        let image = format!("{a}.{b}");
        let joined = format!("{a}{b}");
        // `Long.parseLong` e, depois, `new BigDecimal(image)`: um texto que não é decimal lança
        // `NumberFormatException` nos dois.
        let digits_only = |text: &str| text.chars().all(|c| c.is_ascii_digit());
        if joined.parse::<i64>().is_err() && !(digits_only(a) && digits_only(b) && !a.is_empty()) {
            panic!(
                "NumberFormatException: Character array is missing \"exponent\" mark 'e' or 'E'."
            );
        }
        let (mantissa, exponent, big) = match joined.parse::<i64>() {
            Ok(mantissa) => (mantissa, -(b.len() as i32), None),
            Err(_) => {
                let unscaled = joined.trim_start_matches('0');
                let unscaled = if unscaled.is_empty() { "0" } else { unscaled };
                (0, 0, Some((unscaled.to_string(), b.len() as i32)))
            }
        };
        self.new_node(
            DECIMAL_KIND,
            Some(stn),
            Data::Decimal(Decimal {
                mantissa,
                exponent,
                big,
                image,
            }),
        )
    }

    /// `new AtNode(er, ecr)`: a posição vem do componente.
    pub fn new_at(&mut self, except_ref: Nid, except_component_ref: Nid) -> Nid {
        let stn = self.node(except_component_ref).stn.clone();
        self.new_node(
            AT_NODE_KIND,
            stn,
            Data::At {
                except_ref,
                except_component_ref,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::digits_to_decimal;

    #[test]
    fn digits_convert_across_radixes_and_sizes() {
        assert_eq!(digits_to_decimal("ff", 16), "255");
        assert_eq!(digits_to_decimal("101", 2), "5");
        assert_eq!(digits_to_decimal("0", 10), "0");
        assert_eq!(
            digits_to_decimal("123456789012345678901234567890", 10),
            "123456789012345678901234567890"
        );
        assert_eq!(
            digits_to_decimal("ffffffffffffffffffff", 16),
            "1208925819614629174706175"
        );
    }
}
