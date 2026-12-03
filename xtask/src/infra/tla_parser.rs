//! O parser novo (crate `tla-syntax`) como `DumpProducer`: escreve a árvore sintática, ou os erros
//! que o parser imprime, no formato de `domain::dump` (o mesmo de `oracle-tools/TreeDump.java`).

use std::fmt::Write;

use tla_syntax::parser::{kind_name, parse, ParseOutcome, SyntaxTree};

use crate::domain::ports::DumpProducer;

const DUMP_STACK_BYTES: usize = 512 * 1024 * 1024;

const JVM_GENERATED: &[&str] = &[
    "java.lang.NullPointerException",
    "java.lang.ArrayIndexOutOfBoundsException",
    "java.lang.StringIndexOutOfBoundsException",
    "java.lang.NegativeArraySizeException",
    "java.util.EmptyStackException",
];

pub struct TlaSyntaxParser;

impl DumpProducer for TlaSyntaxParser {
    fn dump_of(&self, text: &str) -> String {
        // Escrever uma árvore muito funda também recursa fundo.
        std::thread::scope(|scope| {
            std::thread::Builder::new()
                .name("tla-parser-dump".to_string())
                .stack_size(DUMP_STACK_BYTES)
                .spawn_scoped(scope, || render(&parse(text)))
                .expect("criar a thread do dump")
                .join()
                .expect("a escrita do dump não deve falhar")
        })
    }
}

fn render(outcome: &ParseOutcome) -> String {
    let mut out = String::new();
    if let Some(exception) = &outcome.exception {
        // O texto das exceções geradas pela JVM não é medida: o oráculo só guarda a classe.
        let message = if JVM_GENERATED.contains(&exception.class.as_str()) {
            "-".to_string()
        } else {
            escape(&exception.message)
        };
        let _ = writeln!(out, "#exception\t{}\t{message}", exception.class);
        return out;
    }
    match &outcome.tree {
        Some(tree) => {
            write_node(&mut out, tree, tree.root, 0);
            out.push_str("#dependencies");
            for dependency in &outcome.dependencies {
                let _ = write!(out, "\t{}", escape(dependency));
            }
            out.push_str("\n#parsed\n");
        }
        None => {
            out.push_str("#failed\n");
            for error in &outcome.errors {
                let _ = writeln!(out, "#error\t{}", escape(error));
            }
            let _ = writeln!(out, "#stdout\t{}", escape(&outcome.stdout));
        }
    }
    out
}

fn write_node(out: &mut String, tree: &SyntaxTree, index: usize, depth: usize) {
    let node = &tree.nodes[index];
    let [bl, bc, el, ec] = node.location;
    let length = |len: Option<usize>| len.map_or("-".to_string(), |n| n.to_string());
    let _ = write!(
        out,
        "{depth}\t{}\t{}\t{bl}:{bc}:{el}:{ec}\t{}\t{}",
        kind_name(node.kind),
        escape(&node.image),
        length(node.zero_len),
        length(node.one_len)
    );
    for comment in &node.comments {
        let _ = write!(out, "\t{}", escape(comment));
    }
    out.push('\n');
    for child in &node.children {
        match child {
            Some(child) => write_node(out, tree, *child, depth + 1),
            None => {
                let _ = writeln!(out, "{}\t#null-child", depth + 1);
            }
        }
    }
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
    fn a_small_module_is_dumped_as_a_tree() {
        let dump = TlaSyntaxParser.dump_of("---- MODULE M ----\nVARIABLE x\n====\n");
        assert!(
            dump.starts_with("0\tN_Module\tN_Module\t1:1:3:4\t4\t-\n"),
            "{dump}"
        );
        assert!(dump.ends_with("#parsed\n"), "{dump}");
    }

    #[test]
    fn a_syntax_error_is_dumped_with_its_message() {
        let dump = TlaSyntaxParser.dump_of("---- MODULE M ----\nx == [a |-> 1\n====\n");
        assert!(
            dump.starts_with("#failed\n#error\t***Parse Error***"),
            "{dump}"
        );
    }
}
