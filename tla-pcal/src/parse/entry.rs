//! A porta de entrada do parser: do texto do módulo aos tokens do algoritmo.
//!
//! Porte do começo de 'pcal/trans.java' ('performTranslation'): acha o algoritmo, remove os tabs
//! e cria o leitor na posição em que o jar o cria.

use std::collections::BTreeSet;

use crate::ast::Ast;

use super::lexer::lex;
use super::Parser;

/// O AST e o que o relatório do `pcal.trans -reportLabels` precisa: se o algoritmo declara
/// fairness ('--fair' ou 'fair' no uniprocesso), os rótulos acrescentados e as chamadas.
pub struct Parsed {
    pub ast: Ast,
    pub fair: bool,
    /// Os rótulos que o jar acrescentou, na ordem em que 'NeedsLabel' os criou.
    pub added_labels: Vec<AddedLabel>,
    /// As chamadas de procedimento, na ordem em que o parser as leu.
    pub calls: Vec<CallSite>,
    /// O algoritmo tem ao menos um rótulo que o usuário digitou ('ParseAlgorithm.hasLabel').
    pub has_label: bool,
}

/// Um rótulo acrescentado e a posição do comando que o recebeu; `macro_site` é a chamada de macro
/// que trouxe o comando, quando ele veio de uma expansão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedLabel {
    pub label: String,
    pub line: usize,
    pub col: usize,
    pub macro_site: Option<(usize, usize)>,
}

/// Uma chamada de procedimento e a posição do token 'call' (o que 'PcalTranslate.ExplodeCall'
/// confere na tradução).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallSite {
    pub to: String,
    pub line: usize,
    pub col: usize,
}

/// O AST e se o algoritmo declara fairness ('--fair' ou 'fair' no uniprocesso).
pub fn parse_algorithm(text: &str) -> Result<(Ast, bool), String> {
    let parsed = parse_module(text)?;
    Ok((parsed.ast, parsed.fair))
}

/// O algoritmo inteiro: o AST, a fairness, os rótulos acrescentados e as chamadas.
pub fn parse_module(text: &str) -> Result<Parsed, String> {
    let untabbed = untab(text);
    let (start, fair) = algorithm_start(&untabbed)?;
    let tokens = lex(&untabbed, start)?;
    let mut parser = Parser {
        toks: tokens,
        at: 0,
        p_syntax: false,
        c_syntax: false,
        current_procedure: None,
        procedures_called: Vec::new(),
        plus_labels: Vec::new(),
        minus_labels: Vec::new(),
        macros: Vec::new(),
        procedure_vars: Vec::new(),
        all_labels: BTreeSet::new(),
        next_label_num: 1,
        added_labels: Vec::new(),
        calls: Vec::new(),
        has_label: false,
        fair,
    };
    let ast = parser.parse()?;
    Ok(Parsed {
        ast,
        fair: parser.fair,
        added_labels: parser.added_labels,
        calls: parser.calls,
        has_label: parser.has_label,
    })
}

/// 'trans.removeTabs': cada '\t' vira os espaços que faltam até a coluna seguinte múltipla de 8,
/// para que a linha e a coluna do jar sejam as do texto sem tabs.
pub(crate) fn untab(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut line_len = 0;
    for ch in text.chars() {
        if ch == '\t' {
            let to_add = 8 - line_len % 8;
            for _ in 0..to_add {
                out.push(' ');
            }
            line_len += to_add;
        } else {
            out.push(ch);
            if ch == '\n' {
                line_len = 0;
            } else {
                line_len += 1;
            }
        }
    }
    out
}

fn find_chars(chars: &[char], needle: &str) -> Option<usize> {
    let needle: Vec<char> = needle.chars().collect();
    if needle.is_empty() || needle.len() > chars.len() {
        return None;
    }
    (0..=chars.len() - needle.len()).find(|at| chars[*at..*at + needle.len()] == needle[..])
}

/// 'trans.performTranslation': o algoritmo começa depois de '--algorithm' ou, no '--fair', depois
/// do 'algorithm' que o segue — o leitor do jar é criado logo depois de '--fair' e o token
/// 'algorithm' é goblado antes do nome do algoritmo.
pub(crate) fn algorithm_start(text: &str) -> Result<(usize, bool), String> {
    let chars: Vec<char> = text.chars().collect();
    let algorithm = find_chars(&chars, "--algorithm");
    let fair = find_chars(&chars, "--fair");
    let fair_first = match (algorithm, fair) {
        (Some(at), Some(f)) => f < at,
        (None, Some(_)) => true,
        _ => false,
    };
    if fair_first {
        let at = fair.ok_or_else(|| "nenhum algoritmo PlusCal no texto".to_string())?;
        let after = at + "--fair".chars().count();
        let skip = find_chars(&chars[after..], "algorithm").map(|found| after + found);
        let start = skip.map(|found| found + "algorithm".chars().count());
        return Ok((start.unwrap_or(after), true));
    }
    match algorithm {
        Some(at) => Ok((at + "--algorithm".chars().count(), false)),
        None => Err("nenhum algoritmo PlusCal no texto".to_string()),
    }
}
