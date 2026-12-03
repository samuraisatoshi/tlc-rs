//! A pilha das listas de conjunção e disjunção em andamento: a coluna onde cada uma começou, para
//! saber se um token ainda pertence a ela.
//!
//! Derivado de `tla2sany/parser/BracketStack.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use super::generated::kinds::NULL_ID;

pub(crate) struct BracketStack {
    stack: Vec<(i32, i32)>,
    classes: Vec<i32>,
    class_index: i32,
}

impl BracketStack {
    pub(crate) fn new() -> BracketStack {
        BracketStack {
            stack: vec![(0, -1)],
            classes: vec![0; NULL_ID as usize],
            class_index: 0,
        }
    }

    pub(crate) fn new_class(&mut self) {
        self.class_index += 1;
    }

    pub(crate) fn register_in_current_class(&mut self, kind: i32) {
        if self.class_index == 0 {
            self.class_index += 1;
        }
        self.classes[kind as usize] = self.class_index;
    }

    fn class_of(&self, kind: i32) -> i32 {
        assert!(
            kind >= 0 && (kind as usize) < self.classes.len(),
            "ArrayIndexOutOfBoundsException: kind {kind}"
        );
        self.classes[kind as usize]
    }

    pub(crate) fn new_reference(&mut self, offset: i32, kind: i32) {
        let class = self.class_of(kind);
        self.stack.push((offset, class));
    }

    pub(crate) fn pop_reference(&mut self) {
        self.stack.pop();
    }

    pub(crate) fn on_reference(&self, offset: i32, kind: i32) -> bool {
        let (top_offset, top_class) = *self.stack.last().expect("EmptyStackException");
        self.class_of(kind) == top_class && top_offset == offset
    }

    /// `Offset - 1 < o`: `o` é uma coluna de início; `Offset` é a coluna final do `/\` ou `\/`.
    pub(crate) fn above_reference(&self, offset: i32) -> bool {
        let (top_offset, _) = *self.stack.last().expect("EmptyStackException");
        top_offset - 1 < offset
    }
}
