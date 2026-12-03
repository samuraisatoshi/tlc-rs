//! A geração dos sucessores (`getNextStates`): percorre a ação ligando as variáveis com linha, na ordem em que as igualdades e pertinências as definem, e entrega cada estado completo; o `UNCHANGED` copia os valores do estado de origem.
//!
//! Derivado de `tlc2/tool/impl/Tool.java (getNextStates, getNextStatesAppl, processUnchanged)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::lock::lock;
use std::sync::Arc;

use tla_msg::ec;
use tla_sema::ast::*;
use tla_sema::graph::{Data, Nid};
use tla_value::error::{fail, fail_params, VResult};
use tla_value::Value;

use crate::action::{item_kind, Action, ActionItemList};
use crate::context::Context;
use crate::obj::Obj;
use crate::opcode::*;
use crate::state::{State, StateMut};
use crate::tool::{NextStateFunctor, ToolInner};
use crate::values::LazyValue;

type Next<'a> = &'a mut dyn NextStateFunctor;

impl ToolInner {
    /// `getNextStates(functor, state)`: os sucessores de `state` por cada ação do `Next`.
    pub fn get_next_states(&self, functor: Next, state: &State) -> VResult<()> {
        // Depois de `freeze` as ações ficam na tabela congelada e a expansão não toma a trava nem
        // clona o vetor a cada estado (CD-TLARS-091).
        if let Some(frozen) = self.frozen() {
            return self.get_next_states_all(&frozen.actions, functor, state);
        }
        let actions = lock(&self.spec).actions.clone();
        self.get_next_states_all(&actions, functor, state)
    }

    fn get_next_states_all(&self, actions: &[Action], functor: Next, state: &State) -> VResult<()> {
        struct Counting<'a> {
            inner: &'a mut dyn NextStateFunctor,
            n: u64,
        }
        impl NextStateFunctor for Counting<'_> {
            fn add_next(
                &mut self,
                current: &State,
                action: &Action,
                successor: Arc<StateMut>,
            ) -> VResult<()> {
                self.n += 1;
                self.inner.add_next(current, action, successor)
            }
        }
        for action in actions {
            let entered = crate::coverage::enter(action.pred);
            crate::coverage::descend(action.pred);
            let mut s1 = Arc::new(StateMut::empty());
            let con = self.action_context(action, false);
            let mut counter = Counting {
                inner: functor,
                n: 0,
            };
            let _frames = crate::callstack::enter_substs(&action.substs);
            let result = self.get_next_states_node(
                action,
                action.pred,
                &ActionItemList::empty(),
                &con,
                state,
                &mut s1,
                &mut counter,
            );
            // `Tool.getNextStates:846` e `Worker.addElement:332`: uma por sucessor produzido.
            crate::coverage::next_invocations(counter.n);
            crate::coverage::exit(entered);
            result?;
        }
        Ok(())
    }

    /// `getNextStates(action, state)`: todos os sucessores de `state` por essa ação, num vetor,
    /// na ordem em que são gerados. É o que o jar usa para refazer um estado do traço e para
    /// reexecutar uma expansão com a pilha de chamadas.
    pub fn get_next_states_of_action(
        &self,
        action: &Action,
        state: &State,
    ) -> VResult<Vec<Arc<StateMut>>> {
        struct Collect(Vec<Arc<StateMut>>);
        impl NextStateFunctor for Collect {
            fn add_next(
                &mut self,
                _current: &State,
                _action: &Action,
                successor: Arc<StateMut>,
            ) -> VResult<()> {
                self.0.push(successor);
                Ok(())
            }
        }
        let entered = crate::coverage::enter(action.pred);
        crate::coverage::descend(action.pred);
        let mut collected = Collect(Vec::new());
        let mut s1 = Arc::new(StateMut::empty());
        let con = self.action_context(action, false);
        let _frames = crate::callstack::enter_substs(&action.substs);
        let result = self.get_next_states_node(
            action,
            action.pred,
            &ActionItemList::empty(),
            &con,
            state,
            &mut s1,
            &mut collected,
        );
        // `Tool.getNextStates(action, state)` (`Tool.java:763`): a raiz conta os sucessores.
        crate::coverage::root_invocations(collected.0.len() as u64);
        crate::coverage::exit(entered);
        result?;
        Ok(collected.0)
    }

    /// `getNextStates(action, pred, acts, c, s0, s1, nss)`.
    pub(super) fn get_next_states_node(
        &self,
        action: &Action,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        crate::callstack::guard()?;
        let _frame = crate::callstack::enter(pred);
        let result = self.get_next_states_node_impl(action, pred, acts, c, s0, s1, nss);
        if let Err(error) = &result {
            crate::callstack::note_error(error.class);
        }
        result
    }

    fn get_next_states_node_impl(
        &self,
        action: &Action,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        match self.sema.kind(pred) {
            OP_APPL_KIND => self.get_next_states_appl(action, pred, acts, c, s0, s1, nss),
            LET_IN_KIND => {
                let body = self.sema.let_in_body(pred);
                self.get_next_states_node(action, body, acts, c, s0, s1, nss)
            }
            SUBST_IN_KIND | AP_SUBST_IN_KIND => {
                self.get_next_states_subst(action, pred, acts, c, s0, s1, nss)
            }
            LABEL_KIND => {
                let body = self.sema.label_body(pred);
                self.get_next_states_node(action, body, acts, c, s0, s1, nss)
            }
            _ => self.next_not_boolean_relation(pred),
        }
    }

    /// `SubstInNode`: as substituições do `INSTANCE` ligam os parâmetros antes do corpo. Fora da
    /// função do nó para não inchar o quadro dela, que cada nível da fórmula paga.
    #[inline(never)]
    fn get_next_states_subst(
        &self,
        action: &Action,
        pred: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        let (substs, body) = match &self.sema.node(pred).data {
            Data::SubstIn(subst) | Data::ApSubstIn(subst) => (&subst.substs, subst.body),
            _ => unreachable!("SubstInNode"),
        };
        let mut c1 = c.clone();
        for sub in substs {
            c1 = c1.cons(sub.op, self.get_val(sub.expr, c, false));
        }
        self.get_next_states_node(action, body, acts, &c1, s0, s1, nss)
    }

    /// O nó não é uma fórmula booleana.
    #[cold]
    #[inline(never)]
    fn next_not_boolean_relation(&self, pred: Nid) -> VResult<()> {
        fail(format!(
            "The next state relation is not a boolean expression.\n{}",
            self.node_text(pred)
        ))
    }

    /// `getNextStates(action, acts, s0, s1, nss)` (`getNextStates0`): o que falta fazer depois de
    /// uma ligação. Um sucessor completo vai a `nss`; a travessia segue no mesmo estado e a
    /// fotografia que o sucessor guardou diverge na primeira escrita (`Arc::make_mut`), como a
    /// cópia do original.
    pub(super) fn get_next_states_acts(
        &self,
        action: &Action,
        acts: &ActionItemList,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        if acts.is_empty() {
            // O sucessor fica com a fotografia; a próxima escrita da travessia copia-a
            // (`Arc::make_mut`), que é a cópia que o original faz ao entregar o estado.
            nss.add_next(s0, action, Arc::clone(s1))?;
            return Ok(());
        }
        if s1.all_assigned() {
            return self.get_next_states_all_assigned(action, acts, s0, s1, nss);
        }
        let kind = acts.car_kind();
        let pred = acts.car_pred();
        let c = acts.car_context_ref();
        let acts1 = acts.cdr_ref();
        if kind > 0 || kind == item_kind::PRED {
            return self.get_next_states_node(action, pred, acts1, c, s0, s1, nss);
        }
        if kind == item_kind::UNCHANGED {
            return self.process_unchanged(action, pred, acts1, c, s0, s1, nss);
        }
        self.get_next_states_changed(action, pred, acts1, c, s0, s1, nss)
    }

    /// O item `<<A>>_v` da lista: o passo só vale se `v` mudou. Raro, e fora de
    /// `get_next_states_acts` para o quadro dessa função, que a travessia da lista paga a cada
    /// conjunto, não carregar as duas avaliações.
    #[inline(never)]
    fn get_next_states_changed(
        &self,
        action: &Action,
        pred: Nid,
        acts1: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        let v1 = self.eval(pred, c, s0, Some(&self.empty_state()), eval_control::CLEAR)?;
        let v2 = self.eval(
            pred,
            c,
            &State::Mut(Arc::clone(s1)),
            Some(&self.empty_state()),
            eval_control::CLEAR,
        )?;
        if !v1.equals(&v2)? {
            return self.get_next_states_acts(action, acts1, s0, s1, nss);
        }
        Ok(())
    }

    /// A guarda que não é booleana, depois que todas as variáveis foram ligadas.
    #[cold]
    #[inline(never)]
    pub(super) fn next_not_boolean_guard<T>(&self, pred: Nid, bval: &Value) -> VResult<T> {
        fail_params(
            ec::TLC_EXPECTED_EXPRESSION_IN_COMPUTING,
            &[
                "next states".to_string(),
                "boolean".to_string(),
                bval.text()?,
                self.node_text(pred),
            ],
        )
    }

    fn get_next_states_all_assigned(
        &self,
        action: &Action,
        acts: &ActionItemList,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        let mut rest = acts;
        while !rest.is_empty() {
            let kind = rest.car_kind();
            let pred = rest.car_pred();
            let c = rest.car_context_ref();
            if kind > 0 || kind == item_kind::PRED {
                let bval = self.eval(
                    pred,
                    c,
                    s0,
                    Some(&State::Mut(Arc::clone(s1))),
                    eval_control::CLEAR,
                )?;
                let Value::Bool(flag) = bval else {
                    return self.next_not_boolean_guard(pred, &bval);
                };
                if !flag {
                    return Ok(());
                }
            } else if kind == item_kind::UNCHANGED {
                return self.process_unchanged(action, pred, rest.cdr_ref(), c, s0, s1, nss);
            } else {
                let v1 = self.eval(pred, c, s0, Some(&self.empty_state()), eval_control::CLEAR)?;
                let v2 = self.eval(
                    pred,
                    c,
                    &State::Mut(Arc::clone(s1)),
                    Some(&self.empty_state()),
                    eval_control::CLEAR,
                )?;
                if v1.equals(&v2)? {
                    return Ok(());
                }
            }
            rest = rest.cdr_ref();
        }
        nss.add_next(s0, action, Arc::clone(s1))?;
        Ok(())
    }

    /// `(BoolValue) bval`: um valor que não é booleano é `ClassCastException`.
    pub(super) fn bool_cast(value: &Value) -> bool {
        match value {
            Value::Bool(flag) => *flag,
            _ => panic!("ClassCastException: o valor não é um booleano"),
        }
    }

    /// `processUnchanged(action, expr, acts, c, s0, s1, nss)`.
    pub(super) fn process_unchanged(
        &self,
        action: &Action,
        expr: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        crate::callstack::guard()?;
        let _frame = crate::callstack::enter(expr);
        let result = self.process_unchanged_impl(action, expr, acts, c, s0, s1, nss);
        if let Err(error) = &result {
            crate::callstack::note_error(error.class);
        }
        result
    }

    fn process_unchanged_impl(
        &self,
        action: &Action,
        expr: Nid,
        acts: &ActionItemList,
        c: &Context,
        s0: &State,
        s1: &mut Arc<StateMut>,
        nss: Next,
    ) -> VResult<()> {
        if let Some(var) = self.get_var(expr, c, false) {
            let slot = self
                .info(var)
                .and_then(|info| info.var_slot)
                .map(|slot| slot as usize);
            let val0_at = slot.and_then(|loc| s0.value_at(loc));
            let slot = if val0_at.is_some() { slot } else { None };
            let var_name = self.name_tok(var);
            let val0 = match val0_at {
                Some(value) => value,
                None => s0.lookup(var_name),
            };
            let val1 = match slot {
                Some(loc) => s1.value_at_owned(loc),
                None => s1.lookup_owned(var_name),
            };
            match val1 {
                None => {
                    match slot {
                        Some(loc) => Arc::make_mut(s1).bind_opt_at(loc, val0),
                        None => Arc::make_mut(s1).bind_opt(var_name, val0),
                    }
                    self.get_next_states_acts(action, acts, s0, s1, nss)?;
                    match slot {
                        Some(loc) => Arc::make_mut(s1).unbind_at(loc),
                        None => Arc::make_mut(s1).unbind(var_name),
                    }
                }
                Some(val1) => {
                    let Some(val0) = val0 else {
                        panic!(
                            "NullPointerException: o valor da variável no estado de origem é nulo"
                        );
                    };
                    if val0.equals(&val1)? {
                        self.get_next_states_acts(action, acts, s0, s1, nss)?;
                    } else {
                        tla_msg::sink::print_warning(
                            ec::TLC_UNCHANGED_VARIABLE_CHANGED,
                            &[self.sema.name(var).to_string(), self.node_text(expr)],
                        );
                    }
                }
            }
            return Ok(());
        }
        if matches!(self.sema.node(expr).data, Data::OpAppl(_)) {
            let appl = self.sema.op_appl(expr);
            let args = &appl.operands;
            let alen = args.len();
            let op_node = appl.operator;
            let opcode = self.op_code_of(op_node);
            if opcode == OPCODE_TUP {
                if alen != 0 {
                    let mut acts1 = acts.clone();
                    for i in (1..alen).rev() {
                        acts1 = acts1.cons(args[i], c.clone(), item_kind::UNCHANGED);
                    }
                    return self.process_unchanged(action, args[0], &acts1, c, s0, s1, nss);
                }
                return self.get_next_states_acts(action, acts, s0, s1, nss);
            }
            if opcode == 0 && alen == 0 {
                let val = self.lookup(op_node, c, false);
                match &val {
                    Obj::Node(node) if self.is_op_def(*node) => {
                        let body = self.op_body(*node);
                        return self.process_unchanged(action, body, acts, c, s0, s1, nss);
                    }
                    Obj::Value(value) => {
                        if let Some(lazy) = LazyValue::of(value) {
                            return self.process_unchanged(
                                action, lazy.expr, acts, &lazy.con, s0, s1, nss,
                            );
                        }
                    }
                    Obj::Node(_) => {}
                }
                return fail(format!(
                    "In computing next states, TLC found the identifier\n{} undefined in an UNCHANGED expression at\n{}",
                    self.sema.name(op_node),
                    self.node_text(expr)
                ));
            }
        }
        let empty = self.empty_state();
        let v0 = self.eval(expr, c, s0, Some(&empty), eval_control::CLEAR)?;
        let v1 = self.eval(
            expr,
            c,
            &State::Mut(Arc::clone(s1)),
            None,
            eval_control::CLEAR,
        )?;
        if v0.equals(&v1)? {
            return self.get_next_states_acts(action, acts, s0, s1, nss);
        }
        Ok(())
    }
}
