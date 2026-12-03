//! Régua do front-end PlusCal: o que o `pcal.trans` do jar pinado escreve para cada spec com
//! algoritmo. Duas perguntas, duas medidas: o AST (`-writeAST`) e os rótulos que ele acrescenta
//! (`-reportLabels`). O manifesto guarda o hash dos dois por spec.

use std::collections::BTreeMap;

use crate::domain::errors::{Result, XtaskError};

pub const MANIFEST_HEADER: &str = "id\tast_sha256\tlabels_sha256\texit";

/// O AST sem espaço fora das cadeias: o layout do `-writeAST` é do impressor do jar, não
/// é a estrutura. A comparação é da sequência de tokens; dentro das aspas nada muda.
pub fn normalize_ast(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_string = false;
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if in_string {
            out.push(ch);
            if ch == '\\' {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        if ch == '"' {
            in_string = true;
            out.push(ch);
        } else if !ch.is_whitespace() {
            out.push(ch);
        }
    }
    out
}

/// O que a régua guarda de uma spec: o hash do AST, o hash da saída de rótulos e o término.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub ast_sha256: String,
    pub labels_sha256: String,
    pub exit: i32,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct CompareReport {
    pub equal: Vec<String>,
    pub different: Vec<(String, String)>,
    pub missing: Vec<String>,
    pub extra: Vec<String>,
}

/// O manifesto (cabeçalho mais uma linha por id, em ordem).
pub fn manifest(rows: &BTreeMap<String, Row>) -> String {
    let mut text = format!("{MANIFEST_HEADER}\n");
    for (id, row) in rows {
        text.push_str(&format!(
            "{id}\t{}\t{}\t{}\n",
            row.ast_sha256, row.labels_sha256, row.exit
        ));
    }
    text
}

pub fn parse_manifest(text: &str) -> Result<BTreeMap<String, Row>> {
    let mut rows = BTreeMap::new();
    for line in text.lines().skip(1).filter(|line| !line.is_empty()) {
        let columns: Vec<&str> = line.split('\t').collect();
        let [id, ast, labels, exit, ..] = columns[..] else {
            return Err(XtaskError::Corpus(format!(
                "linha de manifesto inválida: {line:?}"
            )));
        };
        let exit = exit
            .parse()
            .map_err(|_| XtaskError::Corpus(format!("término inválido em {line:?}")))?;
        rows.insert(
            id.to_string(),
            Row {
                ast_sha256: ast.to_string(),
                labels_sha256: labels.to_string(),
                exit,
            },
        );
    }
    Ok(rows)
}

/// Compara a implementação (`actual`) com o golden. O que só existe num dos lados é listado.
pub fn compare(golden: &BTreeMap<String, Row>, actual: &BTreeMap<String, Row>) -> CompareReport {
    let mut report = CompareReport::default();
    for (id, expected) in golden {
        match actual.get(id) {
            None => report.missing.push(id.clone()),
            Some(seen) if seen == expected => report.equal.push(id.clone()),
            Some(seen) => report.different.push((
                id.clone(),
                format!(
                    "ast {} contra {}, rótulos {} contra {}, término {} contra {}",
                    expected.ast_sha256,
                    seen.ast_sha256,
                    expected.labels_sha256,
                    seen.labels_sha256,
                    expected.exit,
                    seen.exit
                ),
            )),
        }
    }
    for id in actual.keys() {
        if !golden.contains_key(id) {
            report.extra.push(id.clone());
        }
    }
    report
}

pub fn describe(report: &CompareReport) -> String {
    let mut lines = vec![format!(
        "PlusCal: iguais {} | diferentes {} | faltando {} | sobrando {}",
        report.equal.len(),
        report.different.len(),
        report.missing.len(),
        report.extra.len()
    )];
    for (id, detail) in &report.different {
        lines.push(format!("- {id}: {detail}"));
    }
    for id in &report.missing {
        lines.push(format!("- {id}: sem medida da implementação"));
    }
    for id in &report.extra {
        lines.push(format!("- {id}: medida que o golden não tem"));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests;
