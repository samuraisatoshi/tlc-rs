use tla_msg::ec;
use tla_sema::graph::{Data, Nid};
use tla_value::error::{fail, VResult};

use crate::action::{item_kind, Action};
use crate::context::Context;
use crate::obj::Obj;
use crate::opcode::*;
use crate::state::State;
use crate::tool::next::NextActs;
use crate::tool::{NextStateFunctor, ToolInner};
use crate::values::LazyValue;

type Next<'a> = &'a mut dyn NextStateFunctor;

impl ToolInner {
    pub(super) fn process_unchanged(
        &self,
        action: &Action,
        expr: Nid,
        acts: &NextActs<'_>,
        c: &Context,
        s0: &State,
        s1: &mut State,
        nss: Next,
    ) -> VResult<()> {
        crate::callstack::guard()?;
        if !crate::callstack::recording_threads() {
            return self.process_unchanged_impl(action, expr, acts, c, s0, s1, nss);
        }
        let _frame = crate::callstack::enter(expr);
        let result = self.process_unchanged_impl(action, expr, acts, c, s0, s1, nss);
        if let Err(error) = &result {
            crate::callstack::note_error(error.class);
        }
        result
    }

    fn try_batch_unchanged_tuple(
        &self,
        action: &Action,
        args: &[Nid],
        acts: &NextActs<'_>,
        c: &Context,
        s0: &State,
        s1: &mut State,
        nss: Next,
    ) -> Option<VResult<()>> {
        if args.is_empty() || args.len() > 32 || crate::callstack::recording_threads() {
            return None;
        }
        let mut resolved = [(Nid::NULL, 0usize, Nid::NULL); 32];
        for (i, &elem) in args.iter().enumerate() {
            let (var, slot) = self.info(elem)?.appl_var_slot?;
            if c.may_bind(var) {
                return None;
            }
            s0.value_ref_at(slot as usize)?;
            resolved[i] = (var, slot as usize, elem);
        }
        let mut undo = [0usize; 32];
        let mut undo_len = 0usize;
        let mut undo_mask = 0u64;
        let pre_abort = s1.make_mut().with_slots_mut(|slots1, mask| {
            for &(var, loc, elem_nid) in &resolved[..args.len()] {
                let v0_opt = s0.value_ref_at(loc).expect("checked s0 slot");
                match &slots1[loc] {
                    None => {
                        let is_some = v0_opt.is_some();
                        slots1[loc] = v0_opt.cloned();
                        if is_some && loc < 64 {
                            let bit = 1u64 << loc;
                            *mask |= bit;
                            undo_mask |= bit;
                        }
                        undo[undo_len] = loc;
                        undo_len += 1;
                    }
                    Some(v1) => {
                        let Some(v0) = v0_opt else {
                            for &u in &undo[..undo_len] {
                                slots1[u] = None;
                            }
                            *mask &= !undo_mask;
                            panic!("NullPointerException: o valor da variável no estado de origem é nulo");
                        };
                        let eq = if v0.same_object(v1) {
                            true
                        } else {
                            match v0.equals(v1) {
                                Ok(flag) => flag,
                                Err(err) => {
                                    for &u in &undo[..undo_len] {
                                        slots1[u] = None;
                                    }
                                    *mask &= !undo_mask;
                                    return Some(Err(err));
                                }
                            }
                        };
                        if !eq {
                            tla_msg::sink::print_warning(
                                ec::TLC_UNCHANGED_VARIABLE_CHANGED,
                                &[self.sema.name(var).to_string(), self.node_text(elem_nid)],
                            );
                            for &u in &undo[..undo_len] {
                                slots1[u] = None;
                            }
                            *mask &= !undo_mask;
                            return Some(Ok(()));
                        }
                    }
                }
            }
            None
        });
        if let Some(early) = pre_abort {
            return Some(early);
        }
        let res = self.get_next_states_acts(action, acts, s0, s1, nss);
        if undo_len > 0 {
            s1.make_mut().with_slots_mut(|slots1, mask| {
                for &u in &undo[..undo_len] {
                    slots1[u] = None;
                }
                *mask &= !undo_mask;
            });
        }
        Some(res)
    }

    fn process_unchanged_impl(
        &self,
        action: &Action,
        expr: Nid,
        acts: &NextActs<'_>,
        c: &Context,
        s0: &State,
        s1: &mut State,
        nss: Next,
    ) -> VResult<()> {
        if let Some((var, slot)) = self.info(expr).and_then(|info| info.appl_var_slot) {
            if !c.may_bind(var) {
                let loc = slot as usize;
                if let Some(val0_opt) = s0.value_ref_at(loc) {
                    if let Some(Some(val1)) = s1.value_ref_at(loc) {
                        let Some(val0) = val0_opt else {
                            panic!("NullPointerException: o valor da variável no estado de origem é nulo");
                        };
                        let same = val0.same_object(val1) || val0.equals(val1)?;
                        if same {
                            self.get_next_states_acts(action, acts, s0, s1, nss)?;
                        } else {
                            tla_msg::sink::print_warning(
                                ec::TLC_UNCHANGED_VARIABLE_CHANGED,
                                &[self.sema.name(var).to_string(), self.node_text(expr)],
                            );
                        }
                    } else {
                        s1.make_mut().bind_opt_at(loc, val0_opt.cloned());
                        let res = self.get_next_states_acts(action, acts, s0, s1, nss);
                        s1.make_mut().unbind_at(loc);
                        res?;
                    }
                    return Ok(());
                }
            }
        }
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
                Some(loc) => s1.as_mut_arc().value_at_owned(loc),
                None => s1.as_mut_arc().lookup_owned(var_name),
            };
            match val1 {
                None => {
                    match slot {
                        Some(loc) => s1.make_mut().bind_opt_at(loc, val0),
                        None => s1.make_mut().bind_opt(var_name, val0),
                    }
                    let res = self.get_next_states_acts(action, acts, s0, s1, nss);
                    match slot {
                        Some(loc) => s1.make_mut().unbind_at(loc),
                        None => s1.make_mut().unbind(var_name),
                    }
                    res?;
                }
                Some(val1) => {
                    let Some(val0) = val0 else {
                        panic!(
                            "NullPointerException: o valor da variável no estado de origem é nulo"
                        );
                    };
                    if val0.same_object(&val1) || val0.equals(&val1)? {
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
        match &self.sema.node(expr).data {
            Data::Label(label) => {
                return self.process_unchanged(action, label.body, acts, c, s0, s1, nss);
            }
            Data::LetIn(let_in) => {
                let mut c1 = c.clone();
                for &op_def in &let_in.op_defs {
                    if self.sema.kind(op_def) == tla_sema::ast::USER_DEFINED_OP_KIND
                        && self.sema.arity(op_def) == 0
                    {
                        let body = self.sema.op_def(op_def).body;
                        let val = self.get_val(body, &c1, true);
                        c1.push(op_def, val);
                    }
                }
                return self.process_unchanged(action, let_in.body, acts, &c1, s0, s1, nss);
            }
            _ => {}
        }
        if matches!(self.sema.node(expr).data, Data::OpAppl(_)) {
            let appl = self.sema.op_appl(expr);
            let args = &appl.operands;
            let alen = args.len();
            let op_node = appl.operator;
            let opcode = self.op_code_of(op_node);
            if opcode == OPCODE_TUP {
                if alen != 0 {
                    if let Some(batch_res) =
                        self.try_batch_unchanged_tuple(action, args, acts, c, s0, s1, nss)
                    {
                        return batch_res;
                    }
                    let acts1 = if alen > 1 {
                        NextActs::Slice {
                            preds: &args[1..],
                            con: c,
                            kind: item_kind::UNCHANGED,
                            next: acts,
                        }
                    } else {
                        *acts
                    };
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
        let v1 = self.eval(expr, c, s1, None, eval_control::CLEAR)?;
        if v0.equals(&v1)? {
            return self.get_next_states_acts(action, acts, s0, s1, nss);
        }
        Ok(())
    }
}
