//! Os métodos do parser que o código gerado chama como se fossem campos e construtores de Java:
//! acesso a nós e tokens, os construtores de `SyntaxTreeNode`, a tabela de filhos
//! (`heirsTable`) e a pilha de mensagens de `bpa`/`epa`.
//!
//! Derivado de `javacc/tla+.jj` (linhas 700-870) e de `SyntaxTreeNode.java` do TLA+ Tools, tag
//! v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use super::fail::PResult;
use super::handles::{Arr, Tok, N};
use super::node::Stn;
use super::state::Parser;

const UNKNOWN_MODULE: &str = "--unknown--";

impl Parser {
    // ----- tokens -----
    fn with_token<T>(&self, token: Tok, read: impl FnOnce(&super::tokens::Tk) -> T) -> T {
        assert!(token >= 0, "NullPointerException: token nulo");
        let source = self.ts.borrow();
        read(&source.tokens[token as usize])
    }

    pub(crate) fn tk_kind(&self, token: Tok) -> i32 {
        self.with_token(token, |t| t.kind)
    }

    pub(crate) fn tk_image(&self, token: Tok) -> String {
        self.with_token(token, |t| t.image().to_string())
    }

    pub(crate) fn tk_begin_line(&self, token: Tok) -> i32 {
        self.with_token(token, |t| t.begin_line)
    }

    pub(crate) fn tk_begin_column(&self, token: Tok) -> i32 {
        self.with_token(token, |t| t.begin_column)
    }

    pub(crate) fn tk_end_column(&self, token: Tok) -> i32 {
        self.with_token(token, |t| t.end_column)
    }

    pub(crate) fn tk_set_kind(&self, token: Tok, kind: i32) {
        assert!(token >= 0, "NullPointerException: token nulo");
        self.ts.borrow_mut().tokens[token as usize].kind = kind;
    }

    // ----- nós -----
    fn node<T>(&self, node: N, read: impl FnOnce(&Stn) -> T) -> T {
        read(&self.nodes.borrow()[node.index()])
    }

    fn node_mut<T>(&self, node: N, write: impl FnOnce(&mut Stn) -> T) -> T {
        write(&mut self.nodes.borrow_mut()[node.index()])
    }

    pub(crate) fn n_image(&self, node: N) -> String {
        self.node(node, |n| n.image.clone())
    }

    pub(crate) fn n_kind(&self, node: N) -> i32 {
        self.node(node, |n| n.kind)
    }

    pub(crate) fn n_is_kind(&self, node: N, kind: i32) -> bool {
        self.n_kind(node) == kind
    }

    pub(crate) fn n_zero(&self, node: N) -> Arr {
        self.node(node, |n| {
            n.zero.clone().map_or_else(Arr::null, Arr::from_vec)
        })
    }

    pub(crate) fn n_location(&self, node: N, index: i32) -> i32 {
        assert!(
            (0..4).contains(&index),
            "ArrayIndexOutOfBoundsException: {index}"
        );
        self.node(node, |n| n.location[index as usize])
    }

    pub(crate) fn n_set_image(&self, node: N, image: String) {
        self.node_mut(node, |n| n.image = image);
    }

    pub(crate) fn n_set_kind(&self, node: N, kind: i32) {
        self.node_mut(node, |n| n.kind = kind);
    }

    pub(crate) fn n_set_original_image(&self, node: N, image: String) {
        self.node_mut(node, |n| n.original_image = Some(image));
    }

    pub(crate) fn n_heirs(&self, node: N) -> Arr {
        self.node(node, |n| n.heirs())
    }

    fn n_file_name(&self, node: N) -> Option<String> {
        self.node(node, |n| n.file_name.clone())
    }

    /// `node.getLocation().toString()`.
    pub(crate) fn n_location_string(&self, node: N) -> String {
        let (name, [bl, bc, el, ec]) = self.node(node, |n| (n.file_name.clone(), n.location));
        match name {
            None => format!("line {bl}, col {bc} to line {el}, col {ec} of module null"),
            Some(name) if name != UNKNOWN_MODULE && bl == 0 && bc == 0 && el == 0 && ec == 0 => {
                format!("In module {name}")
            }
            Some(name) => format!("line {bl}, col {bc} to line {el}, col {ec} of module {name}"),
        }
    }

    // ----- construtores de SyntaxTreeNode -----
    fn add_node(&self, mut node: Stn) -> N {
        let mut nodes = self.nodes.borrow_mut();
        node.update_location(&nodes);
        nodes.push(node);
        N(nodes.len() as i32 - 1)
    }

    fn push_node(&self, node: Stn) -> N {
        let mut nodes = self.nodes.borrow_mut();
        nodes.push(node);
        N(nodes.len() as i32 - 1)
    }

    /// `new SyntaxTreeNode(fn, Token)`.
    pub(crate) fn stn_token(&self, file: Option<String>, token: Tok) -> N {
        let kind = self.tk_kind(token);
        self.stn_kind_token(file, kind, token)
    }

    /// `new SyntaxTreeNode(fn, kind, Token)`.
    pub(crate) fn stn_kind_token(&self, file: Option<String>, kind: i32, token: Tok) -> N {
        let node = self.with_token(token, |t| Stn::from_token(file, kind, t));
        self.push_node(node)
    }

    /// `new SyntaxTreeNode(fn, kind, a[])`.
    pub(crate) fn stn_kind_arr(&self, file: Option<String>, kind: i32, zero: Arr) -> N {
        self.add_node(Stn::with_children(
            file,
            kind,
            zero.to_option().cloned(),
            None,
        ))
    }

    /// `new SyntaxTreeNode(kind, a[])`: o módulo vem do primeiro filho.
    pub(crate) fn stn_kind_arr_nofn(&self, kind: i32, zero: Arr) -> N {
        let file = self.n_file_name(zero.get(0));
        self.stn_kind_arr(file, kind, zero)
    }

    /// `new SyntaxTreeNode(fn, kind, a, b[])`.
    pub(crate) fn stn_kind_n_arr(&self, file: Option<String>, kind: i32, a: N, b: Arr) -> N {
        let zero = (!a.is_null()).then(|| vec![a]);
        self.add_node(Stn::with_children(file, kind, zero, b.to_option().cloned()))
    }

    /// `new SyntaxTreeNode(fn, kind, a[], b[])`.
    pub(crate) fn stn_kind_arr_arr(&self, file: Option<String>, kind: i32, a: Arr, b: Arr) -> N {
        let node = Stn::with_children(file, kind, a.to_option().cloned(), b.to_option().cloned());
        self.add_node(node)
    }

    /// `new SyntaxTreeNode(kind, a, b)`.
    pub(crate) fn stn_kind_n_n(&self, kind: i32, a: N, b: N) -> N {
        let file = self.n_file_name(a);
        self.add_node(Stn::with_children(file, kind, Some(vec![a, b]), None))
    }

    /// `new SyntaxTreeNode(kind, a, b, c)`.
    pub(crate) fn stn_kind_n_n_n(&self, kind: i32, a: N, b: N, c: N) -> N {
        let file = self.n_file_name(a);
        self.add_node(Stn::with_children(file, kind, Some(vec![a, b, c]), None))
    }

    // ----- tabela de filhos e pilha de mensagens -----
    pub(crate) fn add_heir(&self, node: N) {
        self.heirs_table.borrow_mut().push(node);
    }

    /// `getLastHeirs()`: os filhos desde a última marca nula, que fica; nulo se não houver nenhum.
    pub(crate) fn get_last_heirs(&self) -> Arr {
        let mut table = self.heirs_table.borrow_mut();
        let mut index = table.len() as i64 - 1;
        while table[usize::try_from(index).expect("ArrayIndexOutOfBoundsException: -1")] != N::NULL
        {
            index -= 1;
        }
        let first = index as usize + 1;
        if first == table.len() {
            return Arr::null();
        }
        let items = table.split_off(first);
        Arr::from_vec(items)
    }

    fn pop_heir(&self) -> bool {
        self.heirs_table
            .borrow_mut()
            .pop()
            .expect("ArrayIndexOutOfBoundsException: -1")
            == N::NULL
    }

    /// `bpa(s)`: começo de uma produção.
    pub(crate) fn bpa(&self, name: String) -> PResult<()> {
        self.add_heir(N::NULL);
        let first = self.get_token(1)?;
        self.msg_stack.borrow_mut().push((name, first));
        self.set_expecting(String::new());
        Ok(())
    }

    /// `epa()`: fim de uma produção.
    pub(crate) fn epa(&self) {
        self.msg_stack
            .borrow_mut()
            .pop()
            .expect("ArrayIndexOutOfBoundsException: pilha de mensagens vazia");
        let balanced = self.pop_heir();
        assert!(
            balanced,
            "SANY_PARSER_CHECK_2: epa() sem a marca da produção"
        );
        self.set_expecting(String::new());
    }

    /// `PErrors.push(new ParseError(message))`.
    pub(crate) fn push_parse_error(&self, message: String, _backup: Option<String>) {
        self.errors.borrow_mut().push(message);
    }

    pub(crate) fn assert_check(&self, condition: bool, label: &str) {
        assert!(condition, "{label}");
    }

    pub(crate) fn internals_push(&self, entry: Option<String>) {
        self.internals.borrow_mut().push(entry);
    }

    /// `do { pop = internals.pop(); } while (pop != null)`.
    pub(crate) fn internals_pop_to_marker(&self) {
        loop {
            let popped = self
                .internals
                .borrow_mut()
                .pop()
                .expect("EmptyStackException");
            if popped.is_none() {
                return;
            }
        }
    }

    /// `addDependency(s)`: registra o módulo estendido, se `internals` ainda não o tem.
    pub(crate) fn add_dependency(&self, name: String) {
        let known = self
            .internals
            .borrow()
            .iter()
            .any(|e| e.as_deref() == Some(name.as_str()));
        if !known {
            self.dependencies.borrow_mut().push(name);
        }
    }

    /// `reduceString(s)`: tira as barras de escape de um texto (as aspas ficam).
    pub(crate) fn reduce_string(&self, text: String) -> String {
        let units: Vec<u16> = text.encode_utf16().collect();
        let mut copy: Vec<u16> = Vec::with_capacity(units.len());
        let (mut i, mut j) = (0usize, 0usize);
        while i != units.len() {
            if units[i] == u16::from(b'\\') {
                i += 1;
                let c = *units.get(i).expect("StringIndexOutOfBoundsException");
                match u8::try_from(c) {
                    Ok(b'\\') => copy.push(u16::from(b'\\')),
                    Ok(b'n') => copy.push(0x0A),
                    Ok(b'r') => copy.push(0x0D),
                    Ok(b'f') => copy.push(0x0C),
                    Ok(b't') => copy.push(0x09),
                    Ok(b'"') => copy.push(u16::from(b'"')),
                    _ => {}
                }
            } else {
                copy.push(units[i]);
            }
            i += 1;
            j += 1;
        }
        copy.resize(j, 0);
        // `return UniqueString.uniqueStringOf(copy.toString())`
        let reduced = String::from_utf16_lossy(&copy);
        tla_intern::intern(&reduced);
        reduced
    }
}
