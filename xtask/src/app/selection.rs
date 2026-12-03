//! A seleção de casos pedida na linha de comando: um filtro por trecho do id e um limite.

use crate::domain::spec_case::SpecCase;

/// Fica com os casos cujo id contém algum dos trechos de `filter` (separados por vírgula) e,
/// depois, com os `limit` primeiros.
pub fn select(
    mut cases: Vec<SpecCase>,
    filter: Option<&str>,
    limit: Option<usize>,
) -> Vec<SpecCase> {
    if let Some(filter) = filter {
        cases.retain(|case| {
            filter
                .split(',')
                .filter(|part| !part.is_empty())
                .any(|part| case.id.contains(part))
        });
    }
    if let Some(limit) = limit {
        cases.truncate(limit);
    }
    cases
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::test_support::case;

    fn ids(cases: &[SpecCase]) -> Vec<&str> {
        cases.iter().map(|case| case.id.as_str()).collect()
    }

    fn sample() -> Vec<SpecCase> {
        ["a/One", "a/Two", "b/Three"].map(case).into()
    }

    #[test]
    fn no_filter_and_no_limit_keeps_everything() {
        assert_eq!(
            ids(&select(sample(), None, None)),
            ["a/One", "a/Two", "b/Three"]
        );
    }

    #[test]
    fn the_filter_accepts_several_comma_separated_fragments() {
        assert_eq!(
            ids(&select(sample(), Some("One,b/"), None)),
            ["a/One", "b/Three"]
        );
        assert_eq!(ids(&select(sample(), Some(","), None)), Vec::<&str>::new());
    }

    #[test]
    fn the_limit_applies_after_the_filter() {
        assert_eq!(ids(&select(sample(), Some("a/"), Some(1))), ["a/One"]);
    }
}
