//! A pilha de operadores: o algoritmo que arruma uma sequência plana de operandos e operadores
//! em expressões aninhadas, e os erros de precedência. É uma pilha de pilhas (uma por expressão
//! em andamento).
//!
//! Derivado de `tla2sany/parser/OperatorStack.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b).
//! Licença MIT do original: veja NOTICE.

use std::sync::Arc;

use super::fail::{Fail, PResult};
use super::generated::kinds::{
    N_FcnAppl, N_InfixExpr, N_PostfixExpr, N_PrefixExpr, N_RecordComponent, N_Times,
};
use super::handles::{op_same, Op, N};
use super::operators::Operator;
use super::state::{Parser, Sel};

fn conflict(message: String) -> Fail {
    Fail::parse_message(message)
}

impl Parser {
    fn top_stack_len(&self) -> usize {
        self.op_stack
            .borrow()
            .last()
            .expect("NullPointerException: pilha de operadores vazia")
            .len()
    }

    fn sel_at(&self, index: usize) -> Sel {
        self.op_stack.borrow().last().expect("NullPointerException")[index].clone()
    }

    fn with_top<T>(&self, change: impl FnOnce(&mut Vec<Sel>) -> T) -> T {
        change(
            self.op_stack
                .borrow_mut()
                .last_mut()
                .expect("NullPointerException"),
        )
    }

    fn operator_of(sel: &Sel) -> Arc<Operator> {
        sel.op
            .clone()
            .expect("NullPointerException: elemento sem operador")
    }

    fn locate(&self, sel: &Sel) -> String {
        self.n_location_string(sel.node)
    }

    pub(crate) fn os_new_stack(&self) {
        self.op_stack.borrow_mut().push(Vec::new());
    }

    pub(crate) fn os_pop_stack(&self) {
        self.op_stack.borrow_mut().pop();
    }

    pub(crate) fn os_size(&self) -> i32 {
        self.top_stack_len() as i32
    }

    pub(crate) fn os_is_well_reduced(&self) -> bool {
        self.top_stack_len() == 2
    }

    pub(crate) fn os_push_on_stack(&self, node: N, op: Op) {
        self.with_top(|top| top.push(Sel { op, node }));
    }

    pub(crate) fn os_pop_current_top(&self) {
        self.with_top(|top| top.pop());
    }

    /// `topOfStack().getNode()`.
    pub(crate) fn os_top_node(&self) -> N {
        self.os_top_of_stack()
            .expect("NullPointerException: pilha vazia")
            .node
    }

    pub(crate) fn os_top_of_stack(&self) -> Option<Sel> {
        self.op_stack
            .borrow()
            .last()
            .and_then(|top| top.last().cloned())
    }

    /// `preInEmptyTop()`: a pilha está vazia ou o topo é um operador prefixo ou infixo.
    pub(crate) fn os_pre_in_empty_top(&self) -> bool {
        match self.os_top_of_stack() {
            None => true,
            Some(sel) => match &sel.op {
                Some(op) => op.is_prefix() || op.is_infix(),
                None => false,
            },
        }
    }

    fn reduce_infix(&self, op: &Arc<Operator>) {
        let n = self.top_stack_len() - 1;
        if n < 3 {
            return;
        }
        let op_node = self.sel_at(n - 2).node;
        let left = self.sel_at(n - 3).node;
        let right = self.sel_at(n - 1).node;
        let node = if op.is_nfix() && self.n_is_kind(left, N_Times) {
            let mut children = self.n_heirs(left).items().to_vec();
            children.push(op_node);
            children.push(right);
            self.stn_kind_arr_nofn(N_Times, super::handles::Arr::from_vec(children))
        } else if op.is_nfix() {
            self.stn_kind_n_n_n(N_Times, left, op_node, right)
        } else {
            self.stn_kind_n_n_n(N_InfixExpr, left, op_node, right)
        };
        self.with_top(|top| {
            top.remove(n - 1);
            top.remove(n - 2);
            top[n - 3] = Sel { op: None, node };
        });
    }

    fn reduce_prefix(&self) {
        let n = self.top_stack_len() - 1;
        if n < 2 {
            return;
        }
        let node = self.stn_kind_n_n(
            N_PrefixExpr,
            self.sel_at(n - 2).node,
            self.sel_at(n - 1).node,
        );
        self.with_top(|top| {
            top.remove(n - 1);
            top[n - 2] = Sel { op: None, node };
        });
    }

    fn reduce_postfix(&self) {
        let n = self.top_stack_len() - 1;
        if n < 2 {
            return;
        }
        let op = self.sel_at(n - 1).op;
        let op_node = self.sel_at(n - 1).node;
        let node = if !op_same(&op, &self.fcn_op) {
            self.stn_kind_n_n(N_PostfixExpr, self.sel_at(n - 2).node, op_node)
        } else {
            let expression = self.sel_at(n - 2).node;
            let file = self.nodes.borrow()[expression.index()].file_name.clone();
            self.stn_kind_n_arr(file, N_FcnAppl, expression, self.n_heirs(op_node))
        };
        self.with_top(|top| {
            top.remove(n - 1);
            top[n - 2] = Sel { op: None, node };
        });
    }

    /// `reduceStack()`: reduz o topo da pilha enquanto as precedências o permitirem.
    pub(crate) fn os_reduce_stack(&self) -> PResult<()> {
        loop {
            let n = self.top_stack_len() - 1;
            let tm0 = self.sel_at(n);
            if tm0.op.is_none() {
                break;
            }
            let o_r = Self::operator_of(&tm0);
            let loc0 = || self.locate(&tm0);
            if o_r.is_postfix() {
                if n == 0 {
                    return Err(conflict(format!(
                        "\n  Encountered postfix op {} in block {} on empty stack",
                        o_r.identifier(),
                        loc0()
                    )));
                }
                let tm1 = self.sel_at(n - 1);
                if tm1.op.is_some() {
                    let o_l = Self::operator_of(&tm1);
                    if o_l.is_infix() || o_l.is_prefix() {
                        return Err(conflict(format!(
                            "\n  Encountered postfix op {} in block {} following prefix or infix op {}.",
                            o_r.identifier(),
                            loc0(),
                            o_l.identifier()
                        )));
                    }
                    self.reduce_postfix();
                } else if n > 1 {
                    let tm2 = self.sel_at(n - 2);
                    if tm2.op.is_some() {
                        let o_l = Self::operator_of(&tm2);
                        if Operator::succ(&o_l, &o_r) {
                            if o_l.is_infix() {
                                self.reduce_infix(&o_l);
                            } else {
                                self.reduce_prefix();
                            }
                        } else if !Operator::prec(&o_l, &o_r) {
                            return Err(conflict(format!(
                                "Precedence conflict between ops {} in block {} and {}.",
                                o_l.identifier(),
                                loc0(),
                                o_r.identifier()
                            )));
                        } else {
                            break;
                        }
                    } else {
                        return Err(conflict(format!(
                            "Expression at location {} and expression at location {} follow each other without any intervening operator.",
                            self.locate(&tm2),
                            self.locate(&tm1)
                        )));
                    }
                } else {
                    break;
                }
            } else if o_r.is_prefix() {
                if n == 0 {
                    break;
                }
                let tm1 = self.sel_at(n - 1);
                if tm1.op.is_some() {
                    let o_l = Self::operator_of(&tm1);
                    if o_l.is_postfix() {
                        return Err(conflict(format!(
                            "\n  Encountered prefix op {} in block {} following postfix op {}.",
                            o_r.identifier(),
                            loc0(),
                            o_l.identifier()
                        )));
                    }
                    break;
                }
                return Err(conflict(format!(
                    "\n  Encountered prefix op {} in block {} following an expression.",
                    o_r.identifier(),
                    loc0()
                )));
            } else if self.reduce_infix_case(n, &o_r, &loc0)? {
                break;
            }
            if n == self.top_stack_len() - 1 {
                break;
            }
        }
        Ok(())
    }

    /// O ramo `oR.isInfix()` de `reduceStack`; `true` quando o laço deve parar.
    fn reduce_infix_case(
        &self,
        n: usize,
        o_r: &Arc<Operator>,
        loc0: &dyn Fn() -> String,
    ) -> PResult<bool> {
        if n == 0 {
            return match self.operators.mixfix(o_r) {
                None => Err(conflict(format!(
                    "\n  Encountered infix op {} in block {} on empty stack.",
                    o_r.identifier(),
                    loc0()
                ))),
                Some(_) => Ok(true),
            };
        }
        let tm1 = self.sel_at(n - 1);
        if tm1.op.is_some() {
            let o_l = Self::operator_of(&tm1);
            if o_l.is_infix() || o_l.is_prefix() {
                match self.operators.mixfix(o_r) {
                    None => {
                        let void = self.operators.void();
                        return Err(conflict(if Arc::ptr_eq(o_r, &void) {
                            format!(
                                "\n  Missing expression in block {} following prefix or infix op {}.",
                                self.locate(&tm1),
                                o_l.identifier()
                            )
                        } else {
                            format!(
                                "\n  Encountered infix op {} in block {} following prefix or infix op {}.",
                                o_r.identifier(),
                                self.locate(&tm1),
                                o_l.identifier()
                            )
                        }));
                    }
                    Some(mix_r) => {
                        if Operator::succ(&o_l, &mix_r)
                            || (Arc::ptr_eq(&o_l, &mix_r) && o_l.assoc_left())
                        {
                            return Err(conflict(format!(
                                "\n  Precedence conflict between ops {} in block {} and {}.",
                                o_l.identifier(),
                                self.locate(&tm1),
                                mix_r.identifier()
                            )));
                        }
                    }
                }
                return Ok(false);
            }
            self.reduce_postfix();
            return Ok(false);
        }
        if n <= 1 {
            return Ok(true);
        }
        let tm2 = self.sel_at(n - 2);
        if tm2.op.is_none() {
            return Err(conflict(format!(
                "Expression at location {} and expression at location {} follow each other without any intervening operator.",
                self.locate(&tm2),
                self.locate(&tm1)
            )));
        }
        let mut o_l = Self::operator_of(&tm2);
        if let Some(mix_l) = self.operators.mixfix(&o_l) {
            if n == 2 || self.sel_at(n - 3).op.is_some() {
                o_l = mix_l;
            }
        }
        if Operator::succ(&o_l, o_r) || (Arc::ptr_eq(&o_l, o_r) && o_l.assoc_left()) {
            if o_l.is_infix() {
                self.reduce_infix(&o_l);
            } else if o_l.is_prefix() {
                self.reduce_prefix();
            } else {
                return Err(self.illegal_combination(&tm2, &tm1, &o_l, o_r));
            }
            Ok(false)
        } else if !(Operator::prec(&o_l, o_r) || (Arc::ptr_eq(&o_l, o_r) && o_l.assoc_right())) {
            Err(conflict(format!(
                "\n  Precedence conflict between ops {} in block {} and {}.",
                o_l.identifier(),
                self.locate(&tm2),
                o_r.identifier()
            )))
        } else {
            Ok(true)
        }
    }

    fn illegal_combination(
        &self,
        tm2: &Sel,
        tm1: &Sel,
        o_l: &Arc<Operator>,
        o_r: &Arc<Operator>,
    ) -> Fail {
        let begin = |sel: &Sel| self.n_location(sel.node, 0);
        let void = self.operators.void();
        conflict(if begin(tm2) < begin(tm1) && o_r.identifier() == "=" {
            format!(
                "\n  *** Hint *** You may have mistyped ==\n  Illegal combination of operators {} in block {} and {}.",
                o_l.identifier(),
                self.locate(tm2),
                o_r.identifier()
            )
        } else if Arc::ptr_eq(o_r, &void) {
            format!(
                "\n Error following expression at  {}, missing operator or separator.",
                self.locate(tm2)
            )
        } else {
            format!(
                "\n  Illegal combination of operators {} in block {} and {}.",
                o_l.identifier(),
                self.locate(tm2),
                o_r.identifier()
            )
        })
    }

    /// `finalReduce()`: empurra o operador vazio e reduz tudo; devolve a expressão, ou `NULL` (e
    /// registra um erro) se sobrou algo incompleto.
    pub(crate) fn os_final_reduce(&self) -> PResult<N> {
        self.os_push_on_stack(N::NULL, Some(self.operators.void()));
        self.os_reduce_stack()?;
        if self.os_is_well_reduced() {
            return Ok(self.sel_at(0).node);
        }
        let mut message = String::from("Couldn't properly parse expression");
        let mut n = 0;
        loop {
            message.push_str("-- incomplete expression at ");
            message.push_str(&self.locate(&self.sel_at(n)));
            message.push_str(".\n");
            n += 1;
            if n >= self.top_stack_len() - 1 {
                break;
            }
        }
        self.push_parse_error(message, Some("-- --".to_string()));
        Ok(N::NULL)
    }

    /// `reduceRecord(middle, right)`: aplica `.campo` ao topo da pilha.
    pub(crate) fn os_reduce_record(&self, middle: N, right: N) -> PResult<()> {
        let mut index = self.top_stack_len() as i64 - 1;
        if index < 0 {
            return Err(conflict(format!(
                "\n    ``.'' has no left hand side at {}.",
                self.n_location_string(middle)
            )));
        }
        let top = self.sel_at(index as usize);
        if let Some(op) = &top.op {
            let below = self
                .sel_at(usize::try_from(index - 1).expect("ArrayIndexOutOfBoundsException: -1"));
            if op.is_postfix() && below.op.is_none() {
                self.with_top(|stack| {
                    stack.push(Sel {
                        op: None,
                        node: N::NULL,
                    })
                });
                self.reduce_postfix();
                index = self.top_stack_len() as i64 - 1;
                self.with_top(|stack| stack.pop());
                index -= 1;
            } else {
                return Err(conflict(format!(
                    "\n    ``.'' follows operator {}.",
                    self.locate(&top)
                )));
            }
        }
        let left = self.sel_at(index as usize).node;
        let record = self.stn_kind_n_n_n(N_RecordComponent, left, middle, right);
        self.with_top(|stack| {
            stack[index as usize] = Sel {
                op: None,
                node: record,
            }
        });
        Ok(())
    }
}
