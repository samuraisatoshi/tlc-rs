//! O que vem do ambiente quando a linha não deu a opção (a prioridade, card 026).

use crate::priority;

/// `TLCRS_PRIORITY`, se a linha não deu a opção (a opção vale mais). Variável vazia é variável sem
/// valor; valor inválido é erro de uso.
pub(super) fn fill_priority(
    priority: &mut Option<priority::Level>,
    lookup: &dyn Fn(&str) -> Option<String>,
) -> Result<(), String> {
    if priority.is_some() {
        return Ok(());
    }
    if let Some(text) = lookup(priority::VARIABLE).filter(|text| !text.is_empty()) {
        *priority = Some(priority::parse(&text, priority::VARIABLE)?);
    }
    Ok(())
}
