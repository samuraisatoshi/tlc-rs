//! `parse()`: o invólucro de `CompilationUnit()` que `ParseUnit.parseFile` chama. Junta a árvore,
//! os erros impressos e as exceções de Java (que aqui são pânicos com o nome da classe no começo
//! da mensagem).
//!
//! Derivado de `javacc/tla+.jj` (linhas 153-219) do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use std::panic::{self, AssertUnwindSafe};
use std::sync::Once;

use super::fail::Fail;
use super::handles::N;
use super::state::Parser;
use super::tree::{JavaException, ParseOutcome, SyntaxTree, TreeNode};

/// A pilha da thread do parser: as expressões muito aninhadas recursam fundo, e os quadros do
/// Rust são maiores que os da JVM.
const PARSE_STACK_BYTES: usize = 512 * 1024 * 1024;

/// Os pânicos que o parser usa para as exceções de bug de Java (`NullPointerException`...): o
/// começo da mensagem diz a classe. Qualquer outro pânico é defeito do parser novo e sobe ao
/// chamador, em vez de virar uma exceção de Java que o jar nunca lançou.
const KNOWN_CLASSES: &[(&str, &str)] = &[
    ("NullPointerException", "java.lang.NullPointerException"),
    (
        "ArrayIndexOutOfBoundsException",
        "java.lang.ArrayIndexOutOfBoundsException",
    ),
    (
        "StringIndexOutOfBoundsException",
        "java.lang.StringIndexOutOfBoundsException",
    ),
    (
        "NegativeArraySizeException",
        "java.lang.NegativeArraySizeException",
    ),
    ("NumberFormatException", "java.lang.NumberFormatException"),
    ("EmptyStackException", "java.util.EmptyStackException"),
    ("ClassCastException", "java.lang.ClassCastException"),
    ("WrongInvocationException", "util.WrongInvocationException"),
    (
        "IllegalArgumentException",
        "java.lang.IllegalArgumentException",
    ),
    (
        "UnsupportedOperationException",
        "java.lang.UnsupportedOperationException",
    ),
    ("StackOverflowError", "java.lang.StackOverflowError"),
];

/// Roda o parser sobre o texto de um módulo, numa thread com pilha grande.
pub fn parse(text: &str) -> ParseOutcome {
    install_quiet_hook();
    // Uma leitura de fora de uma execução (o dump de tokens, por exemplo) é uma JVM do jar e
    // começa com a tabela de nomes vazia (decisão D20); dentro de uma execução, ela continua a
    // tabela dela.
    let alone = tla_intern::exclusive();
    if alone.is_outermost() {
        tla_intern::reset();
    }
    // A tabela de nomes internados é uma só para o processo (decisão D20): a thread do parser lê a
    // mesma tabela da thread que a lança, e as marcas de `detach`/`attach` não movem nada. Ficam
    // aqui para dizer no código que a tabela atravessa a thread.
    let table = tla_intern::detach();
    let (outcome, table) = std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("tla-parser".to_string())
            .stack_size(PARSE_STACK_BYTES)
            .spawn_scoped(scope, move || {
                let _inside = tla_intern::inherited();
                tla_intern::attach(table);
                let outcome = panic::catch_unwind(AssertUnwindSafe(|| run(text)));
                (outcome, tla_intern::detach())
            })
            .expect("criar a thread do parser")
            .join()
            .expect("o pânico do parser é capturado dentro da thread")
    });
    tla_intern::attach(table);
    outcome.unwrap_or_else(|payload| match java_exception(payload.as_ref()) {
        Some(exception) => ParseOutcome {
            tree: None,
            errors: Vec::new(),
            stdout: String::new(),
            exception: Some(exception),
            dependencies: Vec::new(),
        },
        None => panic::resume_unwind(payload),
    })
}

/// Instala, uma vez, um gancho que não imprime os pânicos que são exceções de Java do parser e
/// repassa todos os outros ao gancho anterior.
pub fn install_quiet_hook() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            if java_exception(info.payload()).is_none() {
                previous(info);
            }
        }));
    });
}

/// A exceção de Java que o pânico representa, se a mensagem começa com o nome de uma classe
/// conhecida.
pub fn java_exception(payload: &(dyn std::any::Any + Send)) -> Option<JavaException> {
    let text = payload
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| payload.downcast_ref::<&str>().copied())?;
    KNOWN_CLASSES.iter().find_map(|(short, class)| {
        text.strip_prefix(short).map(|rest| JavaException {
            class: (*class).to_string(),
            message: rest.trim_start_matches(": ").to_string(),
        })
    })
}

fn run(text: &str) -> ParseOutcome {
    let parser = Parser::new(text);
    let mut root = None;
    match parser.compilation_unit() {
        Ok(node) => root = Some(node),
        Err(Fail::Parse(failure)) => {
            let message = parser.msg_stack_to_string(&failure);
            parser.errors.borrow_mut().push(message);
        }
        Err(Fail::Lex(error)) => {
            let message = parser.lexical_message(&error.message);
            parser.errors.borrow_mut().push(message);
        }
        Err(Fail::LaSuccess) => panic!("LookaheadSuccess escapou do lookahead"),
    }
    let errors = parser.errors.borrow().clone();
    if errors.is_empty() {
        assert!(
            parser.heirs_table.borrow().is_empty(),
            "SANY_PARSER_CHECK_1: heirsIndex != 0 ao fim do parse"
        );
    }
    let stdout = errors.iter().map(|e| format!("{e}\n")).collect();
    let tree = match root {
        Some(root) if errors.is_empty() => Some(parser.snapshot(root)),
        _ => None,
    };
    let dependencies = parser.dependencies.borrow().clone();
    ParseOutcome {
        tree,
        errors,
        stdout,
        exception: None,
        dependencies,
    }
}

impl Parser {
    /// O tratamento de `TokenMgrError` em `parse()`: um fim de texto dentro de comentário que
    /// cruza linhas vira uma mensagem própria.
    fn lexical_message(&self, message: &str) -> String {
        let (begin, end) = {
            let source = self.ts.borrow();
            let lexer = source.lexer();
            (lexer.begin_line() as i32 + 1, lexer.end_line() as i32 + 1)
        };
        if message.contains("EOF") && begin != end {
            format!(
                "Lexical {{error: EOF reached, possibly open comment starting around line {}",
                begin - 1
            )
        } else {
            message.to_string()
        }
    }

    /// Copia a árvore que começa em `root` para o tipo público.
    fn snapshot(&self, root: N) -> SyntaxTree {
        let nodes = self.nodes.borrow();
        let mut out = Vec::with_capacity(nodes.len());
        for node in nodes.iter() {
            let heirs = node.heirs();
            let children = if node.zero.is_none() && node.one.is_none() {
                Vec::new()
            } else {
                heirs
                    .items()
                    .iter()
                    .map(|child| (!child.is_null()).then(|| child.index()))
                    .collect()
            };
            out.push(TreeNode {
                kind: node.kind,
                image: node.image.clone(),
                location: node.location,
                zero_len: node.zero.as_ref().map(Vec::len),
                one_len: node.one.as_ref().map(Vec::len),
                children,
                comments: node.pre_comments.clone(),
                file_name: node.file_name.clone(),
                original_image: node.original_image.clone(),
            });
        }
        SyntaxTree {
            nodes: out,
            root: root.index(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panic_that_starts_with_a_java_class_is_that_exception() {
        let payload: Box<dyn std::any::Any + Send> =
            Box::new("NumberFormatException: For input string: \"9\"".to_string());
        let exception = java_exception(payload.as_ref()).expect("exceção conhecida");
        assert_eq!(exception.class, "java.lang.NumberFormatException");
        assert_eq!(exception.message, "For input string: \"9\"");
    }

    #[test]
    fn any_other_panic_is_not_an_exception_of_the_jar() {
        let payload: Box<dyn std::any::Any + Send> =
            Box::new("internal error: entered unreachable code");
        assert!(java_exception(payload.as_ref()).is_none());
    }
}
