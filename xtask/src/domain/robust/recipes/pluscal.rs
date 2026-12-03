//! As receitas que só editam o bloco `--algorithm` (PlusCal): quebrar a palavra, tirar um `end`,
//! duplicar um rótulo, apontar para rótulo/procedimento inexistente, mudar a aridade de uma macro e
//! trocar `when` por `await`. O que o `tlc2.TLC` de fato vê depende de o algoritmo estar ou não
//! dentro de um comentário no arquivo; a receita mexe no texto e a régua mede o que o jar faz.
//!
//! Nada aqui escolhe posição pelo relógio: a primeira ocorrência dentro do bloco, sempre.

use super::edit::{join, split_lines};
use super::MutationKind;

/// A região do algoritmo: da linha do `--algorithm` até o `end algorithm`; sem ele, até a linha que
/// fecha o comentário do bloco (`*)`). Depois do bloco não se edita nada.
fn region(lines: &[String]) -> Option<(usize, usize)> {
    let start = lines.iter().position(|line| line.contains("--algorithm"))?;
    let end = lines[start..]
        .iter()
        .position(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with("end algorithm") || trimmed == "*)"
        })
        .map(|offset| start + offset)
        .unwrap_or(lines.len().saturating_sub(1));
    Some((start, end))
}

/// O primeiro índice da região cuja linha satisfaz `predicate`.
fn find(
    lines: &[String],
    region: (usize, usize),
    predicate: impl Fn(&str) -> bool,
) -> Option<usize> {
    let last = region.1.min(lines.len().saturating_sub(1));
    (region.0..=last).find(|index| predicate(&lines[*index]))
}

/// Um rótulo do PlusCal: um identificador seguido de `:` e um espaço, no começo da linha.
fn is_label(line: &str) -> bool {
    let trimmed = line.trim_start();
    let mut chars = trimmed.char_indices();
    let Some((_, first)) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    for (at, ch) in chars {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            continue;
        }
        return ch == ':' && trimmed[at + 1..].starts_with([' ', '\t']);
    }
    false
}

/// O identificador que começa em `at` (pulando o espaço): onde ele começa e quantos bytes tem.
fn name_after(line: &str, at: usize) -> Option<(usize, usize)> {
    let rest = &line[at..];
    let start = rest.len() - rest.trim_start().len();
    let len = rest[start..]
        .chars()
        .take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
        .count();
    (len > 0).then_some((at + start, len))
}

/// O nome da macro ou do procedimento que a linha chama depois de `keyword`.
fn replace_name(line: &mut String, keyword: &str, new: &str) -> Option<()> {
    let at = line.find(keyword)?;
    let (name_at, len) = name_after(line, at + keyword.len())?;
    line.replace_range(name_at..name_at + len, new);
    Some(())
}

/// O fim da primeira declaração de variável: o primeiro `,` ou `;` fora de parênteses, colchetes
/// e chaves. `None` quando a declaração continua na linha seguinte.
fn declaration_end(line: &str, at: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (offset, ch) in line[at..].char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' | ';' if depth == 0 => return Some(at + offset),
            _ => {}
        }
    }
    None
}

/// A edição da receita, ou `None` quando a spec não tem o trecho que ela edita.
pub(super) fn edit(kind: MutationKind, text: &str) -> Option<Vec<u8>> {
    let mut lines = split_lines(text);
    let region = region(&lines)?;
    match kind {
        MutationKind::PcalBreakAlgorithm => {
            let at = lines[region.0].find("--algorithm")?;
            lines[region.0].replace_range(at..at + "--algorithm".len(), "--algorthm");
        }
        MutationKind::PcalDropEndAlgorithm => {
            let index = find(&lines, region, |line| {
                line.trim_start().starts_with("end algorithm")
            })?;
            lines.remove(index);
        }
        MutationKind::PcalDropEndIf => {
            let index = find(&lines, region, |line| {
                line.trim_start().starts_with("end if")
            })?;
            lines.remove(index);
        }
        MutationKind::PcalDropEndWhile => {
            let index = find(&lines, region, |line| {
                line.trim_start().starts_with("end while")
            })?;
            lines.remove(index);
        }
        MutationKind::PcalDropOr => {
            let index = find(&lines, region, |line| {
                let trimmed = line.trim_start();
                trimmed == "or" || trimmed.starts_with("or ") || trimmed.starts_with("or\t")
            })?;
            lines.remove(index);
        }
        MutationKind::PcalDuplicateLabel => {
            let index = find(&lines, region, is_label)?;
            let copy = lines[index].clone();
            lines.insert(index + 1, copy);
        }
        MutationKind::PcalGotoMissing => {
            let index = find(&lines, region, |line| line.contains("goto "))?;
            replace_name(&mut lines[index], "goto ", "NaoExiste")?;
        }
        MutationKind::PcalMacroArity => {
            let index = find(&lines, region, |line| {
                line.trim_start().starts_with("macro ")
            })?;
            let line = &mut lines[index];
            let at = line.find("macro ")?;
            let (_, _) = name_after(line, at + "macro ".len())?;
            let open = line.find('(')?;
            let close = line[open..].find(')')? + open;
            let extra = if line[open + 1..close].trim().is_empty() {
                "x"
            } else {
                ", x"
            };
            line.insert_str(close, extra);
        }
        MutationKind::PcalCallMissing => {
            let index = find(&lines, region, |line| line.contains("call "))?;
            replace_name(&mut lines[index], "call ", "NaoExiste")?;
        }
        MutationKind::PcalAwaitForWhen => {
            let index = find(&lines, region, |line| line.contains("when "))?;
            let at = lines[index].find("when ")?;
            lines[index].replace_range(at..at + "when".len(), "await");
        }
        MutationKind::PcalDuplicateGlobalVar => {
            let index = find(&lines, region, |line| {
                let trimmed = line.trim_start();
                trimmed.starts_with("variables ") || trimmed.starts_with("variable ")
            })?;
            let line = &mut lines[index];
            let keyword = if line.trim_start().starts_with("variables ") {
                "variables "
            } else {
                "variable "
            };
            let at = line.find(keyword)? + keyword.len();
            let end = declaration_end(line, at)?;
            let declaration = line[at..end].trim().to_string();
            if declaration.is_empty() {
                return None;
            }
            line.insert_str(end, &format!(", {declaration} "));
        }
        _ => return None,
    }
    Some(join(&lines))
}
