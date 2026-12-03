//! Os formatos de número do Java que `TLC.handleParameters` usa: `Integer.parseInt`, `Long.parseLong` e `Double.parseDouble`, com o que cada um aceita e recusa.
//!
//! Derivado de `tlc2/TLC.java` (`handleParameters`) do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

/// `Integer.parseInt`: sinal opcional e algarismos, sem espaços, dentro de 32 bits.
pub(super) fn parse_int(text: &str) -> Option<i32> {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.strip_prefix('+').unwrap_or(text).parse().ok()
}

/// `Long.parseLong`: o mesmo, dentro de 64 bits.
pub(super) fn parse_long(text: &str) -> Option<i64> {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.strip_prefix('+').unwrap_or(text).parse().ok()
}

/// `Double.parseDouble`: espaços nas pontas, `NaN`, `Infinity`, decimais com expoente e o sufixo
/// `f` ou `d`. As formas só do Rust (`inf`, `nan`) não valem.
pub(super) fn parse_double(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    let unsigned = trimmed.strip_prefix(['+', '-']).unwrap_or(trimmed);
    match unsigned {
        "NaN" => return Some(f64::NAN),
        "Infinity" => {
            return Some(if trimmed.starts_with('-') {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            })
        }
        _ => {}
    }
    let body = trimmed
        .strip_suffix(['f', 'F', 'd', 'D'])
        .unwrap_or(trimmed);
    let allowed = |c: char| c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'e' | 'E');
    if body.is_empty() || !body.chars().all(allowed) {
        return None;
    }
    body.parse().ok()
}
