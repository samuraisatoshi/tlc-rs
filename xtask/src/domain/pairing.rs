//! Regra de pareamento de um `.cfg` com o `.tla` da mesma pasta.
//!
//! Para paridade basta que o jar e o binário Rust recebam a mesma combinação; uma
//! combinação que gere erro de configuração também é um caso de teste válido.

use super::spec_case::Pairing;

const MIN_PREFIX_LEN: usize = 3;

/// Em ordem de prioridade:
/// 1) mesmo nome-base;
/// 2) o maior `.tla` cujo nome-base é prefixo próprio do `.cfg`;
/// 3) o único `.tla` da pasta, quando só há um.
pub fn pair_cfg(cfg_stem: &str, tla_stems: &[String]) -> Option<(String, Pairing)> {
    if tla_stems.iter().any(|stem| stem == cfg_stem) {
        return Some((cfg_stem.to_string(), Pairing::SameName));
    }
    let by_prefix = tla_stems
        .iter()
        .filter(|stem| {
            stem.len() >= MIN_PREFIX_LEN
                && cfg_stem.len() > stem.len()
                && cfg_stem.starts_with(stem.as_str())
        })
        .max_by_key(|stem| stem.len());
    if let Some(stem) = by_prefix {
        return Some((stem.clone(), Pairing::Prefix));
    }
    match tla_stems {
        [only] => Some((only.clone(), Pairing::SoleTla)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stems(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| n.to_string()).collect()
    }

    #[test]
    fn same_name_wins_over_prefix() {
        let tla = stems(&["Spec", "SpecA"]);
        assert_eq!(
            pair_cfg("SpecA", &tla),
            Some(("SpecA".to_string(), Pairing::SameName))
        );
    }

    #[test]
    fn longest_proper_prefix_is_chosen() {
        let tla = stems(&["Bid", "BidirectionalTransitions"]);
        assert_eq!(
            pair_cfg("BidirectionalTransitions1Bx", &tla),
            Some(("BidirectionalTransitions".to_string(), Pairing::Prefix))
        );
    }

    #[test]
    fn short_prefix_is_ignored_when_there_is_more_than_one_tla() {
        let tla = stems(&["MC", "Other"]);
        assert_eq!(pair_cfg("MCInv", &tla), None);
    }

    #[test]
    fn a_sole_tla_in_the_folder_pairs_with_any_unmatched_cfg() {
        let tla = stems(&["BasicMultiTrace"]);
        assert_eq!(
            pair_cfg("MCInv", &tla),
            Some(("BasicMultiTrace".to_string(), Pairing::SoleTla))
        );
    }

    #[test]
    fn prefix_still_beats_the_sole_tla_rule() {
        let tla = stems(&["Spec"]);
        assert_eq!(
            pair_cfg("SpecA", &tla),
            Some(("Spec".to_string(), Pairing::Prefix))
        );
    }

    #[test]
    fn several_unrelated_tlas_leave_the_cfg_unpaired() {
        let tla = stems(&["Foo", "Bar"]);
        assert_eq!(pair_cfg("Baz", &tla), None);
    }

    #[test]
    fn a_folder_without_any_tla_leaves_the_cfg_unpaired() {
        assert_eq!(pair_cfg("Baz", &[]), None);
    }
}
