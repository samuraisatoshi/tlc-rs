//! O léxico novo (crate `tla-syntax`) como `DumpProducer`: percorre o texto de uma spec e escreve o
//! dump de tokens no formato de `domain::dump`.

use std::fmt::Write;

use tla_syntax::lexer::{tokenize_module, ModuleEnd, ModuleTokens};

use crate::domain::ports::DumpProducer;

pub struct TlaSyntaxTokenizer;

impl DumpProducer for TlaSyntaxTokenizer {
    fn dump_of(&self, text: &str) -> String {
        render(&tokenize_module(text))
    }
}

fn render(result: &ModuleTokens) -> String {
    let mut out = String::new();
    for token in &result.tokens {
        // Escrever numa `String` não falha.
        let _ = writeln!(
            out,
            "{}\t{}\t{}:{}\t{}:{}",
            token.kind.name(),
            escape(&token.image),
            token.begin_line,
            token.begin_column,
            token.end_line,
            token.end_column
        );
    }
    match &result.end {
        ModuleEnd::EndModule => out.push_str("#end-module\n"),
        ModuleEnd::EndOfFile => out.push_str("#end-of-file\n"),
        ModuleEnd::LexicalError(error) => {
            let _ = writeln!(out, "#lexical-error\t{}", escape(&error.message));
        }
    }
    out
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dump_has_one_line_per_token_and_a_closing_line() {
        let dump = TlaSyntaxTokenizer.dump_of("---- MODULE M ----\nx\n====");
        assert_eq!(
            dump,
            "_BM1\t---- MODULE\t1:1\t1:11\n\
             IDENTIFIER\tM\t1:13\t1:13\n\
             SEPARATOR\t----\t1:15\t1:18\n\
             IDENTIFIER\tx\t2:1\t2:1\n\
             END_MODULE\t====\t3:1\t3:4\n\
             #end-module\n"
        );
    }

    #[test]
    fn special_characters_in_images_and_messages_are_escaped() {
        assert_eq!(escape("a\\b\n\r\t"), "a\\\\b\\n\\r\\t");
        let dump = TlaSyntaxTokenizer.dump_of("---- MODULE M ----\n\"a\\nb\"\n====");
        assert!(dump.contains("STRING_LITERAL\t\"a\\\\nb\"\t"), "{dump}");
    }

    #[test]
    fn a_lexical_error_closes_the_dump_with_its_message() {
        let dump = TlaSyntaxTokenizer.dump_of("---- MODULE M ----\n; x");
        assert!(dump.ends_with(
            "#lexical-error\tLexical error at line 2, column 1.  Encountered: \";\" (59), after : \"\"\n"
        ), "{dump}");
    }

    #[test]
    fn the_end_of_the_text_closes_the_dump_with_eof() {
        let dump = TlaSyntaxTokenizer.dump_of("---- MODULE M ----\nx");
        assert!(dump.contains("EOF\t\t2:1\t2:1\n#end-of-file\n"), "{dump}");
    }
}
