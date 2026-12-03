//! O leitor do texto de um valor (`toString`) para a árvore que o formatador percorre: constantes, conjuntos, sequências, registros, funções, intervalos e SUBSET.
//!
//! Derivado de `tlc2/pprint/Parse.java e Node.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use super::java_char::{is_digit, is_letter_or_digit, is_whitespace};
use super::Fail;

pub(super) const CONSTANT: i32 = 1;
pub(super) const SET: i32 = 2;
pub(super) const SEQUENCE: i32 = 3;
pub(super) const RECORD: i32 = 4;
pub(super) const RECORDPAIR: i32 = 5;
pub(super) const FUNCTION: i32 = 6;
pub(super) const FUNCTIONPAIR: i32 = 7;
pub(super) const SUBSET: i32 = 8;

const REC_DIV: &str = "|->";
const FUN_DIV: &str = ":>";
const FUN_SEP: &str = "@@";
const INT_DIV: &str = "..";
const SS_DIV: &str = "SUBSET";

/// Um nó da árvore (`Node`): o intervalo do texto que ele cobre (`first` e `last`, inclusive), o
/// primeiro filho e o próximo irmão, por índice na arena da árvore.
#[derive(Debug, Clone)]
pub(super) struct Node {
    ty: i32,
    first: i32,
    last: i32,
    children: Option<usize>,
    next: Option<usize>,
}

/// A árvore e o texto (em unidades UTF-16, como o `String` do Java) sobre o qual ela foi lida.
pub(super) struct Tree {
    text: Vec<u16>,
    nodes: Vec<Node>,
    root: usize,
}

impl Tree {
    /// `Parse.parse(string, 0)`.
    pub(super) fn parse(text: Vec<u16>) -> Result<Tree, Fail> {
        let mut tree = Tree {
            text,
            nodes: Vec::new(),
            root: 0,
        };
        tree.root = tree.parse_at(0)?;
        Ok(tree)
    }

    pub(super) fn root(&self) -> usize {
        self.root
    }

    pub(super) fn last(&self, node: usize) -> i32 {
        self.nodes[node].last
    }

    pub(super) fn ty(&self, node: usize) -> i32 {
        self.nodes[node].ty
    }

    pub(super) fn children(&self, node: usize) -> Option<usize> {
        self.nodes[node].children
    }

    pub(super) fn next(&self, node: usize) -> Option<usize> {
        self.nodes[node].next
    }

    /// `Node.length()`.
    pub(super) fn length(&self, node: usize) -> i32 {
        self.nodes[node].last - self.nodes[node].first + 1
    }

    /// `Node.value()`: o trecho do texto que o nó cobre.
    pub(super) fn value(&self, node: usize) -> String {
        let first = self.nodes[node].first as usize;
        let last = self.nodes[node].last as usize;
        String::from_utf16_lossy(&self.text[first..=last])
    }

    fn len(&self) -> i32 {
        self.text.len() as i32
    }

    /// `string.charAt(index)`: fora do texto é `StringIndexOutOfBoundsException`.
    fn at(&self, index: i32) -> Result<u16, Fail> {
        usize::try_from(index)
            .ok()
            .and_then(|i| self.text.get(i).copied())
            .ok_or(Fail)
    }

    fn is_at(&self, index: i32, unit: char) -> Result<bool, Fail> {
        Ok(self.at(index)? == unit as u16)
    }

    /// `string.regionMatches(index, other, 0, other.length())`.
    fn region_matches(&self, index: i32, other: &str) -> bool {
        let Ok(start) = usize::try_from(index) else {
            return false;
        };
        let wanted: Vec<u16> = other.encode_utf16().collect();
        self.text
            .get(start..start + wanted.len())
            .is_some_and(|slice| slice == wanted.as_slice())
    }

    fn add(&mut self, ty: i32, first: i32, last: i32) -> usize {
        self.nodes.push(Node {
            ty,
            first,
            last,
            children: None,
            next: None,
        });
        self.nodes.len() - 1
    }

    /// `Parse.skipWhitespace(string, index)`.
    fn skip_whitespace(&self, index: i32) -> Result<i32, Fail> {
        let mut i = index;
        while is_whitespace(self.at(i)?) {
            i += 1;
        }
        Ok(i)
    }

    /// `Parse.parse(string, index)`.
    fn parse_at(&mut self, index: i32) -> Result<usize, Fail> {
        if self.text.is_empty() || index < 0 || index > self.len() - 1 {
            return Err(Fail);
        }
        let index = self.skip_whitespace(index)?;
        let unit = self.at(index)?;
        if unit == b'{' as u16 {
            return self.parse_set(index);
        }
        if unit == b'<' as u16 {
            return self.parse_sequence(index);
        }
        if unit == b'[' as u16 {
            return self.parse_record(index);
        }
        if unit == b'(' as u16 {
            return self.parse_function(index);
        }
        if self.region_matches(index, SS_DIV) {
            return self.parse_subset(index);
        }
        self.parse_constant(index)
    }

    /// Acrescenta `node` à lista que começa em `first` e termina em `last` (`firstelement` e
    /// `lastelement` do original).
    fn append(&mut self, first: &mut Option<usize>, last: &mut Option<usize>, node: usize) {
        match *last {
            None => *first = Some(node),
            Some(previous) => self.nodes[previous].next = Some(node),
        }
        *last = Some(node);
    }

    /// Pula a vírgula entre elementos e o espaço em volta; devolve a nova posição.
    fn skip_separator(&self, mut last: i32) -> Result<i32, Fail> {
        last = self.skip_whitespace(last)?;
        if self.is_at(last, ',')? {
            last += 1;
        }
        self.skip_whitespace(last)
    }

    fn parse_set(&mut self, index: i32) -> Result<usize, Fail> {
        let node = self.add(SET, index, 0);
        let (mut first_element, mut last_element) = (None, None);
        let mut last = self.skip_whitespace(index + 1)?;
        while !self.is_at(last, '}')? {
            let element = self.parse_at(last)?;
            self.append(&mut first_element, &mut last_element, element);
            last = self.skip_separator(self.nodes[element].last + 1)?;
        }
        self.nodes[node].children = first_element;
        self.nodes[node].last = last;
        Ok(node)
    }

    fn parse_sequence(&mut self, index: i32) -> Result<usize, Fail> {
        let node = self.add(SEQUENCE, index, 0);
        let (mut first_element, mut last_element) = (None, None);
        let mut last = self.skip_whitespace(index + 2)?;
        while !self.is_at(last, '>')? {
            let element = self.parse_at(last)?;
            self.append(&mut first_element, &mut last_element, element);
            last = self.skip_separator(self.nodes[element].last + 1)?;
        }
        // aponta o segundo '>' de '>>'
        last += 1;
        self.nodes[node].children = first_element;
        self.nodes[node].last = last;
        Ok(node)
    }

    fn parse_record(&mut self, index: i32) -> Result<usize, Fail> {
        let node = self.add(RECORD, index, 0);
        let (mut first_element, mut last_element) = (None, None);
        let mut last = self.skip_whitespace(index + 1)?;
        while !self.is_at(last, ']')? {
            let element = self.parse_pair(last, RECORDPAIR, REC_DIV)?;
            self.append(&mut first_element, &mut last_element, element);
            last = self.skip_separator(self.nodes[element].last + 1)?;
        }
        self.nodes[node].children = first_element;
        self.nodes[node].last = last;
        Ok(node)
    }

    /// `parseRecordPair` e `parseFunctionPair`: `campo |-> valor` ou `argumento :> valor`.
    fn parse_pair(&mut self, index: i32, ty: i32, div: &str) -> Result<usize, Fail> {
        let node = self.add(ty, index, 0);
        let field = self.parse_at(index)?;
        let mut last = self.skip_whitespace(self.nodes[field].last + 1)?;
        if !self.region_matches(last, div) {
            return Err(Fail);
        }
        last += div.len() as i32;
        last = self.skip_whitespace(last)?;
        let value = self.parse_at(last)?;
        self.nodes[field].next = Some(value);
        self.nodes[node].children = Some(field);
        self.nodes[node].last = self.nodes[value].last;
        Ok(node)
    }

    fn parse_function(&mut self, index: i32) -> Result<usize, Fail> {
        let node = self.add(FUNCTION, index, 0);
        let (mut first_pair, mut last_pair) = (None, None);
        let mut last = self.skip_whitespace(index + 1)?;
        while !self.is_at(last, ')')? {
            let pair = self.parse_pair(last, FUNCTIONPAIR, FUN_DIV)?;
            self.append(&mut first_pair, &mut last_pair, pair);
            last = self.skip_whitespace(self.nodes[pair].last + 1)?;
            if self.region_matches(last, FUN_SEP) {
                last += FUN_SEP.len() as i32;
            }
            last = self.skip_whitespace(last)?;
        }
        self.nodes[node].children = first_pair;
        self.nodes[node].last = last;
        Ok(node)
    }

    fn parse_subset(&mut self, index: i32) -> Result<usize, Fail> {
        let node = self.add(SUBSET, index, 0);
        let last = self.skip_whitespace(index + 6)?;
        let element = self.parse_at(last)?;
        self.nodes[node].children = Some(element);
        self.nodes[node].last = self.nodes[element].last;
        Ok(node)
    }

    /// `parseConstant`: cadeia entre aspas (sem escapes, como no original), intervalo `i..j`,
    /// inteiro negativo ou identificador (inteiro, booleano ou valor de modelo).
    fn parse_constant(&mut self, index: i32) -> Result<usize, Fail> {
        let first = self.skip_whitespace(index)?;
        let mut last = first;
        if self.is_at(first, '"')? {
            loop {
                last += 1;
                if self.is_at(last, '"')? {
                    break;
                }
            }
            return Ok(self.add(CONSTANT, first, last));
        }
        if is_digit(self.at(last)?) {
            if let Some(node) = self.parse_interval(index) {
                return Ok(node);
            }
        }
        if self.is_at(last, '-')? {
            last += 1;
            while is_digit(self.at(last)?) {
                last += 1;
                if last == self.len() {
                    break;
                }
            }
            last -= 1;
            return Ok(self.add(CONSTANT, first, last));
        }
        if is_letter_or_digit(self.at(last)?) {
            while is_letter_or_digit(self.at(last)?) {
                last += 1;
                if last == self.len() {
                    break;
                }
            }
            last -= 1;
            return Ok(self.add(CONSTANT, first, last));
        }
        Err(Fail)
    }

    /// `parseInterval`: `i..j`; devolve `None`, e não um erro, se a leitura falha ou sai do texto.
    fn parse_interval(&mut self, index: i32) -> Option<usize> {
        let first = index;
        let mut last = first;
        if !is_digit(self.at(last).ok()?) {
            return None;
        }
        while is_digit(self.at(last).ok()?) {
            last += 1;
        }
        if !self.region_matches(last, INT_DIV) {
            return None;
        }
        last += 2;
        if !is_digit(self.at(last).ok()?) {
            return None;
        }
        while is_digit(self.at(last).ok()?) {
            last += 1;
            if last == self.len() {
                break;
            }
        }
        last -= 1;
        Some(self.add(CONSTANT, first, last))
    }
}
