//! Classificação de uma spec por recurso (tags), a partir da pasta, do `.cfg` e do `.tla`.
//!
//! É detecção textual simples e determinística, suficiente para contar e agrupar o corpus;
//! não substitui o analisador semântico, que só existirá nos cards seguintes.

use std::collections::BTreeSet;

/// Palavra-chave do `.cfg` (primeiro token da linha) e a tag que ela gera.
const CFG_KEYWORDS: &[(&str, &str)] = &[
    ("SPECIFICATION", "SPECIFICATION"),
    ("INIT", "INIT"),
    ("NEXT", "NEXT"),
    ("INVARIANT", "INVARIANT"),
    ("INVARIANTS", "INVARIANT"),
    ("PROPERTY", "PROPERTY"),
    ("PROPERTIES", "PROPERTY"),
    ("CONSTANT", "CONSTANT"),
    ("CONSTANTS", "CONSTANT"),
    ("CONSTRAINT", "CONSTRAINT"),
    ("CONSTRAINTS", "CONSTRAINT"),
    ("ACTION_CONSTRAINT", "ACTION_CONSTRAINT"),
    ("ACTION_CONSTRAINTS", "ACTION_CONSTRAINT"),
    ("SYMMETRY", "SYMMETRY"),
    ("VIEW", "VIEW"),
    ("ALIAS", "ALIAS"),
    ("POSTCONDITION", "POSTCONDITION"),
    ("CHECK_DEADLOCK", "CHECK_DEADLOCK"),
];

/// Palavras do `.tla` (fora de comentários) e a tag que elas geram.
const CODE_WORDS: &[(&str, &str)] = &[
    ("INSTANCE", "tla:instance"),
    ("RECURSIVE", "tla:recursive"),
    ("CHOOSE", "tla:choose"),
    ("LAMBDA", "tla:lambda"),
    ("THEOREM", "tla:proof"),
    ("PROOF", "tla:proof"),
    ("TLCGet", "tla:tlc-builtin"),
    ("TLCSet", "tla:tlc-builtin"),
    ("Print", "tla:tlc-builtin"),
    ("PrintT", "tla:tlc-builtin"),
    ("Assert", "tla:tlc-builtin"),
];

/// `rel_dir` é a pasta da spec relativa à raiz do corpus (vazia na raiz).
pub fn detect(rel_dir: &str, tla: &str, cfg: &str) -> Vec<String> {
    let mut tags = BTreeSet::new();
    let top = rel_dir
        .split('/')
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("root");
    tags.insert(format!("dir:{top}"));

    for line in cfg.lines() {
        let first = line.split_whitespace().next().unwrap_or("");
        if let Some((_, tag)) = CFG_KEYWORDS.iter().find(|(keyword, _)| *keyword == first) {
            tags.insert(format!("cfg:{tag}"));
        }
    }

    // PlusCal vive dentro de um comentário de bloco, então é detectado no texto cru.
    if tla.contains("--algorithm") || tla.contains("--fair algorithm") {
        tags.insert("tla:pluscal".to_string());
    }

    let code = strip_comments(tla);
    for module in extended_modules(&code) {
        tags.insert(format!("tla:extends:{module}"));
    }
    for (word, tag) in CODE_WORDS {
        if contains_word(&code, word) {
            tags.insert((*tag).to_string());
        }
    }
    if has_liveness_operators(&code) {
        tags.insert("tla:liveness-ops".to_string());
    }
    tags.into_iter().collect()
}

/// Camada de escopo do projeto a que a spec pertence (L1+L2, L3 liveness, L4 PlusCal).
pub fn scope_of(tags: &[String]) -> &'static str {
    let has = |tag: &str| tags.iter().any(|t| t == tag);
    if has("tla:pluscal") {
        "L4"
    } else if has("tla:liveness-ops") || has("cfg:PROPERTY") {
        "L3"
    } else {
        "L1+L2"
    }
}

/// Remove `\* ...` e `(* ... *)` (com aninhamento), preservando as quebras de linha.
fn strip_comments(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if depth == 0 && c == '\\' && next == Some('*') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '(' && next == Some('*') {
            depth += 1;
            i += 2;
            continue;
        }
        if depth > 0 && c == '*' && next == Some(')') {
            depth -= 1;
            i += 2;
            continue;
        }
        if depth == 0 || c == '\n' {
            out.push(c);
        }
        i += 1;
    }
    out
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn contains_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + word.len()..].chars().next();
        !before.is_some_and(is_ident) && !after.is_some_and(is_ident)
    })
}

/// `<>`, `~>`, `WF_` ou `SF_`. O `<>` de `<<>>` (tupla vazia) não conta.
fn has_liveness_operators(code: &str) -> bool {
    let diamond = code.match_indices("<>").any(|(at, _)| {
        let before = code[..at].chars().next_back();
        let after = code[at + 2..].chars().next();
        before != Some('<') && after != Some('>')
    });
    let fairness = ["WF_", "SF_"].iter().any(|op| {
        code.match_indices(op)
            .any(|(at, _)| !code[..at].chars().next_back().is_some_and(is_ident))
    });
    diamond || fairness || code.contains("~>")
}

/// Módulos de `EXTENDS a, b,\n c`, inclusive quando a lista continua na linha seguinte.
fn extended_modules(code: &str) -> Vec<String> {
    let mut modules = Vec::new();
    let mut lines = code.lines();
    while let Some(line) = lines.next() {
        let Some(rest) = line.trim_start().strip_prefix("EXTENDS") else {
            continue;
        };
        let mut pending = rest.to_string();
        loop {
            modules.extend(
                pending
                    .split(',')
                    .map(str::trim)
                    .filter(|n| !n.is_empty())
                    .map(String::from),
            );
            if !pending.trim_end().ends_with(',') {
                break;
            }
            match lines.next() {
                Some(next) => pending = next.to_string(),
                None => break,
            }
        }
    }
    modules
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has(tags: &[String], tag: &str) -> bool {
        tags.iter().any(|t| t == tag)
    }

    #[test]
    fn cfg_keywords_and_plurals_map_to_one_tag() {
        let tags = detect(
            "",
            "",
            "CONSTANTS\n  N = 3\nINVARIANTS Inv\nSPECIFICATION Spec\n",
        );
        assert!(has(&tags, "cfg:CONSTANT"));
        assert!(has(&tags, "cfg:INVARIANT"));
        assert!(has(&tags, "cfg:SPECIFICATION"));
        assert!(!has(&tags, "cfg:PROPERTY"));
    }

    #[test]
    fn pluscal_is_found_inside_a_block_comment() {
        let tags = detect(
            "pcal",
            "(* --algorithm Foo begin skip; end algorithm; *)",
            "",
        );
        assert!(has(&tags, "tla:pluscal"));
        assert_eq!(scope_of(&tags), "L4");
    }

    #[test]
    fn empty_tuple_is_not_a_diamond() {
        assert!(!has(
            &detect("", "Init == x = <<>>", ""),
            "tla:liveness-ops"
        ));
        assert!(has(&detect("", "Live == <>P", ""), "tla:liveness-ops"));
        assert!(has(&detect("", "Live == P ~> Q", ""), "tla:liveness-ops"));
        assert!(has(
            &detect("", "Fair == WF_vars(Next)", ""),
            "tla:liveness-ops"
        ));
    }

    #[test]
    fn keywords_inside_comments_are_ignored() {
        let tags = detect(
            "",
            "\\* INSTANCE here\n(* CHOOSE (* nested *) RECURSIVE *)\nInit == TRUE",
            "",
        );
        assert!(!has(&tags, "tla:instance"));
        assert!(!has(&tags, "tla:choose"));
        assert!(!has(&tags, "tla:recursive"));
    }

    #[test]
    fn extends_list_may_span_lines() {
        let tags = detect("", "EXTENDS Naturals, TLC,\n  Sequences\nInit == TRUE", "");
        assert!(has(&tags, "tla:extends:Naturals"));
        assert!(has(&tags, "tla:extends:TLC"));
        assert!(has(&tags, "tla:extends:Sequences"));
    }

    #[test]
    fn directory_tag_uses_the_first_component() {
        assert!(has(&detect("suite/sub", "", ""), "dir:suite"));
        assert!(has(&detect("", "", ""), "dir:root"));
    }

    #[test]
    fn scope_defaults_to_l1_l2_and_liveness_is_l3() {
        assert_eq!(
            scope_of(&detect("", "Init == TRUE", "SPECIFICATION Spec")),
            "L1+L2"
        );
        assert_eq!(scope_of(&detect("", "Init == TRUE", "PROPERTY Live")), "L3");
    }
}
