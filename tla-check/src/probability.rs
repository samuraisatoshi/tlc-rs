//! As estimativas de colisão de impressão digital que o TLC escreve ao fim de uma busca sem erro: a probabilidade otimista (calculada dos totais) e a observada (da menor distância entre duas impressões guardadas), e o texto dela com dois algarismos significativos.
//!
//! Derivado de `tlc2/tool/AbstractChecker.java` (`calculateOptimisticProbability`, `reportSuccess`, `ProbabilityToString`) e `tlc2/tool/fp/DiskFPSet.java` (`checkFPs`) do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

/// `calculateOptimisticProbability`: `distintos * ((gerados - distintos) / 2^64)`.
pub fn optimistic(distinct: u64, generated: u64) -> f64 {
    let gap = generated.wrapping_sub(distinct) as i64;
    (distinct as i64) as f64 * (gap as f64 / 2f64.powi(64))
}

/// A probabilidade observada, `1 / distância` com dois algarismos significativos (o
/// `BigDecimal.divide` com `MathContext(2)`, que arredonda a metade para cima), lida como `double`.
pub fn observed(distance: i64) -> f64 {
    assert!(
        distance > 0,
        "a distância mínima entre impressões é positiva"
    );
    let distance = distance as u128;
    let digits = distance.to_string().len() as u32;
    // 1/distância está entre 10^-digits e 10^(1-digits): dois algarismos são
    // round(10^(digits+1) / distância), com o arredondamento da metade para cima.
    let scale = 10u128.pow(digits + 1);
    let mut mantissa = (2 * scale + distance) / (2 * distance);
    let mut exponent = digits + 1;
    if mantissa == 100 {
        mantissa = 10;
        exponent -= 1;
    }
    format!("{mantissa}E-{exponent}")
        .parse()
        .expect("o decimal montado é um número válido")
}

/// `Double.toString(double)` do Java para um número finito e não negativo: a forma decimal de 1E-3
/// a 1E7 (exclusive) e a científica (`d.dddE-n`) fora disso, sempre com ao menos um algarismo depois
/// do ponto.
pub fn java_double_to_string(value: f64) -> String {
    if value == 0.0 {
        return "0.0".to_string();
    }
    if (1e-3..1e7).contains(&value) {
        let plain = format!("{value}");
        return if plain.contains('.') {
            plain
        } else {
            format!("{plain}.0")
        };
    }
    let scientific = format!("{value:e}");
    let (mantissa, exponent) = scientific
        .split_once('e')
        .expect("a notação científica tem expoente");
    let mantissa = if mantissa.contains('.') {
        mantissa.to_string()
    } else {
        format!("{mantissa}.0")
    };
    format!("{mantissa}E{exponent}")
}

/// `ProbabilityToString(val, significantDigits)`: o texto de `Double.toString` com os algarismos
/// significativos pedidos, arredondando a metade para cima.
pub fn probability_to_string(value: f64, significant_digits: usize) -> String {
    if value == 0.0 {
        return "0.0".to_string();
    }
    let text: Vec<char> = java_double_to_string(value).chars().collect();
    let mut next = 0;
    let mut result = String::new();
    let mut found = 0;
    while next < text.len() && text[next] == '0' {
        next += 1;
    }
    while next < text.len() && text[next].is_ascii_digit() {
        result.push(text[next]);
        found += 1;
        next += 1;
    }
    if next == text.len() {
        return result;
    }
    if text[next] != '.' {
        return text.iter().collect();
    }
    if found >= significant_digits {
        next += 1;
        while next < text.len() && text[next].is_ascii_digit() {
            next += 1;
        }
    } else {
        next += 1;
        result.push('.');
        if found == 0 {
            while next < text.len() && text[next] == '0' {
                next += 1;
                result.push('0');
            }
        }
        while next < text.len() && text[next].is_ascii_digit() && found < significant_digits {
            result.push(text[next]);
            next += 1;
            found += 1;
        }
        if next < text.len() && text[next].is_ascii_digit() && text[next] >= '5' {
            result = round_up(&result);
        }
        while next < text.len() && text[next].is_ascii_digit() {
            next += 1;
        }
    }
    if next >= text.len() {
        return result;
    }
    if text[next] == 'E' {
        result.push('E');
        result.extend(&text[next + 1..]);
        return result;
    }
    text.iter().collect()
}

/// A propagação do vai-um de `ProbabilityToString`: `.019` vira `.020`, `9.9` vira `10.0` e, se
/// todos os algarismos eram 9, um `1` entra na frente.
fn round_up(result: &str) -> String {
    let mut chars: Vec<char> = result.chars().collect();
    let mut at = chars.len();
    while at > 0 {
        at -= 1;
        match chars[at] {
            '9' => chars[at] = '0',
            '.' => {}
            digit => {
                chars[at] = char::from(digit as u8 + 1);
                return chars.into_iter().collect();
            }
        }
    }
    chars.insert(0, '1');
    chars.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_optimistic_probability_follows_the_formula_of_the_jar() {
        // Diamond: 6 estados gerados, 4 distintos; o jar escreveu 4.3E-19.
        let probability = optimistic(4, 6);
        assert_eq!(probability_to_string(probability, 2), "4.3E-19");
        assert_eq!(probability_to_string(optimistic(0, 0), 2), "0.0");
    }

    #[test]
    fn java_double_to_string_uses_the_decimal_form_only_between_a_thousandth_and_ten_million() {
        assert_eq!(java_double_to_string(0.5), "0.5");
        assert_eq!(java_double_to_string(100.0), "100.0");
        assert_eq!(java_double_to_string(0.001), "0.001");
        assert_eq!(java_double_to_string(0.000_999), "9.99E-4");
        assert_eq!(java_double_to_string(1e-5), "1.0E-5");
        assert_eq!(java_double_to_string(4.3e-19), "4.3E-19");
        assert_eq!(java_double_to_string(1.5e7), "1.5E7");
        assert_eq!(java_double_to_string(0.0), "0.0");
    }

    #[test]
    fn probability_to_string_keeps_two_significant_digits_and_carries_like_the_jar() {
        // O código do jar pula os zeros à esquerda, inclusive o da parte inteira: 0.5 sai ".5".
        for (value, expected) in [
            (0.5, ".5"),
            (0.0995, ".100"),
            (0.000_000_01, "1.0E-8"),
            (1.0, "1.0"),
            (0.002_234_1, ".0022"),
            (0.002_235_1, ".0022"),
            (3.14159e-12, "3.1E-12"),
            (0.999, "1.00"),
            (0.002_351_111, ".0024"),
            (22.8e-14, "2.3E-13"),
            (37.0, "37"),
        ] {
            assert_eq!(probability_to_string(value, 2), expected, "{value}");
        }
    }

    #[test]
    fn the_observed_probability_is_one_over_the_distance_with_two_digits() {
        assert_eq!(observed(1), 1.0);
        assert_eq!(observed(3), 0.33);
        assert_eq!(observed(8), 0.13, "1/8 = 0.125 arredonda para cima");
        assert_eq!(observed(i64::MAX), 1.1e-19);
        assert_eq!(probability_to_string(observed(7_000_000_000), 2), "1.4E-10");
        assert_eq!(observed(999), 0.0010);
        assert_eq!(observed(1000), 0.0010);
        assert_eq!(observed(999_999), 1.0e-6);
    }
}
