//! A árvore de elementos do exportador e o dump canônico dela: o mesmo texto que a ferramenta
//! `SemanticDump.java` escreve para o grafo do jar, com os identificadores renumerados pela ordem
//! de aparição e a tabela de símbolos impressa na ordem canônica.
//!
//! Derivado de `tla2sany/xml/XMLExporter.java` e de `SymbolContext.java` do TLA+ Tools, tag
//! v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::graph::Nid;

/// Um elemento do XML. Folha (sem filhos): o texto vale; `uid` marca o elemento `UID`.
#[derive(Debug, Clone)]
pub struct Element {
    pub tag: String,
    pub text: String,
    pub uid: Option<Nid>,
    pub children: Vec<Element>,
}

impl Element {
    pub fn new(tag: &str) -> Element {
        Element {
            tag: tag.to_string(),
            text: String::new(),
            uid: None,
            children: Vec::new(),
        }
    }

    pub fn text(tag: &str, text: &str) -> Element {
        Element {
            text: text.to_string(),
            ..Element::new(tag)
        }
    }

    pub fn uid(id: Nid) -> Element {
        Element {
            uid: Some(id),
            ..Element::new("UID")
        }
    }

    /// `appendElement(doc, tag, child)`.
    pub fn wrap(tag: &str, child: Element) -> Element {
        let mut element = Element::new(tag);
        element.children.push(child);
        element
    }

    pub fn push(&mut self, child: Element) {
        self.children.push(child);
    }

    /// `insertBefore(child, firstChild)`.
    pub fn push_front(&mut self, child: Element) {
        self.children.insert(0, child);
    }
}

/// Os módulos exportados, o nome do raiz e a tabela de símbolos (definição de cada UID).
pub struct Export {
    pub root: String,
    pub modules: Vec<Element>,
    pub context: BTreeMap<Nid, Element>,
}

/// O texto de um valor no dump: `\`, quebra de linha, retorno de carro e tabulação escritos como
/// `\\`, `\n`, `\r` e `\t`.
pub fn escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

struct Canonical<'a> {
    out: String,
    numbers: HashMap<Nid, usize>,
    order: Vec<Nid>,
    context: &'a BTreeMap<Nid, Element>,
}

impl Canonical<'_> {
    fn number(&mut self, uid: Nid) -> usize {
        if let Some(&known) = self.numbers.get(&uid) {
            return known;
        }
        let number = self.numbers.len();
        self.numbers.insert(uid, number);
        self.order.push(uid);
        number
    }

    fn node(&mut self, element: &Element, depth: usize) {
        if let Some(uid) = element.uid {
            let number = self.number(uid);
            self.out.push_str(&format!("{depth}\tUID\t#{number}\n"));
            return;
        }
        self.out.push_str(&format!("{depth}\t{}", element.tag));
        if element.children.is_empty() {
            self.out.push('\t');
            self.out.push_str(&escape(&element.text));
        }
        self.out.push('\n');
        for child in &element.children {
            self.node(child, depth + 1);
        }
    }
}

/// O dump canônico do grafo: `#root`, os módulos, as entradas da tabela na ordem canônica e a
/// contagem das não referenciadas.
pub fn canonical_dump(export: &Export) -> String {
    let mut writer = Canonical {
        out: String::new(),
        numbers: HashMap::new(),
        order: Vec::new(),
        context: &export.context,
    };
    writer
        .out
        .push_str(&format!("#root\t{}\n", escape(&export.root)));
    for module in &export.modules {
        writer.node(module, 0);
    }
    let mut done: HashSet<Nid> = HashSet::new();
    let mut next = 0;
    while next < writer.order.len() {
        let uid = writer.order[next];
        next += 1;
        if let Some(definition) = writer.context.get(&uid) {
            if done.insert(uid) {
                let number = writer.numbers[&uid];
                writer.out.push_str(&format!("#context\t{number}\n"));
                writer.node(definition, 1);
            }
        }
    }
    writer.out.push_str(&format!(
        "#unreferenced\t{}\n",
        export.context.len() - done.len()
    ));
    writer.out
}
