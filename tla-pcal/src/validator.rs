//! As mensagens que o `pcal.Validator` escreve ao conferir a tradução de uma unidade de parse.
//!
//! Porte do que o `pcal/Validator.java` faz escrever durante `validate`: `Labels added.` do
//! `ParseAlgorithm.GetAlgorithm` (`ParseAlgorithm.java:448/533`, sem prefixo), `Warning: symbols
//! were renamed.` do `PCalTLAGenerator.removeNameConflicts` (`PCalTLAGenerator.java:50`) e, por
//! fim, o aviso de divergência que o `SpecObj.validateParseUnit` imprime a partir do conjunto de
//! resultados (`SpecObj.java:1012-1047`), nesta ordem e só quando há o que dizer.

#[cfg(test)]
mod tests;

use crate::crc::checksum;
use crate::parse::{parse_module, untab};
use crate::report::renames;

/// Se a linha do `BEGIN TRANSLATION` traz os dois CRC32 no formato do `CHECKSUM_PATTERN`: o
/// critério do validador para haver o que comparar.
pub fn has_checksum(text: &str) -> bool {
    let untabbed = untab(text);
    let de_tabbed: Vec<&str> = untabbed.lines().collect();
    let Some(begin) = find_token_pair(&de_tabbed, 0, "BEGIN", "TRANSLATION") else {
        return false;
    };
    de_tabbed
        .get(begin)
        .is_some_and(|line| stored_checksums(line).is_some())
}

/// O que o validador escreve para o texto de um módulo, na ordem do jar, e nada quando não há o
/// que validar: sem o bloco de tradução ou sem algoritmo o jar também não escreve nada.
pub fn messages(text: &str, module: &str) -> Vec<String> {
    let untabbed = untab(text);
    let de_tabbed: Vec<&str> = untabbed.lines().collect();
    let raw: Vec<&str> = text.lines().collect();
    let Some(begin) = find_token_pair(&de_tabbed, 0, "BEGIN", "TRANSLATION") else {
        return Vec::new();
    };
    let Some(end) = find_token_pair(&de_tabbed, begin + 1, "END", "TRANSLATION") else {
        return Vec::new();
    };
    let parsed = match parse_module(before_closing(&untabbed)) {
        Ok(parsed) => parsed,
        // O jar segue depois do erro com o AST vazio (`Validator.java:228-248`): o
        // `checksum(ast.toString())` vira `checksum("")` e o aviso sai depois do erro.
        Err(error) if error.starts_with(crate::error::UNRECOVERABLE) => {
            let mut out = Vec::new();
            let warning = divergence(&de_tabbed, &raw, begin, end, "", module);
            error_then_warning(&mut out, warning, &error);
            return out;
        }
        // Sem equivalente medido: o jar escreveria o erro irrecuperável do `PcalDebug`.
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    // `ParseAlgorithm.java:444` (multiprocesso) e `:528` (uniprocesso): o rótulo que o jar teria de
    // acrescentar é erro quando o algoritmo já tem rótulo digitado (uniprocesso) ou sempre
    // (multiprocesso); o `reportInfo("Labels added.")` vem depois, então a linha não sai.
    if !parsed.added_labels.is_empty() {
        if !parsed.ast.procs.is_empty() || parsed.has_label {
            let block = crate::report::missing_labels(&parsed.added_labels);
            let warning = divergence(&de_tabbed, &raw, begin, end, &parsed.ast.dump(), module);
            error_then_warning(&mut out, warning, &block);
            return out;
        }
        out.push("Labels added.".to_string());
    }
    // `new PcalSymTab(ast)` lança o `errorReport` antes do `Disambiguate`: com nome repetido o jar
    // não chega a avisar das renomeações.
    if let Some(report) = renames::symbol_table_errors(&parsed.ast) {
        let block = crate::error::unrecoverable(&report);
        let warning = divergence(&de_tabbed, &raw, begin, end, &parsed.ast.dump(), module);
        error_then_warning(&mut out, warning, &block);
        return out;
    }
    if renames::symbols_were_renamed(&parsed.ast) {
        out.push("Warning: symbols were renamed.".to_string());
    }
    // `PcalTLAGenerator.translate` explode as chamadas depois do `removeNameConflicts`: a chamada
    // a um procedimento que o algoritmo não declara vira o erro irrecuperável do `ExplodeCall`.
    if let Some(error) = crate::report::missing_procedure(&parsed) {
        let warning = divergence(&de_tabbed, &raw, begin, end, &parsed.ast.dump(), module);
        error_then_warning(&mut out, warning, &error);
        return out;
    }
    // `PCalTLAGenerator.translate` roda depois do `removeNameConflicts` e explodir as chamadas:
    // a primeira atribuição a uma variável que o algoritmo não declara vira o erro do `GenAssign`.
    if let Some(error) = crate::generate::undeclared_assignment(&untabbed) {
        let warning = divergence(&de_tabbed, &raw, begin, end, &parsed.ast.dump(), module);
        error_then_warning(&mut out, warning, &error);
        return out;
    }
    if let Some(warning) = divergence(&de_tabbed, &raw, begin, end, &parsed.ast.dump(), module) {
        out.push(warning);
    }
    out
}

/// O erro do parser e, logo depois, o aviso de divergência: o `ast` do jar continuou vazio, então
/// o lado PlusCal é `checksum("")` = `"0"` (`SpecObj.java:1012-1047`).
fn error_then_warning(out: &mut Vec<String>, warning: Option<String>, error: &str) {
    // O `PcalDebug.reportError` já termina o bloco com `.\n`; o `println` do ToolIO põe o resto.
    let block = error.strip_suffix('\n').unwrap_or(error).to_string();
    out.push(block);
    if let Some(warning) = warning {
        out.push(warning);
    }
}

/// O aviso de divergência: os dois CRC32 comparados com o que está gravado na linha
/// `BEGIN TRANSLATION` (`Validator.java:252-274`), e o texto que o `SpecObj` imprime para o
/// conjunto de resultados (`SpecObj.java:1012-1043`, inclusive o `filename` do jar).
fn divergence(
    de_tabbed: &[&str],
    raw: &[&str],
    begin: usize,
    end: usize,
    pcal_dump: &str,
    module: &str,
) -> Option<String> {
    let stored = stored_checksums(de_tabbed.get(begin)?)?;
    let pcal_differs = stored
        .pcal
        .is_some_and(|value| checksum(pcal_dump) != value);
    let tla_differs = stored.tla.is_some_and(|value| {
        let translation: String = raw
            .iter()
            .skip(begin + 1)
            .take(end.saturating_sub(begin + 1))
            .copied()
            .collect();
        checksum(&translation) != value
    });
    let template = match (pcal_differs, tla_differs) {
        (true, true) => "!! WARNING: The PlusCal algorithm and its TLA+ translation in module %s filename since the last translation.",
        (false, true) => "!! WARNING: The TLA+ translation in module %s has changed since its last translation.",
        (true, false) => "!! WARNING: The PlusCal algorithm in module %s has changed since its last translation.",
        (false, false) => return None,
    };
    Some(template.replace("%s", module))
}

/// Os CRC32 gravados na linha do `BEGIN TRANSLATION`, com `CHECKSUM_PATTERN` (`Validator.java:56-60`):
/// `None` quando a linha não casa, e o campo `None` quando o valor é `\in STRING`.
struct Stored {
    pcal: Option<String>,
    tla: Option<String>,
}

fn stored_checksums(line: &str) -> Option<Stored> {
    let chars: Vec<char> = line.chars().collect();
    let marker = "\\* BEGIN TRANSLATION";
    let start = find_text(&chars, marker)? + marker.chars().count();
    let mut at = start;
    let spaces = count_spaces(&chars, at);
    if spaces == 0 {
        return None;
    }
    at += spaces;
    if chars.get(at) != Some(&'(') {
        return None;
    }
    at += 1 + count_spaces(&chars, at + 1);
    at = match_pcal_name(&chars, at)?;
    at += count_spaces(&chars, at);
    let (pcal, next) = match_value(&chars, at)?;
    at = next + count_spaces(&chars, next);
    if chars.get(at) != Some(&'/') || chars.get(at + 1) != Some(&'\\') {
        return None;
    }
    at += 2 + count_spaces(&chars, at + 2);
    at = match_tla_name(&chars, at)?;
    at += count_spaces(&chars, at);
    let (tla, next) = match_value(&chars, at)?;
    at = next + count_spaces(&chars, next);
    if chars.get(at) != Some(&')') {
        return None;
    }
    Some(Stored { pcal, tla })
}

/// `ch(ec)?ksum\(p(lus)?cal\)`, sem diferenciar maiúsculas.
fn match_pcal_name(chars: &[char], at: usize) -> Option<usize> {
    let at = match_fold(chars, at, "ch")?;
    let at = match_fold(chars, at, "ec").unwrap_or(at);
    let at = match_fold(chars, at, "ksum(p")?;
    let at = match_fold(chars, at, "lus").unwrap_or(at);
    match_fold(chars, at, "cal)")
}

/// `ch(ec)?ksum\(tla\+?\)`, sem diferenciar maiúsculas.
fn match_tla_name(chars: &[char], at: usize) -> Option<usize> {
    let at = match_fold(chars, at, "ch")?;
    let at = match_fold(chars, at, "ec").unwrap_or(at);
    let at = match_fold(chars, at, "ksum(tla")?;
    let at = match_fold(chars, at, "+").unwrap_or(at);
    match_fold(chars, at, ")")
}

/// `=\s*"[0-9A-Fa-f]*"` ou `\in\s*STRING`: o valor gravado e o índice seguinte.
fn match_value(chars: &[char], at: usize) -> Option<(Option<String>, usize)> {
    if chars.get(at) == Some(&'=') {
        let quote = at + 1 + count_spaces(chars, at + 1);
        if chars.get(quote) != Some(&'"') {
            return None;
        }
        let mut end = quote + 1;
        while chars.get(end).is_some_and(|ch| ch.is_ascii_hexdigit()) {
            end += 1;
        }
        if chars.get(end) != Some(&'"') {
            return None;
        }
        return Some((Some(chars[quote + 1..end].iter().collect()), end + 1));
    }
    let after = match_fold(chars, at, "\\in")?;
    let after = after + count_spaces(chars, after);
    let end = match_fold(chars, after, "STRING")?;
    Some((None, end))
}

/// `\s*` já consumido pelo chamador: casa o texto sem diferenciar maiúsculas.
fn match_fold(chars: &[char], at: usize, text: &str) -> Option<usize> {
    let mut index = at;
    for expected in text.chars() {
        let found = chars.get(index)?;
        if !found.eq_ignore_ascii_case(&expected) {
            return None;
        }
        index += 1;
    }
    Some(index)
}

fn find_text(chars: &[char], text: &str) -> Option<usize> {
    let needle: Vec<char> = text.chars().collect();
    if needle.is_empty() || needle.len() > chars.len() {
        return None;
    }
    (0..=chars.len() - needle.len()).find(|at| chars[*at..*at + needle.len()] == needle[..])
}

fn count_spaces(chars: &[char], at: usize) -> usize {
    chars
        .iter()
        .skip(at)
        .take_while(|ch| ch.is_whitespace())
        .count()
}

/// `trans.findTokenPair`: a primeira linha, de `from` em diante, em que `tok1` é seguido de um ou
/// mais espaços e `tok2` é a primeira ocorrência dele na linha.
fn find_token_pair(lines: &[&str], from: usize, tok1: &str, tok2: &str) -> Option<usize> {
    (from..lines.len()).find(|&index| {
        let line = lines[index];
        let Some(col) = line.find(tok1) else {
            return false;
        };
        let mut next = col + tok1.len();
        while line.as_bytes().get(next) == Some(&b' ') {
            next += 1;
        }
        next < line.len() && line.find(tok2) == Some(next)
    })
}

/// O texto até a linha que fecha o módulo (`TLAConstants.MODULE_CLOSING_REGEX`, `^[=]+$`): o jar
/// procura o algoritmo só dentro do módulo (`Validator.java:222-240`).
fn before_closing(untabbed: &str) -> &str {
    let mut offset = 0;
    for line in untabbed.split_inclusive('\n') {
        let bare = line.strip_suffix('\n').unwrap_or(line);
        if !bare.is_empty() && bare.bytes().all(|byte| byte == b'=') {
            return &untabbed[..offset];
        }
        offset += line.len();
    }
    untabbed
}
