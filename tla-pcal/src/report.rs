//! A saída padrão do `pcal.trans -reportLabels -nocfg`.
//!
//! Porte do que o `pcal/trans.java` escreve, na ordem em que escreve: a versão do tradutor, os
//! rótulos que o `ParseAlgorithm.ReportLabels` imprime, `Parsing completed.`, o aviso do
//! `PCalTLAGenerator.removeNameConflicts` e as duas linhas do fim. Um erro irrecuperável corta a
//! saída no ponto em que o jar corta.

pub(crate) mod renames;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use crate::error::{error_at, location, UNRECOVERABLE};
use crate::parse::{parse_module, AddedLabel, Parsed};

/// `PcalParams.version` e `PcalParams.modDate`.
const VERSION: &str = "pcal.trans Version 1.11 of 31 December 2020";

/// O texto que o `pcal.trans -reportLabels -nocfg` escreve para o módulo `text`, lido do arquivo
/// `input` (o jar imprime o nome do arquivo, não o do módulo: `Bug156/FindOp.tla` sai como
/// `New file FindOp.tla written.`). `Err` é a falha que o port não sabe reproduzir, já sem
/// equivalente medido no jar.
pub fn report_labels(text: &str, input: &str) -> Result<String, String> {
    let parsed = match parse_module(text) {
        Ok(parsed) => parsed,
        Err(error) if error.starts_with(UNRECOVERABLE) => return Ok(format!("{VERSION}\n{error}")),
        Err(error) => return Err(error),
    };
    let mut out = format!("{VERSION}\n");
    push_added_labels(&mut out, &parsed);
    out.push_str("Parsing completed.\n");
    if renames::symbols_were_renamed(&parsed.ast) {
        out.push_str("Warning: symbols were renamed.\n");
    }
    if let Some(error) = missing_procedure(&parsed) {
        out.push_str(&error);
        return Ok(out);
    }
    out.push_str("Translation completed.\n");
    out.push_str(&format!("New file {}.tla written.\n", file_stem(input)));
    Ok(out)
}

/// `ParseAlgorithm.ReportLabels`: o singular com um rótulo, o plural com mais, nada com nenhum.
fn push_added_labels(out: &mut String, parsed: &Parsed) {
    let added = &parsed.added_labels;
    match added.len() {
        0 => return,
        1 => out.push_str("The following label was added:\n"),
        _ => out.push_str("The following labels were added:\n"),
    }
    for label in added {
        out.push_str(&format!("  {} at {}", label.label, label_location(label)));
        out.push('\n');
    }
}

/// `AST.location()`: a linha e a coluna, e a chamada de macro quando o nó veio de uma.
fn label_location(label: &AddedLabel) -> String {
    let mut text = location(label.line, label.col);
    if let Some((line, col)) = label.macro_site {
        text.push_str(&format!(" of macro called at {}", location(line, col)));
    }
    text
}

/// `ParseAlgorithm.AddedMessagesError`: o bloco com a posição de cada rótulo que o jar teria
/// de acrescentar. O `pcal.trans -reportLabels` nunca o escreve: a opção liga o `LabelFlag`.
pub(crate) fn missing_labels(added: &[AddedLabel]) -> String {
    let mut message = if added.len() > 1 {
        "Missing labels at the following locations:".to_string()
    } else {
        "Missing label at the following location:".to_string()
    };
    for label in added {
        message.push_str(&format!("\n     {}", label_location(label)));
    }
    crate::error::unrecoverable(&message)
}

/// `PcalTranslate.ExplodeCall`: a primeira chamada a um procedimento que o algoritmo não declara.
pub(crate) fn missing_procedure(parsed: &Parsed) -> Option<String> {
    let declared: BTreeSet<&str> = parsed.ast.prcds.iter().map(|p| p.name.as_str()).collect();
    parsed
        .calls
        .iter()
        .find(|call| !declared.contains(call.to.as_str()))
        .map(|call| {
            error_at(
                &format!("Call of non-existent procedure {}", call.to),
                call.line,
                call.col,
            )
        })
}

/// `PcalParams.TLAInputFile`: o nome do arquivo entregue ao jar, sem o `.tla` e sem a pasta.
fn file_stem(input: &str) -> &str {
    let name = input.rsplit(['/', '\\']).next().unwrap_or(input);
    name.strip_suffix(".tla").unwrap_or(name)
}
