//! O percurso de um módulo: lê tokens até o `====` que fecha o módulo de fora, como o parser faz.
//!
//! Derivado de `CompilationUnit` e `Module` em `javacc/tla+.jj` (tag v1.7.4, linhas 1639-1718):
//! o parser consome um módulo e, ao fim, chama `token_source.SwitchTo(0)`, de modo que o que
//! vem depois do último `====` nunca é lido. Módulos aninhados abrem com `_BM0` e fecham com
//! `END_MODULE`. Licença MIT do original: veja NOTICE.

use super::{LexError, LexState, Lexer};
use crate::token::{Token, TokenKind};

/// Como o percurso acabou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleEnd {
    /// O `====` do módulo de fora foi lido.
    EndModule,
    /// O texto acabou antes de o módulo fechar.
    EndOfFile,
    /// Nenhuma regra do léxico aceitou o texto naquele ponto.
    LexicalError(LexError),
}

/// Os tokens lidos, inclusive o `Eof` quando o texto acabou, e o motivo de o percurso ter parado.
/// Os tokens anteriores a um erro léxico fazem parte do resultado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleTokens {
    pub tokens: Vec<Token>,
    pub end: ModuleEnd,
}

/// Percorre o texto de uma especificação: o texto antes de `---- MODULE` é ignorado, o módulo
/// é lido até o `====` que o fecha, e o resto do arquivo não é examinado.
pub fn tokenize_module(text: &str) -> ModuleTokens {
    let mut lexer = Lexer::new(text);
    let mut tokens = Vec::new();
    let mut depth = 0usize;
    loop {
        let token = match lexer.next_token() {
            Ok(token) => token,
            Err(error) => {
                return ModuleTokens {
                    tokens,
                    end: ModuleEnd::LexicalError(error),
                }
            }
        };
        let kind = token.kind;
        tokens.push(token);
        match kind {
            TokenKind::Eof => {
                return ModuleTokens {
                    tokens,
                    end: ModuleEnd::EndOfFile,
                }
            }
            TokenKind::Bm0 | TokenKind::Bm1 | TokenKind::Bm2 => depth += 1,
            TokenKind::EndModule => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    lexer.switch_to(LexState::Default);
                    return ModuleTokens {
                        tokens,
                        end: ModuleEnd::EndModule,
                    };
                }
            }
            _ => {}
        }
    }
}
