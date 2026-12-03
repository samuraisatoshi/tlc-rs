//! As falhas do parser: o que em Java são as exceções `ParseException` e `TokenMgrError`, mais o
//! `LookaheadSuccess` que o lookahead sintático usa para parar cedo.
//!
//! Derivado de `tla2sany/parser/ParseException.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use crate::lexer::LexError;

pub(crate) type PResult<T> = Result<T, Fail>;

/// Uma falha do parser.
#[derive(Debug, Clone)]
pub(crate) enum Fail {
    /// `ParseException`.
    Parse(ParseExc),
    /// `TokenMgrError`: erro léxico.
    Lex(LexError),
    /// `LookaheadSuccess` (`jj_ls`): o lookahead consumiu todos os tokens pedidos.
    LaSuccess,
}

/// Uma `ParseException`: ou só uma mensagem, ou a "especial" do JavaCC, com o token atual e as
/// sequências de tokens esperadas.
#[derive(Debug, Clone)]
pub(crate) struct ParseExc {
    pub(crate) special: Option<Special>,
    pub(crate) message: String,
}

#[derive(Debug, Clone)]
pub(crate) struct Special {
    /// `currentToken`: o último token consumido, como índice no buffer.
    pub(crate) current: i32,
    /// `expectedTokenSequences`.
    pub(crate) expected: Vec<Vec<i32>>,
}

impl Fail {
    /// `new ParseException(message)`.
    pub(crate) fn parse_message(message: String) -> Fail {
        Fail::Parse(ParseExc {
            special: None,
            message,
        })
    }
}
