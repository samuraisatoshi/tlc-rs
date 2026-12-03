//! O estado do parser: tudo o que `TLAplusParser.java` guarda em campos. Os campos mutáveis são
//! `Cell` e `RefCell` para que os métodos tomem `&self`, e a ordem de avaliação das ações de Java
//! (chamadas aninhadas nos argumentos) valha sem empréstimos aninhados.
//!
//! Derivado de `javacc/tla+.jj` (seção `PARSER_BEGIN`) e do gerado `TLAplusParser.java` do TLA+
//! Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja NOTICE.

use std::cell::{Cell, RefCell};

use super::bracket_stack::BracketStack;
use super::generated::kinds::{AND, ASSUME, LBR, OR, PROOF};
use super::handles::{Op, Tok, N};
use super::node::Stn;
use super::operators::Operators;
use super::tokens::TokenSource;

/// Um elemento da pilha de operadores: o nó e, se for um operador, o `Operator` dele.
#[derive(Clone)]
pub(crate) struct Sel {
    pub(crate) op: Op,
    pub(crate) node: N,
}

/// Uma entrada de `jj_2_rtns`: um lookahead sintático lembrado para o relatório de erro.
#[derive(Clone, Copy, Default)]
pub(crate) struct JjCall {
    pub(crate) gen: i32,
    pub(crate) first: Tok,
    pub(crate) arg: i32,
}

/// As sequências de tokens esperadas que `jj_add_error_token` acumula.
pub(crate) struct ExpectedTokens {
    pub(crate) entries: Vec<Vec<i32>>,
    pub(crate) last_tokens: Vec<i32>,
    pub(crate) end_pos: i32,
}

pub(crate) const LA1_POINTS: usize = 140;
pub(crate) const LOOKAHEAD_CALLS: usize = 77;
pub(crate) const MAX_PROOF_DEPTH: i32 = 100;

pub(crate) struct Parser {
    pub(crate) ts: RefCell<TokenSource>,
    /// `token`: o último token consumido.
    pub(crate) cur: Cell<Tok>,
    pub(crate) jj_ntk: Cell<i32>,
    pub(crate) jj_gen: Cell<i32>,
    pub(crate) jj_la1: Vec<Cell<i32>>,
    pub(crate) jj_scanpos: Cell<Tok>,
    pub(crate) jj_lastpos: Cell<Tok>,
    pub(crate) jj_la: Cell<i32>,
    pub(crate) looking_ahead: Cell<bool>,
    pub(crate) jj_sem_la: Cell<bool>,
    pub(crate) jj_rescan: Cell<bool>,
    pub(crate) jj_kind: Cell<i32>,
    pub(crate) jj_calls: RefCell<Vec<Vec<JjCall>>>,
    pub(crate) expected: RefCell<ExpectedTokens>,
    pub(crate) nodes: RefCell<Vec<Stn>>,
    pub(crate) mn: RefCell<Option<String>>,
    pub(crate) expecting: RefCell<String>,
    pub(crate) last_op: RefCell<Op>,
    pub(crate) anchor: Cell<N>,
    pub(crate) fairness_hook: Cell<N>,
    pub(crate) decimal_flag: Cell<bool>,
    pub(crate) number_flag: Cell<bool>,
    pub(crate) proof_depth: Cell<i32>,
    pub(crate) proof_levels: RefCell<Vec<i32>>,
    pub(crate) heirs_table: RefCell<Vec<N>>,
    pub(crate) msg_stack: RefCell<Vec<(String, Tok)>>,
    pub(crate) internals: RefCell<Vec<Option<String>>>,
    pub(crate) dependencies: RefCell<Vec<String>>,
    pub(crate) errors: RefCell<Vec<String>>,
    pub(crate) operators: Operators,
    pub(crate) fcn_op: Op,
    pub(crate) op_stack: RefCell<Vec<Vec<Sel>>>,
    pub(crate) bstack: RefCell<BracketStack>,
}

impl Parser {
    /// Um parser sobre o texto, no estado em que `parse()` o encontra: as classes do
    /// `BracketStack` registradas e o `token` inicial.
    pub(crate) fn new(text: &str) -> Parser {
        let operators = Operators::standard();
        // `FcnOp = Operators.getOperator(uniqueStringOf("["))` e `At = uniqueStringOf("@")`, os
        // inicializadores de campo do `TLAplusParser`.
        tla_intern::intern("[");
        tla_intern::intern("@");
        let fcn_op = operators.get("[");
        let mut bstack = BracketStack::new();
        bstack.new_class();
        bstack.register_in_current_class(AND);
        bstack.new_class();
        bstack.register_in_current_class(OR);
        bstack.new_class();
        bstack.register_in_current_class(PROOF);
        bstack.new_class();
        bstack.register_in_current_class(LBR);
        bstack.new_class();
        bstack.register_in_current_class(ASSUME);
        Parser {
            ts: RefCell::new(TokenSource::new(text)),
            cur: Cell::new(0),
            jj_ntk: Cell::new(-1),
            jj_gen: Cell::new(0),
            jj_la1: (0..LA1_POINTS).map(|_| Cell::new(-1)).collect(),
            jj_scanpos: Cell::new(super::handles::NULL_TOK),
            jj_lastpos: Cell::new(super::handles::NULL_TOK),
            jj_la: Cell::new(0),
            looking_ahead: Cell::new(false),
            jj_sem_la: Cell::new(false),
            jj_rescan: Cell::new(false),
            jj_kind: Cell::new(-1),
            jj_calls: RefCell::new(vec![vec![JjCall::default()]; LOOKAHEAD_CALLS]),
            expected: RefCell::new(ExpectedTokens {
                entries: Vec::new(),
                last_tokens: vec![0; 100],
                end_pos: 0,
            }),
            nodes: RefCell::new(Vec::new()),
            mn: RefCell::new(None),
            expecting: RefCell::new("nothing".to_string()),
            last_op: RefCell::new(None),
            anchor: Cell::new(N::NULL),
            fairness_hook: Cell::new(N::NULL),
            decimal_flag: Cell::new(false),
            number_flag: Cell::new(false),
            proof_depth: Cell::new(-1),
            proof_levels: RefCell::new(vec![0; MAX_PROOF_DEPTH as usize]),
            heirs_table: RefCell::new(Vec::new()),
            msg_stack: RefCell::new(Vec::new()),
            internals: RefCell::new(Vec::new()),
            dependencies: RefCell::new(Vec::new()),
            errors: RefCell::new(Vec::new()),
            operators,
            fcn_op,
            op_stack: RefCell::new(Vec::new()),
            bstack: RefCell::new(bstack),
        }
    }

    // ----- campos acessados por métodos -----
    pub(crate) fn mn(&self) -> Option<String> {
        self.mn.borrow().clone()
    }

    pub(crate) fn set_mn(&self, name: String) {
        *self.mn.borrow_mut() = Some(name);
    }

    pub(crate) fn expecting(&self) -> String {
        self.expecting.borrow().clone()
    }

    pub(crate) fn set_expecting(&self, text: String) {
        *self.expecting.borrow_mut() = text;
    }

    pub(crate) fn last_op(&self) -> Op {
        self.last_op.borrow().clone()
    }

    pub(crate) fn set_last_op(&self, op: Op) {
        *self.last_op.borrow_mut() = op;
    }

    pub(crate) fn fcn_op(&self) -> Op {
        self.fcn_op.clone()
    }

    /// `Operators.getOperator(UniqueString.uniqueStringOf(name))`.
    pub(crate) fn get_operator(&self, name: String) -> Op {
        tla_intern::intern(&name);
        self.operators.get(&name)
    }

    pub(crate) fn switch_to(&self, _state: i32) {
        self.ts.borrow_mut().switch_to_default();
    }
}
