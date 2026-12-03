//! As edições de texto que as receitas aplicam ao `.tla` e ao `.cfg`: inserir um bloco depois do
//! `EXTENDS`, apagar/duplicar linha, tirar token, trocar caracteres, injetar byte inválido e editar
//! uma configuração. Nenhuma escolha usa o relógio: o xorshift do chamador decide a posição.

use super::Rng;

pub(super) fn bare_name(name: &str) -> &str {
    name.strip_suffix(".tla").unwrap_or(name)
}

/// Insere um bloco no corpo do módulo, depois do `EXTENDS` (que precisa continuar sendo a
/// primeira declaração) ou, sem ele, depois da linha do módulo.
pub(super) fn insert_in_body(text: &str, block: &str) -> Vec<u8> {
    let mut lines = split_lines(text);
    let at = lines
        .iter()
        .position(|line| line.trim_start().starts_with("EXTENDS"))
        .map(|index| index + 1)
        .unwrap_or(if lines.is_empty() { 0 } else { 1 });
    for (offset, line) in block.lines().enumerate() {
        lines.insert(at + offset, line.to_string());
    }
    join(&lines)
}

/// Uma linha que define um operador de nome simples (`Nome == ...`), ignorando declarações.
pub(super) fn is_definition(line: &str) -> bool {
    const KEYWORDS: [&str; 9] = [
        "CONSTANT",
        "VARIABLE",
        "EXTENDS",
        "ASSUME",
        "THEOREM",
        "INSTANCE",
        "RECURSIVE",
        "LOCAL",
        "LEMMA",
    ];
    let trimmed = line.trim_start();
    let Some(first) = trimmed.chars().next() else {
        return false;
    };
    if !first.is_ascii_alphabetic() || !trimmed.contains("==") {
        return false;
    }
    let name: String = trimmed
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    !KEYWORDS.contains(&name.as_str())
}

/// Duplica a primeira definição do módulo; sem nenhuma, cria duas definições iguais.
pub(super) fn duplicate_definition(text: &str) -> Vec<u8> {
    let mut lines = split_lines(text);
    match lines.iter().position(|line| is_definition(line)) {
        Some(index) => {
            let copy = lines[index].clone();
            lines.insert(index + 1, copy);
            join(&lines)
        }
        None => insert_in_body(text, "Dup == 1\nDup == 1"),
    }
}

/// O nome do primeiro operador de um parâmetro só (`F(x) == ...`), para a chamada de aridade
/// errada.
pub(super) fn unary_operator(text: &str) -> Option<String> {
    for line in text.lines() {
        let trimmed = line.trim_start();
        let name: String = trimmed
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if name.is_empty() || !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
            continue;
        }
        let Some(rest) = trimmed[name.len()..].strip_prefix('(') else {
            continue;
        };
        let Some(end) = rest.find(')') else {
            continue;
        };
        let params = &rest[..end];
        if params.contains(',') || params.trim().is_empty() {
            continue;
        }
        if rest[end + 1..].trim_start().starts_with("==") {
            return Some(name);
        }
    }
    None
}

/// Apaga a atribuição de uma constante do `.cfg`; sem atribuição, acrescenta uma constante que a
/// spec não declara (o jar recusa de forma estruturada).
pub(super) fn missing_constant(text: &str) -> Vec<u8> {
    let mut lines = split_lines(text);
    let assignment = lines.iter().position(|line| {
        let trimmed = line.trim_start();
        trimmed
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic())
            && trimmed.contains(" = ")
    });
    match assignment {
        Some(index) => {
            lines.remove(index);
            join(&lines)
        }
        None => format!("{text}\nCONSTANT\nFaltando = 1\n").into_bytes(),
    }
}

/// Apaga o `INIT` (ou a `SPECIFICATION`, quando a configuração não tem `INIT`): o `.cfg` fica sem
/// ponto de partida.
pub(super) fn no_init(text: &str) -> Vec<u8> {
    let mut lines = split_lines(text);
    let init = lines.iter().position(|line| {
        let trimmed = line.trim_start();
        trimmed == "INIT" || trimmed.starts_with("INIT ")
    });
    let index = init.or_else(|| {
        lines
            .iter()
            .position(|line| line.trim_start().starts_with("SPECIFICATION"))
    });
    match index {
        Some(index) => {
            lines.remove(index);
            join(&lines)
        }
        None => format!("INIT NaoExiste\n{text}").into_bytes(),
    }
}

/// Duplica a linha da `SPECIFICATION`; sem ela, acrescenta uma que nomeia um operador inexistente.
pub(super) fn duplicate_specification(text: &str) -> Vec<u8> {
    let mut lines = split_lines(text);
    let spec = lines
        .iter()
        .position(|line| line.trim_start().starts_with("SPECIFICATION"));
    match spec {
        Some(index) => {
            let copy = lines[index].clone();
            lines.insert(index + 1, copy);
            join(&lines)
        }
        None => format!("SPECIFICATION Spec\n{text}").into_bytes(),
    }
}

/// Troca o valor de uma atribuição de constante por um conjunto de strings (tipo errado); sem
/// atribuição, acrescenta uma constante de tipo errado.
pub(super) fn wrong_type_constant(text: &str, _rng: &mut Rng) -> Vec<u8> {
    let mut lines = split_lines(text);
    let assignment = lines.iter().position(|line| {
        let trimmed = line.trim_start();
        trimmed.contains(" = ")
            && trimmed
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic())
    });
    match assignment {
        Some(index) => {
            let name: String = lines[index]
                .trim_start()
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            lines[index] = format!("{name} = {{\"tipo_errado\"}}");
            join(&lines)
        }
        None => format!("{text}\nCONSTANT\nX = {{\"tipo_errado\"}}\n").into_bytes(),
    }
}

/// Uma spec sintética com uma expressão só, para testar o limite do analisador/avaliador. O
/// `.cfg` que a acompanha (`INIT Init`/`NEXT Next`) força a avaliação da expressão.
pub(super) fn synthetic_module(module: &str, expression: &str) -> Vec<u8> {
    format!(
        "---- MODULE {module} ----\nEXTENDS Integers\nVARIABLE x\n\
         Init == x = {expression}\nNext == x' = x\n====\n"
    )
    .into_bytes()
}

pub(super) fn nested_expression(depth: usize) -> String {
    format!("{}1{}", "(".repeat(depth), ")".repeat(depth))
}

pub(super) fn split_lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_string).collect()
}

pub(super) fn join(lines: &[String]) -> Vec<u8> {
    let mut out = String::new();
    for line in lines {
        out.push_str(line);
        out.push('\n');
    }
    out.into_bytes()
}

pub(super) fn truncate_lines(text: &str, percent: usize) -> Vec<u8> {
    let lines = split_lines(text);
    let keep = (lines.len() * percent / 100).max(1).min(lines.len());
    join(&lines[..keep])
}

/// Remove uma linha do corpo (nunca a primeira, que abre o módulo).
pub(super) fn delete_line(text: &str, rng: &mut Rng) -> Vec<u8> {
    let mut lines = split_lines(text);
    if lines.len() <= 1 {
        return join(&[]);
    }
    let index = 1 + rng.below(lines.len() - 1);
    lines.remove(index);
    join(&lines)
}

/// Duplica uma linha não vazia do corpo, logo depois dela.
pub(super) fn duplicate_line(text: &str, rng: &mut Rng) -> Vec<u8> {
    let lines = split_lines(text);
    let candidates: Vec<usize> = (1..lines.len())
        .filter(|index| !lines[*index].trim().is_empty())
        .collect();
    if candidates.is_empty() {
        return join(&lines);
    }
    let index = candidates[rng.below(candidates.len())];
    let mut out = lines;
    out.insert(index + 1, out[index].clone());
    join(&out)
}

/// Tira a primeira ocorrência de um token que a sintaxe exige. Os tokens são tentados em ordem
/// determinística; se nenhum aparecer, cai para a vírgula.
pub(super) fn drop_token(text: &str, rng: &mut Rng) -> Vec<u8> {
    const TOKENS: [&str; 6] = ["THEN", "ELSE", "/\\", "=>", "=", ";"];
    let start = rng.below(TOKENS.len());
    let mut lines = split_lines(text);
    for offset in 0..TOKENS.len() {
        let token = TOKENS[(start + offset) % TOKENS.len()];
        if let Some(line) = lines.iter_mut().find(|line| line.contains(token)) {
            let at = line.find(token).unwrap_or(0);
            let mut rest = line[at + token.len()..].to_string();
            let mut head = line[..at].to_string();
            if head.ends_with(' ') && rest.starts_with(' ') {
                rest.remove(0);
            }
            if !rest.starts_with([' ', ')', ']', ',']) {
                head.push(' ');
            }
            *line = format!("{head}{rest}");
            return join(&lines);
        }
    }
    if let Some(line) = lines.iter_mut().find(|line| line.contains(',')) {
        if let Some(at) = line.find(',') {
            line.remove(at);
        }
    }
    join(&lines)
}

/// Troca dois caracteres ASCII vizinhos de uma linha: o menor estrago possível que ainda muda o
/// texto e não quebra o UTF-8.
pub(super) fn swap_chars(text: &str, rng: &mut Rng) -> Vec<u8> {
    let mut lines = split_lines(text);
    let candidates: Vec<usize> = (1..lines.len())
        .filter(|index| {
            let bytes = lines[*index].as_bytes();
            bytes.len() >= 2 && bytes.windows(2).any(|pair| pair.iter().all(u8::is_ascii))
        })
        .collect();
    if candidates.is_empty() {
        return join(&lines);
    }
    let index = candidates[rng.below(candidates.len())];
    let line = &lines[index];
    let pairs: Vec<usize> = line
        .as_bytes()
        .windows(2)
        .enumerate()
        .filter(|(_, pair)| pair.iter().all(u8::is_ascii) && pair[0] != pair[1])
        .map(|(at, _)| at)
        .collect();
    if pairs.is_empty() {
        return join(&lines);
    }
    let at = pairs[rng.below(pairs.len())];
    let mut bytes = lines[index].clone().into_bytes();
    bytes.swap(at, at + 1);
    lines[index] = String::from_utf8_lossy(&bytes).into_owned();
    join(&lines)
}

/// Injeta o byte `0xFF` no começo de uma linha do corpo: o arquivo deixa de ser UTF-8 válido.
pub(super) fn inject_invalid_byte(text: &str, rng: &mut Rng) -> Vec<u8> {
    let lines = split_lines(text);
    if lines.is_empty() {
        return vec![0xFF];
    }
    let index = 1 + rng.below(lines.len());
    let mut bytes = join(&lines);
    let mut at = 0;
    for line in lines.iter().take(index) {
        at += line.len() + 1;
    }
    bytes.insert(at.min(bytes.len()), 0xFF);
    bytes
}

/// Insere uma linha Unicode (válida) antes de uma linha do corpo.
pub(super) fn insert_line(text: &str, line: &str, rng: &mut Rng) -> Vec<u8> {
    let mut lines = split_lines(text);
    if lines.is_empty() {
        return join(&[line.to_string()]);
    }
    let index = 1 + rng.below(lines.len());
    lines.insert(index, line.to_string());
    join(&lines)
}
