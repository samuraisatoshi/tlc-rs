//! O buffer de tokens do parser: o que o `Token.next` encadeado e o `token_source` do JavaCC
//! fazem, com índices. O token `0` é o `new Token()` inicial (`token`); os seguintes vêm do léxico
//! sob demanda, e `belchDEF` insere tokens no meio.
//!
//! Derivado de `tla2sany/parser/Token.java` e do gerado `TLAplusParser.java` do TLA+ Tools, tag
//! v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use super::fail::{Fail, PResult};
use super::generated::token_number::token_number;
use crate::lexer::Lexer;
use crate::token::Token;

/// Um token do buffer. `image` é `None` só no token inicial, que em Java tem imagem nula.
#[derive(Debug, Clone)]
pub(crate) struct Tk {
    pub(crate) kind: i32,
    pub(crate) image: Option<String>,
    pub(crate) begin_line: i32,
    pub(crate) begin_column: i32,
    pub(crate) end_line: i32,
    pub(crate) end_column: i32,
    pub(crate) comments: Vec<String>,
}

impl Tk {
    /// O `new Token()` inicial: espécie 0, sem imagem, posição 0.
    pub(crate) fn initial() -> Tk {
        Tk {
            kind: 0,
            image: None,
            begin_line: 0,
            begin_column: 0,
            end_line: 0,
            end_column: 0,
            comments: Vec::new(),
        }
    }

    /// A imagem; usá-la no token inicial é `NullPointerException`.
    pub(crate) fn image(&self) -> &str {
        self.image
            .as_deref()
            .expect("NullPointerException: token sem imagem")
    }

    fn from_lexer(token: Token) -> Tk {
        Tk {
            kind: token_number(token.kind),
            image: Some(token.image),
            begin_line: token.begin_line as i32,
            begin_column: token.begin_column as i32,
            end_line: token.end_line as i32,
            end_column: token.end_column as i32,
            comments: token.comments,
        }
    }
}

pub(crate) struct TokenSource {
    lexer: Lexer,
    pub(crate) tokens: Vec<Tk>,
}

impl TokenSource {
    pub(crate) fn new(text: &str) -> TokenSource {
        TokenSource {
            lexer: Lexer::new(text),
            tokens: vec![Tk::initial()],
        }
    }

    /// Garante que o token `index` existe, pedindo ao léxico os que faltam (um erro léxico é
    /// `TokenMgrError`).
    pub(crate) fn ensure(&mut self, index: usize) -> PResult<()> {
        while self.tokens.len() <= index {
            let token = self.lexer.next_token().map_err(Fail::Lex)?;
            self.tokens.push(Tk::from_lexer(token));
        }
        Ok(())
    }

    /// `token_source.SwitchTo(0)`: volta ao estado `Default` ao fim do módulo.
    pub(crate) fn switch_to_default(&mut self) {
        self.lexer.switch_to(crate::lexer::LexState::Default);
    }

    pub(crate) fn lexer(&self) -> &Lexer {
        &self.lexer
    }
}
