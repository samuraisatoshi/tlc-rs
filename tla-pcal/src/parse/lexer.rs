//! O tokenizador do algoritmo PlusCal (porte de 'Tokenize.GetAlgorithmToken' e 'TokenizeExpr').
//!
//! Um operador é o maior símbolo embutido do TLA+ que casa; um identificador começa com letra ou
//! '_', e um número seguido de letra é identificador (como em '2start').

/// Os operadores que o tokenizador do jar reconhece como um único token.
const OPERATORS: &[&str] = &[
    "(\\X)", ">>_", "::=", "-+->", "<=>", "]_", "<:", ":>", ":=", "=>", "~>", "^+", "^*", "^#",
    "(+)", "(-)", "(.)", "(/)", "/\\", "\\/", "||", "&&", "++", "--", "**", "//", "^^", "|->",
    "|-", "|=", "-|", "=|", "[]", "..", "...", "$$", "??", "%%", "##", "@@", "!!", "-.", "==",
    "->", "<-", "<>", ">=", "<=", "=<", "/=", "<<", ">>", "(", ")", "[", "]", "{", "}", ",", ";",
    ".", "=", "#", "<", ">", ":", "-", "+", "*", "/", "^", "|", "&", "'", "!", "%", "@", "$", "?",
    "~", "\\",
];

/// Terminadores de expressão do jar (TokenizeExpr); ';' e ',' só no nível zero.
pub(super) const EXPR_STOPS: &[&str] = &[
    ";",
    ",",
    ":=",
    "||",
    "then",
    "do",
    "else",
    "elsif",
    "or",
    "end",
    "begin",
    "variable",
    "variables",
    "while",
    "if",
    "either",
    "with",
    "call",
    "return",
    "goto",
    "print",
    "assert",
    "skip",
    "procedure",
    "define",
    "process",
    "fair",
];

#[derive(Debug, Clone)]
pub(crate) struct Tok {
    pub(crate) text: String,
    pub(crate) kind: u8,
    /// Linha e coluna 1-based do primeiro caractere no arquivo inteiro, como o `PcalCharReader`.
    pub(crate) line: usize,
    pub(crate) col: usize,
}

fn starts_with(chars: &[char], at: usize, text: &str) -> bool {
    text.chars()
        .enumerate()
        .all(|(index, candidate)| chars.get(at + index) == Some(&candidate))
}

/// A linha e a coluna (1-based) de cada índice de caractere do texto.
fn positions(chars: &[char]) -> Vec<(usize, usize)> {
    let mut out = Vec::with_capacity(chars.len() + 1);
    let mut line = 1;
    let mut col = 1;
    for ch in chars {
        out.push((line, col));
        if *ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    out.push((line, col));
    out
}

pub(super) fn lex(text: &str, start: usize) -> Result<Vec<Tok>, String> {
    use crate::token::{BUILTIN, IDENT, NUMBER, STRING};

    let chars: Vec<char> = text.chars().collect();
    let positions = positions(&chars);
    let mut at = start;
    let mut tokens = Vec::new();
    while at < chars.len() {
        let ch = chars[at];
        let (line, col) = positions[at];
        if ch == '\n' || ch.is_whitespace() {
            at += 1;
            continue;
        }
        if ch == '\\' && chars.get(at + 1) == Some(&'*') {
            while at < chars.len() && chars[at] != '\n' {
                at += 1;
            }
            continue;
        }
        if ch == '(' && chars.get(at + 1) == Some(&'*') {
            at += 2;
            let mut depth = 1;
            while at < chars.len() && depth > 0 {
                if chars[at] == '(' && chars.get(at + 1) == Some(&'*') {
                    depth += 1;
                    at += 2;
                } else if chars[at] == '*' && chars.get(at + 1) == Some(&')') {
                    depth -= 1;
                    at += 2;
                } else {
                    at += 1;
                }
            }
            continue;
        }
        if ch == '"' {
            at += 1;
            let begin = at;
            while at < chars.len() && chars[at] != '"' {
                if chars[at] == '\\' {
                    at += 2;
                } else {
                    at += 1;
                }
            }
            let text: String = chars[begin..at.min(chars.len())].iter().collect();
            at += 1;
            tokens.push(Tok {
                text,
                kind: STRING,
                line,
                col,
            });
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let begin = at;
            while at < chars.len() && (chars[at].is_ascii_alphanumeric() || chars[at] == '_') {
                at += 1;
            }
            let text: String = chars[begin..at].iter().collect();
            tokens.push(Tok {
                text,
                kind: IDENT,
                line,
                col,
            });
            continue;
        }
        if ch.is_ascii_digit() {
            let begin = at;
            while at < chars.len() && chars[at].is_ascii_digit() {
                at += 1;
            }
            let mut kind = NUMBER;
            if matches!(chars.get(at), Some(next) if next.is_ascii_alphabetic() || *next == '_') {
                while at < chars.len() && (chars[at].is_ascii_alphanumeric() || chars[at] == '_') {
                    at += 1;
                }
                kind = IDENT;
            }
            let text: String = chars[begin..at].iter().collect();
            tokens.push(Tok {
                text,
                kind,
                line,
                col,
            });
            continue;
        }
        if ch == '\\' && matches!(chars.get(at + 1), Some(next) if next.is_ascii_alphabetic()) {
            let begin = at;
            at += 1;
            while at < chars.len() && chars[at].is_ascii_alphabetic() {
                at += 1;
            }
            let text: String = chars[begin..at].iter().collect();
            tokens.push(Tok {
                text,
                kind: BUILTIN,
                line,
                col,
            });
            continue;
        }
        let mut best = 0;
        for operator in OPERATORS {
            if operator.chars().count() > best && starts_with(&chars, at, operator) {
                best = operator.chars().count();
            }
        }
        if best > 0 {
            let text: String = chars[at..at + best].iter().collect();
            tokens.push(Tok {
                text,
                kind: BUILTIN,
                line,
                col,
            });
            at += best;
            continue;
        }
        tokens.push(Tok {
            text: ch.to_string(),
            kind: BUILTIN,
            line,
            col,
        });
        at += 1;
    }
    Ok(tokens)
}
