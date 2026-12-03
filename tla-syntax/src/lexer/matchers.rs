//! Os casadores das expressões regulares do léxico de TLA+. Cada um olha o texto a partir do
//! começo de um token e devolve o comprimento do maior casamento, mais quantas unidades olhou
//! (a que fez a regra falhar inclusive), que só serve à mensagem de erro léxico.
//!
//! Derivado de `javacc/tla+.jj` do TLA+ Tools, tag v1.7.4 (commit 5a47802b): as definições
//! `CASE0` a `CASEN` (linhas 1089-1100), `BEGIN_MODULE` (1076), os tokens de número e texto
//! (1243-1257), as junções `BAND` e `BOR` (1263-1264), `IDENTIFIER` (1393) e os lexemas de passo
//! de prova (1466-1472). Licença MIT do original: veja NOTICE.

use crate::token::TokenKind;

/// O resultado de tentar casar uma regra num ponto do texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Scan {
    /// O comprimento do maior casamento, quando a regra casou.
    pub len: Option<usize>,
    /// As unidades olhadas, contando a que fez a regra falhar.
    pub examined: usize,
}

impl Scan {
    fn matched(len: usize) -> Scan {
        Scan {
            len: Some(len),
            examined: len + 1,
        }
    }

    fn failed(examined: usize) -> Scan {
        Scan {
            len: None,
            examined,
        }
    }
}

fn ch(c: char) -> u16 {
    debug_assert!(c.is_ascii());
    c as u16
}

fn is_letter(unit: u16) -> bool {
    matches!(unit, 0x41..=0x5A | 0x61..=0x7A)
}

fn is_digit(unit: u16) -> bool {
    matches!(unit, 0x30..=0x39)
}

fn is_alnum(unit: u16) -> bool {
    is_letter(unit) || is_digit(unit)
}

/// Letra, dígito ou `_`.
fn is_word(unit: u16) -> bool {
    is_alnum(unit) || unit == ch('_')
}

/// O segundo caractere válido de `CASE2`: letra que não é `F`, `_` ou dígito.
fn is_case2_second(unit: u16) -> bool {
    (is_letter(unit) && unit != ch('F')) || unit == ch('_') || is_digit(unit)
}

/// O primeiro caractere de `CASE6`: letra que não é `S` nem `W`.
fn is_case6_first(unit: u16) -> bool {
    is_letter(unit) && unit != ch('S') && unit != ch('W')
}

fn is_octal(unit: u16) -> bool {
    matches!(unit, 0x30..=0x37)
}

fn is_binary(unit: u16) -> bool {
    unit == ch('0') || unit == ch('1')
}

fn is_hex(unit: u16) -> bool {
    is_digit(unit) || matches!(unit, 0x41..=0x46 | 0x61..=0x66)
}

fn at(rest: &[u16], index: usize) -> Option<u16> {
    rest.get(index).copied()
}

/// O índice onde acaba a sequência de unidades que satisfazem `accept`, a partir de `from`.
fn run_while(rest: &[u16], from: usize, accept: fn(u16) -> bool) -> usize {
    let mut end = from;
    while at(rest, end).is_some_and(accept) {
        end += 1;
    }
    end
}

/// Quantas unidades, a partir de `from`, coincidem com o início de `text` (só ASCII).
pub(super) fn prefix_len(rest: &[u16], from: usize, text: &str) -> usize {
    text.bytes()
        .enumerate()
        .take_while(|&(offset, byte)| at(rest, from + offset) == Some(u16::from(byte)))
        .count()
}

fn starts_with(rest: &[u16], from: usize, text: &str) -> bool {
    prefix_len(rest, from, text) == text.len()
}

/// Os literais de uma tabela: o maior casamento, e o primeiro da tabela em caso de empate.
pub(super) fn literal_table(
    rest: &[u16],
    table: &[(TokenKind, &[&str])],
) -> (Option<(TokenKind, usize)>, usize) {
    let mut best: Option<(TokenKind, usize)> = None;
    let mut examined = 1;
    for &(kind, literals) in table {
        for literal in literals {
            let matched = prefix_len(rest, 0, literal);
            if matched == literal.len() {
                if best.is_none_or(|(_, len)| matched > len) {
                    best = Some((kind, matched));
                }
            } else {
                examined = examined.max(matched + 1);
            }
        }
    }
    (best, examined)
}

/// `"----" ("-")*`: quatro traços ou mais.
pub(super) fn separator(rest: &[u16]) -> Scan {
    repeated_four_or_more(rest, ch('-'))
}

/// `"====" ("=")*`: quatro sinais de igual ou mais.
pub(super) fn end_module(rest: &[u16]) -> Scan {
    repeated_four_or_more(rest, ch('='))
}

fn repeated_four_or_more(rest: &[u16], unit: u16) -> Scan {
    let mut end = 0;
    while at(rest, end) == Some(unit) {
        end += 1;
    }
    if end >= 4 {
        Scan::matched(end)
    } else {
        Scan::failed(end + 1)
    }
}

/// `BEGIN_MODULE`: `"----" ("-")* (" ")* "MODULE"`. Só o espaço separa os traços de `MODULE`.
pub(super) fn begin_module(rest: &[u16]) -> Scan {
    let dashes = run_while(rest, 0, |unit| unit == ch('-'));
    if dashes < 4 {
        return Scan::failed(dashes + 1);
    }
    let spaces_end = run_while(rest, dashes, |unit| unit == ch(' '));
    let word = "MODULE";
    let seen = prefix_len(rest, spaces_end, word);
    if seen == word.len() {
        Scan::matched(spaces_end + word.len())
    } else {
        Scan::failed(spaces_end + seen + 1)
    }
}

/// `NUMBER` do modo de pragma: `(<DIGIT>)+`.
pub(super) fn pragma_number(rest: &[u16]) -> Scan {
    let end = run_while(rest, 0, is_digit);
    if end > 0 {
        Scan::matched(end)
    } else {
        Scan::failed(1)
    }
}

/// `NUMBER_LITERAL`: decimal, ou `\\o`, `\\b` e `\\h` seguidos de dígitos octais, binários ou
/// hexadecimais.
pub(super) fn number_literal(rest: &[u16]) -> Scan {
    match at(rest, 0) {
        Some(unit) if is_digit(unit) => Scan::matched(run_while(rest, 0, is_digit)),
        Some(unit) if unit == ch('\\') => {
            let digits: fn(u16) -> bool = match at(rest, 1) {
                Some(letter) if letter == ch('o') || letter == ch('O') => is_octal,
                Some(letter) if letter == ch('b') || letter == ch('B') => is_binary,
                Some(letter) if letter == ch('h') || letter == ch('H') => is_hex,
                _ => return Scan::failed(2),
            };
            let end = run_while(rest, 2, digits);
            if end > 2 {
                Scan::matched(end)
            } else {
                Scan::failed(end + 1)
            }
        }
        _ => Scan::failed(1),
    }
}

/// `STRING_LITERAL`: aspas, e dentro delas qualquer caractere menos aspas, crase, quebra de
/// linha e barra invertida; um trecho entre crase e apóstrofo (que pode ter até quebras de
/// linha); ou uma barra invertida seguida de `n`, `t`, `r`, `f`, `\\` ou aspas.
pub(super) fn string_literal(rest: &[u16]) -> Scan {
    if at(rest, 0) != Some(ch('"')) {
        return Scan::failed(1);
    }
    let mut index = 1;
    loop {
        let Some(unit) = at(rest, index) else {
            return Scan::failed(index);
        };
        if unit == ch('"') {
            return Scan::matched(index + 1);
        } else if unit == ch('`') {
            let mut quote = index + 1;
            loop {
                match at(rest, quote) {
                    None => return Scan::failed(quote),
                    Some(unit) if unit == ch('\'') => break,
                    Some(_) => quote += 1,
                }
            }
            index = quote + 1;
        } else if unit == ch('\\') {
            match at(rest, index + 1) {
                Some(escaped) if is_string_escape(escaped) => index += 2,
                Some(_) => return Scan::failed(index + 2),
                None => return Scan::failed(index + 1),
            }
        } else if unit == ch('\n') || unit == ch('\r') {
            return Scan::failed(index + 1);
        } else {
            index += 1;
        }
    }
}

fn is_string_escape(unit: u16) -> bool {
    [ch('n'), ch('t'), ch('r'), ch('f'), ch('\\'), ch('"')].contains(&unit)
}

/// `BAND` e `BOR`: um rótulo colado a `./\\` ou `.\\/`. O rótulo segue `CASE1`, `CASE2` ou `CASE6`
/// sem o sublinhado e sem o caso `WF`/`SF`.
pub(super) fn junction(rest: &[u16]) -> Option<(TokenKind, usize)> {
    let first = at(rest, 0)?;
    let label_end = if is_digit(first) || is_case6_first(first) {
        run_while(rest, 1, is_alnum)
    } else if first == ch('W') || first == ch('S') {
        let second = at(rest, 1).filter(|&unit| is_alnum(unit) && unit != ch('F'))?;
        debug_assert!(is_alnum(second));
        run_while(rest, 2, is_alnum)
    } else {
        return None;
    };
    if starts_with(rest, label_end, "./\\") {
        Some((TokenKind::Band, label_end + 3))
    } else if starts_with(rest, label_end, ".\\/") {
        Some((TokenKind::Bor, label_end + 3))
    } else {
        None
    }
}

/// `IDENTIFIER`: a união de `CASE0`, `CASE1`, `CASE2`, `CASE3`, `CASE6`, `CASEN` e `@`; vale o
/// casamento mais longo. As regras existem para que `WF_` e `SF_` não virem identificadores.
pub(super) fn identifier(rest: &[u16]) -> Scan {
    let Some(first) = at(rest, 0) else {
        return Scan::failed(1);
    };
    let mut best = 0;
    if first == ch('@') {
        best = 1;
    }
    if first == ch('_') {
        // CASE0: sublinhado, e depois letras, dígitos e sublinhados com ao menos uma letra.
        let end = run_while(rest, 1, is_word);
        if rest[1..end].iter().any(|&unit| is_letter(unit)) {
            best = best.max(end);
        }
    }
    if is_digit(first) {
        // CASE1: dígito, e depois letras, dígitos e sublinhados com ao menos uma letra.
        let end = run_while(rest, 1, is_word);
        if rest[1..end].iter().any(|&unit| is_letter(unit)) {
            best = best.max(end);
        }
        // CASEN: dígitos, uma letra e o resto.
        let digits_end = run_while(rest, 0, is_digit);
        if at(rest, digits_end).is_some_and(is_letter) {
            best = best.max(run_while(rest, digits_end + 1, is_word));
        }
    }
    if first == ch('W') || first == ch('S') {
        // CASE2: `W` ou `S` sozinhos, ou seguidos de um segundo caractere que não seja `F`.
        best = best.max(1);
        if at(rest, 1).is_some_and(is_case2_second) {
            best = best.max(run_while(rest, 2, is_word));
        }
        // CASE3: `WF` ou `SF` sozinhos, ou seguidos de letra ou dígito (nunca de `_`).
        if at(rest, 1) == Some(ch('F')) {
            best = best.max(2);
            if at(rest, 2).is_some_and(is_alnum) {
                best = best.max(run_while(rest, 3, is_word));
            }
        }
    }
    if is_case6_first(first) {
        best = best.max(run_while(rest, 1, is_word));
    }
    if best > 0 {
        Scan::matched(best)
    } else {
        Scan::failed(1)
    }
}

/// Os lexemas de passo de prova (`<1>a`, `<+>b`, `<2>3.`, `<1>`, `<1>*`...), na ordem da
/// gramática; vale o mais longo e, no empate, o primeiro.
pub(super) fn proof_step(rest: &[u16]) -> Option<(TokenKind, usize)> {
    if at(rest, 0) != Some(ch('<')) {
        return None;
    }
    let (numbered, level_end) = match at(rest, 1) {
        Some(unit) if is_digit(unit) => (true, run_while(rest, 1, is_digit)),
        Some(unit) if unit == ch('+') || unit == ch('*') => (false, 2),
        _ => return None,
    };
    if at(rest, level_end) != Some(ch('>')) {
        return None;
    }
    let after = level_end + 1;
    let is_dot: fn(u16) -> bool = |unit| unit == ch('.');
    let mut best: Option<(TokenKind, usize)> = None;
    let mut offer = |kind: TokenKind, len: usize| {
        if best.is_none_or(|(_, current)| len > current) {
            best = Some((kind, len));
        }
    };
    let word_end = run_while(rest, after, is_word);
    if numbered && word_end > after {
        offer(TokenKind::ProofStep, word_end);
    }
    let alnum_end = run_while(rest, after, is_alnum);
    if !numbered && alnum_end > after {
        offer(TokenKind::ProofImplicitStep, alnum_end);
    }
    if word_end > after {
        let dots_end = run_while(rest, word_end, is_dot);
        if dots_end > word_end {
            offer(TokenKind::ProofStepDot, dots_end);
        }
    }
    offer(TokenKind::BareLevel, after);
    match at(rest, after) {
        Some(unit) if unit == ch('*') || unit == ch('-') => {
            offer(
                TokenKind::UnnumberedStep,
                run_while(rest, after + 1, is_dot),
            );
        }
        Some(unit) if unit == ch('.') => {
            offer(TokenKind::UnnumberedStep, run_while(rest, after, is_dot));
        }
        _ => {}
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn units(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    fn len_of(scan: Scan) -> Option<usize> {
        scan.len
    }

    #[test]
    fn identifiers_follow_the_official_cases() {
        let ident = |text: &str| len_of(identifier(&units(text)));
        assert_eq!(ident("foo_bar baz"), Some(7));
        assert_eq!(ident("x1"), Some(2));
        assert_eq!(ident("_x"), Some(2), "CASE0: sublinhado com letra");
        assert_eq!(ident("__"), None, "CASE0 exige uma letra");
        assert_eq!(ident("1a"), Some(2), "CASE1: começa em dígito e tem letra");
        assert_eq!(ident("12"), None, "só dígitos é número");
        assert_eq!(ident("@"), Some(1));
        assert_eq!(ident("W"), Some(1));
        assert_eq!(ident("Wx_1"), Some(4));
        assert_eq!(ident("WF"), Some(2), "CASE3: WF sozinho");
        assert_eq!(
            ident("WF_x"),
            Some(2),
            "o sublinhado não entra: WF_ é palavra reservada"
        );
        assert_eq!(ident("WFx_1"), Some(5));
        assert_eq!(ident("SF_"), Some(2));
    }

    #[test]
    fn numbers_cover_decimal_octal_binary_and_hex() {
        let number = |text: &str| len_of(number_literal(&units(text)));
        assert_eq!(number("123abc"), Some(3));
        assert_eq!(number("\\o17z"), Some(4));
        assert_eq!(number("\\O18"), Some(3), "8 não é dígito octal");
        assert_eq!(number("\\b101"), Some(5));
        assert_eq!(number("\\hFf0g"), Some(5));
        assert_eq!(number("\\o"), None);
        assert_eq!(number("\\x1"), None);
    }

    #[test]
    fn strings_accept_escapes_and_backquoted_runs_and_reject_line_breaks() {
        let string = |text: &str| string_literal(&units(text));
        assert_eq!(string("\"ab\" x").len, Some(4));
        assert_eq!(string("\"a\\n\\\"b\"").len, Some(8));
        assert_eq!(
            string("\"a`b\"c'd\"").len,
            Some(9),
            "aspas dentro de crase não fecham"
        );
        assert_eq!(
            string("\"ab\ncd\""),
            Scan::failed(4),
            "quebra de linha não é permitida"
        );
        assert_eq!(string("\"a\\q\""), Scan::failed(4), "escape desconhecido");
        assert_eq!(string("\"abc"), Scan::failed(4), "fim do texto");
        assert_eq!(string("\"a`bc\""), Scan::failed(6), "crase sem apóstrofo");
    }

    #[test]
    fn module_markers_need_four_characters_and_only_spaces_before_module() {
        assert_eq!(begin_module(&units("---- MODULE X")).len, Some(11));
        assert_eq!(begin_module(&units("-----MODULE")).len, Some(11));
        assert_eq!(
            begin_module(&units("----\tMODULE")).len,
            None,
            "tabulação não vale"
        );
        assert_eq!(begin_module(&units("--- MODULE")).len, None);
        assert_eq!(separator(&units("-----x")).len, Some(5));
        assert_eq!(separator(&units("---x")).len, None);
        assert_eq!(end_module(&units("====")).len, Some(4));
        assert_eq!(end_module(&units("===")).len, None);
    }

    #[test]
    fn junctions_need_a_label_glued_to_the_dotted_operator() {
        let kind = |text: &str| junction(&units(text));
        assert_eq!(kind("x./\\ y"), Some((TokenKind::Band, 4)));
        assert_eq!(kind("1.\\/"), Some((TokenKind::Bor, 4)));
        assert_eq!(kind("ab1./\\"), Some((TokenKind::Band, 6)));
        assert_eq!(kind("W./\\"), None, "CASE2c pede um segundo caractere");
        assert_eq!(kind("Wa./\\"), Some((TokenKind::Band, 5)));
        assert_eq!(kind("WF./\\"), None);
        assert_eq!(kind("x/\\"), None);
    }

    #[test]
    fn proof_step_lexemes_pick_the_longest_and_the_first_on_ties() {
        let step = |text: &str| proof_step(&units(text));
        assert_eq!(step("<1>a "), Some((TokenKind::ProofStep, 4)));
        assert_eq!(step("<1>a_b."), Some((TokenKind::ProofStepDot, 7)));
        assert_eq!(step("<+>x"), Some((TokenKind::ProofImplicitStep, 4)));
        assert_eq!(step("<*>"), Some((TokenKind::BareLevel, 3)));
        assert_eq!(step("<2>*.."), Some((TokenKind::UnnumberedStep, 6)));
        assert_eq!(step("<3>."), Some((TokenKind::UnnumberedStep, 4)));
        assert_eq!(step("<3>-"), Some((TokenKind::UnnumberedStep, 4)));
        assert_eq!(step("<<1>>"), None);
        assert_eq!(step("<1"), None);
        assert_eq!(step("<x>"), None);
    }

    #[test]
    fn the_literal_table_prefers_the_longest_and_then_the_earliest() {
        let table: &[(TokenKind, &[&str])] = &[
            (TokenKind::Lab, &["<<"]),
            (TokenKind::Op(85), &["<"]),
            (TokenKind::Op(1), &["<<"]),
        ];
        let (hit, _) = literal_table(&units("<<x"), table);
        assert_eq!(hit, Some((TokenKind::Lab, 2)));
        let (hit, examined) = literal_table(&units("?"), table);
        assert_eq!(hit, None);
        assert_eq!(examined, 1);
    }
}
