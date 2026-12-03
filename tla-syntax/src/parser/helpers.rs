//! Os métodos auxiliares que as ações e os lookaheads semânticos da gramática chamam: predicados
//! sobre tokens, `belchDEF` (que insere o token fictício `DEFBREAK`), `matchFcnConst`,
//! `checkIndentation` e os rótulos de expressão.
//!
//! Derivado de `javacc/tla+.jj` (linhas 265-700) do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use super::fail::{Fail, PResult};
use super::generated::kinds::*;
use super::handles::{Op, Tok, N};
use super::operators::Operator;
use super::state::Parser;
use super::tokens::Tk;

const DEFBREAK_IMAGE: &str = "Beginning of definition";

impl Parser {
    /// `initPreviewToken()`: o ponto de partida de uma espiada à frente.
    fn init_preview_token(&self) -> Tok {
        if self.looking_ahead.get() {
            self.jj_scanpos.get()
        } else {
            self.cur.get()
        }
    }

    pub(crate) fn is_op(&self, token: Tok) -> bool {
        (op_57..=op_119).contains(&self.tk_kind(token))
    }

    pub(crate) fn is_infix_op(&self, token: Tok) -> bool {
        (op_1..=op_119).contains(&self.tk_kind(token))
    }

    pub(crate) fn is_postfix_op(&self, token: Tok) -> bool {
        (op_57..=op_70).contains(&self.tk_kind(token))
    }

    pub(crate) fn is_field_name_token(&self, token: Tok) -> bool {
        let kind = self.tk_kind(token);
        (ACTION..=EXCEPT).contains(&kind)
            || kind == EXTENDS
            || (IF..=SF).contains(&kind)
            || kind == STATE
            || (THEN..=WITH).contains(&kind)
            || kind == US
            || (op_112..=op_116).contains(&kind)
    }

    pub(crate) fn is_gen_op(&self, node: N) -> bool {
        [
            N_GenPrefixOp,
            N_GenNonExpPrefixOp,
            N_GenInfixOp,
            N_GenPostfixOp,
            N_FcnAppl,
        ]
        .contains(&self.n_kind(node))
    }

    /// `belchDEF()`: acha o `==` da próxima definição e insere um `DEFBREAK` antes do nome dela.
    /// O percurso olha para trás só até o último token consumido; achar o nome ali perde a
    /// inserção (em Java a cadeia invertida a deixa fora do alcance de `token`).
    pub(crate) fn belch_def(&self) -> PResult<()> {
        let first = self.init_preview_token();
        let mut previous = first;
        let mut current = self.next_of(previous)?;
        let mut next = self.next_of(current)?;
        let before = |t: Tok| -> Tok {
            assert!(t > first, "NullPointerException: token anterior nulo");
            t - 1
        };
        while ![EOF, THEOREM, PROPOSITION, ASSUMPTION, END_MODULE].contains(&self.tk_kind(next)) {
            if self.tk_kind(current) != DEF {
                previous = current;
                current = next;
                next = self.next_of(current)?;
                continue;
            }
            let mut t = previous;
            let kind = self.tk_kind(t);
            if kind == RBR || kind == RSB {
                let mut depth = 1;
                while t != first {
                    t -= 1;
                    let k = self.tk_kind(t);
                    if (k == LBR || k == LSB) && depth == 1 {
                        break;
                    }
                    if (k == LBR || k == LSB) && depth > 1 {
                        depth -= 1;
                    }
                    if k == RBR || k == RSB {
                        depth += 1;
                    }
                }
                if t == first {
                    break;
                }
                if self.tk_kind(t - 1) == IDENTIFIER {
                    t -= 1;
                }
            } else if kind == IDENTIFIER {
                let identifier = t;
                let step = before(t);
                let beyond_is_identifier = t - 1 > first && self.tk_kind(t - 2) == IDENTIFIER;
                if self.is_op(step)
                    && !self.is_postfix_op(step)
                    && (!self.is_infix_op(step) || beyond_is_identifier)
                {
                    t = step;
                    if self.tk_kind(before(t)) == SUBSTITUTE {
                        t = identifier;
                    } else if self.is_infix_op(t) {
                        t = before(t);
                    }
                }
            } else if self.is_op(t) {
                t = before(t);
            }
            if t > first && self.tk_kind(t - 1) != DEFBREAK {
                self.insert_defbreak(t);
            }
            break;
        }
        Ok(())
    }

    /// Insere o token fictício `DEFBREAK` antes de `t`, com a posição dele.
    fn insert_defbreak(&self, t: Tok) {
        let mut source = self.ts.borrow_mut();
        let model = source.tokens[t as usize].clone();
        source.tokens.insert(
            t as usize,
            Tk {
                kind: DEFBREAK,
                image: Some(DEFBREAK_IMAGE.to_string()),
                comments: Vec::new(),
                ..model
            },
        );
    }

    /// `matchFcnConst()`: o que vem é `<<...>> \in` ou `Id, Id... \in`.
    pub(crate) fn match_fcn_const(&self) -> PResult<bool> {
        let mut t = self.next_of(self.init_preview_token())?;
        if self.tk_kind(t) == LAB {
            let mut count = 1;
            while count != 0 {
                t = self.next_of(t)?;
                match self.tk_kind(t) {
                    LAB => count += 1,
                    RAB => count -= 1,
                    _ => {}
                }
                if self.tk_kind(t) == EOF {
                    return Ok(false);
                }
            }
            t = self.next_of(t)?;
            Ok(self.tk_kind(t) == IN)
        } else if self.tk_kind(t) == IDENTIFIER {
            t = self.next_of(t)?;
            while self.tk_kind(t) == COMMA {
                t = self.next_of(t)?;
                if self.tk_kind(t) != IDENTIFIER {
                    return Ok(false);
                }
                t = self.next_of(t)?;
            }
            Ok(self.tk_kind(t) == IN)
        } else {
            Ok(false)
        }
    }

    pub(crate) fn case_sep(&self) -> PResult<bool> {
        let t = self.get_token(1)?;
        Ok(self.tk_kind(t) == CASESEP)
    }

    /// `isLabel(node)`: um identificador, ou uma aplicação cujos argumentos são identificadores
    /// sem prefixo.
    pub(crate) fn is_label(&self, node: N) -> bool {
        if node.is_null() {
            return false;
        }
        if self.n_is_kind(node, N_GeneralId) {
            return self.n_heirs(self.n_heirs(node).get(0)).len() == 0;
        }
        if !self.n_is_kind(node, N_OpApplication) {
            return false;
        }
        let op_args = self.n_heirs(node).get(1);
        let args = self.n_heirs(op_args);
        let mut i = 1;
        while i < args.len() {
            let general = args.get(i);
            if self.n_kind(general) != N_GeneralId {
                return false;
            }
            if self.n_heirs(self.n_heirs(general).get(0)).len() != 0 {
                return false;
            }
            i += 2;
        }
        true
    }

    /// `labelDoesNotChangeParse(expr, labelOp)`.
    pub(crate) fn label_does_not_change_parse(&self, labeled: N, label_op: Op) -> bool {
        if !(self.n_is_kind(labeled, N_InfixExpr) || self.n_is_kind(labeled, N_PostfixExpr)) {
            return true;
        }
        let Some(top) = self.os_top_of_stack() else {
            return true;
        };
        match top.op {
            None => true,
            Some(stack_op) => {
                let label_op = label_op.expect("NullPointerException: labelOp nulo");
                Operator::prec(&stack_op, &label_op)
            }
        }
    }

    /// `checkIndentation(nd, junct)`: todo descendente de `nd`, até a próxima lista de junção,
    /// tem de estar à direita do `/\` ou `\/` do item.
    pub(crate) fn check_indentation(&self, node: N, junct: N) -> PResult<()> {
        let children = self.n_heirs(node);
        for index in 0..children.len() {
            let child = children.get(index);
            if !(self.n_is_kind(child, N_ConjList) || self.n_is_kind(child, N_DisjList)) {
                if !self.bs_above_reference(self.n_location(child, 1)) {
                    return Err(Fail::parse_message(format!(
                        "Item at {} is not properly indented inside conjunction or  disjunction list item at {}",
                        self.n_location_string(child),
                        self.n_location_string(junct)
                    )));
                }
                self.check_indentation(child, junct)?;
            }
        }
        Ok(())
    }

    // ----- pilha de colunas das listas de junção -----
    pub(crate) fn bs_above_reference(&self, offset: i32) -> bool {
        self.bstack.borrow().above_reference(offset)
    }

    pub(crate) fn bs_on_reference(&self, offset: i32, kind: i32) -> bool {
        self.bstack.borrow().on_reference(offset, kind)
    }

    pub(crate) fn bs_new_reference(&self, offset: i32, kind: i32) {
        self.bstack.borrow_mut().new_reference(offset, kind);
    }

    pub(crate) fn bs_pop_reference(&self) {
        self.bstack.borrow_mut().pop_reference();
    }
}
