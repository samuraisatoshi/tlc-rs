//! Os pedidos de ajuda da linha (`-h`, `-help`, `--help` e `--help-llm`), lidos antes de tudo.

/// O pedido de ajuda da linha, se houver: um argumento que seja exatamente `-h`, `-help` ou
/// `--help`, em qualquer posição (a regra vale também onde o jar leria `-h` como valor de outra
/// opção). O tópico é o argumento que vem logo antes do último pedido (assim `-h -h` pede o
/// tópico do próprio `-h`); a ajuda decide se o conhece.
pub(super) fn help_request(args: &[String]) -> Option<Option<String>> {
    let is_help = |arg: &String| matches!(arg.as_str(), "-h" | "-help" | "--help");
    let at = args.iter().rposition(is_help)?;
    Some(at.checked_sub(1).map(|before| args[before].clone()))
}

/// O pedido `--help-llm`, se houver: as palavras que vêm depois da primeira ocorrência dele, seja
/// qual for a forma delas (`-h` incluído, que aí é o tópico `-h`). Como `-h`, vale em qualquer
/// posição e antes de qualquer outra leitura, e por isso vale mais que `-h`, `-help` e `--help`.
pub(super) fn help_llm_request(args: &[String]) -> Option<Vec<String>> {
    let at = args.iter().position(|arg| arg == "--help-llm")?;
    Some(args[at + 1..].to_vec())
}
