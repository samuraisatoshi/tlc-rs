//! A impressão de expressões do gerador: o `TLAExpr.toStringVector` do jar e o `addExprToTLA`.

use std::collections::BTreeSet;

use crate::expr::Expr;
use crate::token::{Token, IDENT, STRING};

use super::changed::Changed;
use super::writer::Writer;

/// `toStringVector`: uma string por linha da expressão, com o espaçamento das colunas.
/// Com `changed`, as variáveis já atribuídas saem com o `'` do `AddSubscriptsToExpr`.
pub fn to_lines(expr: &Expr, changed: Option<&Changed>) -> Vec<String> {
    let bound = bound_names(expr);
    let mut lines = Vec::new();
    let mut previous: Option<&Token> = None;
    for tokens in &expr.lines {
        let mut line = String::new();
        let mut last: Option<&Token> = None;
        for (index, token) in tokens.iter().enumerate() {
            match last {
                None => line.push_str(&spaces(token.column)),
                Some(prev) => {
                    let gap = token
                        .column
                        .saturating_sub(prev.column)
                        .saturating_sub(prev.width());
                    line.push_str(&spaces(gap));
                }
            }
            let next = tokens.get(index + 1);
            line.push_str(&rendered(token, previous, next, changed, &bound));
            last = Some(token);
            previous = Some(token);
        }
        lines.push(line);
    }
    lines
}

/// O texto do token, com aspas na cadeia e o `'` da variável atribuída. O rótulo de um
/// record não leva o `'` (o `findNextInstanceIn` do jar o ignora).
fn rendered(
    token: &Token,
    last: Option<&Token>,
    next: Option<&Token>,
    changed: Option<&Changed>,
    bound: &BTreeSet<String>,
) -> String {
    if token.kind == STRING {
        return format!("\"{}\"", token.text);
    }
    let after_dot = last.map(|prev| prev.text == ".").unwrap_or(false);
    let record = last
        .map(|prev| prev.text == "[" || prev.text == ",")
        .unwrap_or(false)
        && next
            .map(|one| (one.text == ":" || one.text == "|->") && one.kind != STRING)
            .unwrap_or(false);
    let prime = changed
        .map(|changed| {
            token.kind == IDENT
                && !after_dot
                && !record
                && !bound.contains(&token.text)
                && changed.is_changed(&token.text)
        })
        .unwrap_or(false);
    if prime {
        format!("{}'", token.text)
    } else {
        token.text.clone()
    }
}

/// Os nomes que um `\A`/`\E` liga antes do `\in`: não levam `'`.
fn bound_names(expr: &Expr) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for tokens in &expr.lines {
        let mut in_binder = false;
        for token in tokens {
            match token.text.as_str() {
                "\\A" | "\\E" | "\\forall" | "\\exists" => in_binder = true,
                "\\in" if in_binder => in_binder = false,
                _ if in_binder && token.kind == IDENT => {
                    names.insert(token.text.clone());
                }
                _ => {}
            }
        }
    }
    names
}

/// `addExprToTLA`: junta a primeira linha à linha em construção e as demais com a mesma
/// indentação da primeira.
pub fn add_expr(writer: &mut Writer, expr: &Expr, changed: Option<&Changed>) {
    let lines = to_lines(expr, changed);
    if lines.is_empty() {
        return;
    }
    let indent = writer.next_len();
    let mut next = 0;
    if indent != 0 {
        writer.token(&lines[0]);
        next = 1;
        if lines.len() > 1 {
            writer.end();
        }
    }
    if lines.len() > 1 {
        let pad = spaces(indent);
        while next < lines.len() - 1 {
            writer.line(&format!("{pad}{}", lines[next]));
            next += 1;
        }
        writer.token(&format!("{pad}{}", lines[next]));
    } else if indent == 0 {
        writer.token(&lines[0]);
    }
}

pub fn spaces(n: usize) -> String {
    " ".repeat(n)
}

/// `NeedsParentheses`: o varredor de caracteres do jar sobre a primeira linha da expressão.
/// Ele põe parênteses quando um operador perigoso aparece fora de parênteses.
pub fn needs_parentheses(lines: &[String]) -> bool {
    let characters: Vec<char> = match lines.first() {
        Some(line) => line.chars().collect(),
        None => return false,
    };
    let mut depth: i32 = 0;
    let mut in_string = false;
    let mut index = 0;
    while index < characters.len() {
        let current = characters[index];
        if in_string {
            match current {
                '"' => in_string = false,
                '\\' => index += 1,
                _ => {}
            }
            index += 1;
            continue;
        }
        let next = characters.get(index + 1).copied().unwrap_or(' ');
        let (mut left, mut right, mut may) = (false, false, false);
        match current {
            '"' => in_string = true,
            '=' | '#' => may = true,
            '<' if next == '<' => {
                index += 1;
                left = true;
            }
            '>' if next == '>' => {
                index += 1;
                right = true;
            }
            '<' | '>' => may = true,
            '|' => may = next == '-' || (index > 0 && characters[index - 1] == '-'),
            '\\' => may = !(next == ' ' || next == 'o' || next == 'X'),
            '/' => may = next == '\\',
            '(' | '[' | '{' => left = true,
            ')' | ']' | '}' => right = true,
            _ => {}
        }
        if may && depth == 0 {
            return true;
        }
        if left {
            depth += 1;
        }
        if right {
            if depth == 0 {
                return true;
            }
            depth -= 1;
        }
        index += 1;
    }
    in_string
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expr(tokens: &[(&str, usize, u8)]) -> Expr {
        Expr::new(vec![tokens
            .iter()
            .map(|(text, column, kind)| Token::new(*text, *column, *kind))
            .collect()])
    }

    #[test]
    fn spacing_comes_from_the_columns_and_strings_keep_their_quotes() {
        let e = expr(&[("x", 0, IDENT), ("=", 2, 1), ("a", 4, STRING)]);
        assert_eq!(to_lines(&e, None), vec!["x = \"a\""]);
    }

    #[test]
    fn an_assigned_variable_is_printed_primed() {
        let mut changed = Changed::new(vec!["x".to_string(), "y".to_string()]);
        changed.set("x");
        let e = expr(&[("x", 0, IDENT), ("+", 2, 1), ("y", 4, IDENT)]);
        assert_eq!(to_lines(&e, Some(&changed)), vec!["x' + y"]);
    }

    #[test]
    fn a_bound_name_is_not_primed() {
        let mut changed = Changed::new(vec!["x".to_string()]);
        changed.set("x");
        let e = expr(&[
            ("\\A", 0, 1),
            ("x", 3, IDENT),
            ("\\in", 5, 1),
            ("S", 9, IDENT),
            (":", 11, 1),
            ("x", 13, IDENT),
        ]);
        assert_eq!(to_lines(&e, Some(&changed)), vec!["\\A x \\in S : x"]);
    }

    #[test]
    fn a_field_name_after_a_dot_is_not_primed() {
        let mut changed = Changed::new(vec!["x".to_string()]);
        changed.set("x");
        let e = expr(&[("a", 0, IDENT), (".", 1, 1), ("x", 2, IDENT)]);
        assert_eq!(to_lines(&e, Some(&changed)), vec!["a.x"]);
    }
}
