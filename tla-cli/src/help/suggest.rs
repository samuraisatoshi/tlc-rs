//! A busca solta e a sugestão do pedido `--help-llm` (card CD-TLARS-028): como a palavra de um agent é normalizada, a distância de edição até os nomes do texto selado e as opções que o texto de um tópico menciona. Código novo, só com a biblioteca padrão.
//!
//! Tudo é determinístico: roda sobre fatias na ordem do arquivo e o empate de distância se resolve pela posição, e não por mapa sem ordem. O custo é limitado: uma palavra de mais de `MAX_WORD` caracteres não ganha sugestão, então o trabalho por pedido é de algumas centenas de comparações de palavras curtas.

/// O maior número de sugestões de uma resposta.
pub const MAX_SUGGESTIONS: usize = 3;
/// A palavra normalizada mais longa que ainda ganha sugestão.
const MAX_WORD: usize = 64;

/// A palavra para comparar: letras ASCII em minúsculas e sem os traços do começo. O resto fica
/// como está (`tlcrs_max_time` e `tlcrs-max-time` não são a mesma palavra).
pub fn normalize(word: &str) -> String {
    word.trim_start_matches('-').to_ascii_lowercase()
}

/// O maior erro que se aceita numa palavra normalizada de `len` caracteres: até 2 letras,
/// nenhum (qualquer coisa curta está perto de qualquer coisa); de 3 a 5, um; de 6 a 8, dois; de
/// 9 em diante, três.
pub fn limit(len: usize) -> usize {
    match len {
        0..=2 => 0,
        3..=5 => 1,
        6..=8 => 2,
        _ => 3,
    }
}

/// A distância de Damerau-Levenshtein simples: inserção, remoção, troca de uma letra e
/// transposição de duas letras vizinhas, cada uma custa 1.
pub fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut rows = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in rows.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in rows[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (rows[i - 1][j] + 1)
                .min(rows[i][j - 1] + 1)
                .min(rows[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = best;
        }
    }
    rows[a.len()][b.len()]
}

/// Os candidatos mais próximos de `word`: cada candidato é o nome que se mostra e a palavra
/// (já normalizada) que se compara com a pedida. Entram os de distância até `limit`, no máximo
/// `MAX_SUGGESTIONS`, sem repetir o nome mostrado (vale a menor distância dele), em ordem de
/// distância e, no empate, da posição na lista.
pub fn closest<'a>(word: &str, candidates: &[(&'a str, String)]) -> Vec<&'a str> {
    let wanted = normalize(word);
    let length = wanted.chars().count();
    let max = limit(length);
    if max == 0 || length > MAX_WORD {
        return Vec::new();
    }
    // (distância, posição da primeira aparição, nome mostrado), um por nome.
    let mut found: Vec<(usize, usize, &'a str)> = Vec::new();
    for (position, (shown, compared)) in candidates.iter().enumerate() {
        let apart = distance(&wanted, compared);
        if apart > max {
            continue;
        }
        match found.iter_mut().find(|(_, _, name)| name == shown) {
            Some(entry) => entry.0 = entry.0.min(apart),
            None => found.push((apart, position, shown)),
        }
    }
    found.sort_by_key(|(apart, position, _)| (*apart, *position));
    found
        .into_iter()
        .take(MAX_SUGGESTIONS)
        .map(|(_, _, name)| name)
        .collect()
}

/// As opções que um texto menciona: cada palavra que começa com `-` e tem ao menos uma letra ou
/// número depois dos traços, sem repetir, na ordem em que aparecem. A palavra termina no primeiro
/// caractere que não é letra, número, `-` nem `_` (então `--tlcrs-priority=<low>` dá
/// `--tlcrs-priority`).
pub fn flags_of(text: &str) -> Vec<String> {
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    let mut flags: Vec<String> = Vec::new();
    let mut word = String::new();
    for c in text.chars().chain(std::iter::once(' ')) {
        if is_name(c) {
            word.push(c);
            continue;
        }
        if word.starts_with('-')
            && word
                .trim_start_matches('-')
                .chars()
                .any(|c| c.is_ascii_alphanumeric())
            && !flags.contains(&word)
        {
            flags.push(std::mem::take(&mut word));
        } else {
            word.clear();
        }
    }
    flags
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidates() -> Vec<(&'static str, String)> {
        [
            "-workers",
            "-config",
            "--tlcrs-max-time",
            "-seed",
            "-fp",
            "-fpbits",
        ]
        .iter()
        .map(|name| (*name, normalize(name)))
        .collect()
    }

    #[test]
    fn normalizing_lowers_ascii_and_drops_only_the_leading_dashes() {
        assert_eq!(normalize("--Timeout"), "timeout");
        assert_eq!(normalize("-wOrkers"), "workers");
        assert_eq!(normalize("TLCRS_MAX_TIME"), "tlcrs_max_time");
        assert_eq!(normalize("--tlcrs-max-time"), "tlcrs-max-time");
        assert_eq!(normalize("a-b"), "a-b");
        assert_eq!(normalize("---"), "");
        assert_eq!(normalize("\u{c9}x"), "\u{c9}x");
    }

    #[test]
    fn the_distance_counts_insertions_deletions_substitutions_and_neighbor_swaps() {
        assert_eq!(distance("kitten", "sitting"), 3);
        assert_eq!(distance("workers", "wokers"), 1);
        assert_eq!(distance("workers", "wrokers"), 1);
        assert_eq!(distance("abc", "acb"), 1);
        assert_eq!(distance("", "abc"), 3);
        assert_eq!(distance("abc", ""), 3);
        assert_eq!(distance("same", "same"), 0);
        assert_eq!(distance("ab", "ba"), 1);
        // Duas letras que não são vizinhas custam duas trocas.
        assert_eq!(distance("abc", "cba"), 2);
        for (a, b) in [("seed", "sede"), ("config", "confg"), ("fp", "fpbits")] {
            assert_eq!(distance(a, b), distance(b, a));
        }
    }

    #[test]
    fn the_limit_grows_with_the_length_of_the_word() {
        let table: Vec<usize> = (0..=10).map(limit).collect();
        assert_eq!(table, [0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3]);
    }

    #[test]
    fn the_closest_names_are_near_in_order_and_at_most_three() {
        assert_eq!(closest("-wokers", &candidates()), ["-workers"]);
        assert_eq!(closest("wrokers", &candidates()), ["-workers"]);
        assert_eq!(closest("-WORKERS", &candidates()), ["-workers"]);
        assert_eq!(closest("confg", &candidates()), ["-config"]);
        assert_eq!(
            closest("--tlcrs-max-tmie", &candidates()),
            ["--tlcrs-max-time"]
        );
        // Nada está perto: nenhuma sugestão.
        assert!(closest("zzzzzz", &candidates()).is_empty());
        // Palavra curta demais: nenhuma sugestão, por mais perto que esteja.
        assert!(closest("-w", &candidates()).is_empty());
        assert!(closest("--", &candidates()).is_empty());
        // Palavra enorme: nenhuma sugestão e nenhum custo.
        assert!(closest(&"a".repeat(10_000), &candidates()).is_empty());
    }

    #[test]
    fn ties_are_broken_by_position_and_a_shown_name_appears_once() {
        let list: Vec<(&str, String)> = [
            ("-fp", "fp"),
            ("-fpbits", "fpbits"),
            ("-fpmem", "fpmem"),
            ("-fpmen", "fpmen"),
            ("-fpmen", "fpmex"),
        ]
        .iter()
        .map(|(shown, compared)| (*shown, compared.to_string()))
        .collect();
        // `fpmef` está a 1 de fpmem, de fpmen e de fpmex; só o primeiro de cada nome entra uma vez.
        assert_eq!(closest("fpmef", &list), ["-fpmem", "-fpmen"]);
        // A mesma pergunta dá sempre a mesma lista.
        assert_eq!(closest("fpmef", &list), closest("fpmef", &list));
        let four: Vec<(&str, String)> = ["aaaa1", "aaaa2", "aaaa3", "aaaa4"]
            .iter()
            .map(|name| (*name, name.to_string()))
            .collect();
        assert_eq!(closest("aaaax", &four), ["aaaa1", "aaaa2", "aaaa3"]);
    }

    #[test]
    fn the_flags_of_a_text_are_its_dashed_words_without_repeats_in_order() {
        let text = "tlc-rs --tlcrs-runs show <hash> [<run>] [--stdout | --stderr]\nSame as --stdout; (or --tlcrs-priority=<low|normal>), see -h. A lone - or -- or -> is not one.";
        assert_eq!(
            flags_of(text),
            [
                "--tlcrs-runs",
                "--stdout",
                "--stderr",
                "--tlcrs-priority",
                "-h"
            ]
        );
        assert!(flags_of("no options here").is_empty());
        assert_eq!(flags_of("-x"), ["-x"]);
    }
}
