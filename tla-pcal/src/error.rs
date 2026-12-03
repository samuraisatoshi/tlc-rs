//! O erro do parser no formato do `pcal.trans`.
//!
//! O jar imprime todo erro irrecuperável como um bloco de `pcal/PcalDebug.java`
//! (`UNRECOVERABLE_ERROR` + mensagem + `ERROR_POSTFIX`, com o `\n` que o `println` acrescenta):
//!
//! ```text
//! <linha em branco>
//! Unrecoverable error:
//!  -- <mensagem>.
//! <linha em branco>
//! ```
//!
//! Um erro do parser que já é esse bloco é o que o relatório imprime; qualquer outra mensagem é
//! do port e não tem equivalente medido no jar.

/// `PcalDebug.UNRECOVERABLE_ERROR`: o prefixo do bloco de erro do jar.
pub const UNRECOVERABLE: &str = "\nUnrecoverable error:\n -- ";

/// `AST.location()`: a posição como o jar a escreve.
pub fn location(line: usize, col: usize) -> String {
    format!("line {line}, column {col}")
}

/// `PcalDebug.reportError(UnrecoverableException)`: o bloco inteiro que o jar escreve.
pub fn unrecoverable(message: &str) -> String {
    format!("{UNRECOVERABLE}{message}.\n\n")
}

/// `ParseAlgorithm.ParsingError`: a mensagem e a posição do último token lido.
pub fn parsing_error(message: &str, line: usize, col: usize) -> String {
    unrecoverable(&format!("{message}\n    {}", location(line, col)))
}

/// `PcalDebug.reportError(message, ast)`: a mensagem e a posição do nó, com o `at` do jar.
pub fn error_at(message: &str, line: usize, col: usize) -> String {
    unrecoverable(&format!("{message}\n    at {}", location(line, col)))
}
