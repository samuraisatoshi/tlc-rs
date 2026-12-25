//! A impressão digital e o texto de um estado: as variáveis na ordem de declaração, o representante da órbita de simetria e a visão (`VIEW`).
//!
//! Derivado de `tlc2/tool/TLCStateMut.java (fingerPrint, toString)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::lock::lock;
use std::sync::Arc;

use tla_sema::graph::Nid;
use tla_value::error::VResult;
use tla_value::symmetry_fp::{
    compare_under_perms, fingerprint_slots_under_perm, prepare_fast_symmetry,
};
use tla_value::{MVPerm, Value};

use crate::context::Context;
use crate::opcode::eval_control;
use crate::state::{State, StateMut};
use crate::tool::ToolInner;
use crate::vars;

impl ToolInner {
    pub fn raw_state_fingerprint(&self, state: &Arc<StateMut>) -> VResult<u64> {
        state.with_values(|slots| tla_value::state_fingerprint_opt(&self.fp64, slots))
    }

    pub fn symmetry_perms(&self) -> Option<Vec<MVPerm>> {
        if let Some(frozen) = self.frozen() {
            return frozen.perms.clone();
        }
        lock(&self.spec).perms.clone()
    }

    pub fn state_fingerprint(&self, state: &Arc<StateMut>) -> VResult<u64> {
        if let Some(frozen) = self.frozen() {
            return self.state_fingerprint_with(
                state,
                frozen.perms.as_deref(),
                frozen.ordinal_sym.as_ref(),
                frozen.view,
            );
        }
        let (perms, ordinal_sym, view) = {
            let spec = lock(&self.spec);
            (spec.perms.clone(), spec.ordinal_sym.clone(), spec.view)
        };
        self.state_fingerprint_with(state, perms.as_deref(), ordinal_sym.as_ref(), view)
    }

    fn state_fingerprint_with(
        &self,
        state: &Arc<StateMut>,
        perms: Option<&[MVPerm]>,
        ordinal_sym: Option<&tla_value::OrdinalSymmetry>,
        view: Option<Nid>,
    ) -> VResult<u64> {
        if let Some(ord) = ordinal_sym {
            if !ord.is_trivial() {
                let canon = state.with_values(|slots| ord.canonicalize_slots(slots))?;
                return match view {
                    None => {
                        let mut fp = self.fp64.new_fp();
                        for value in &canon {
                            fp = value.fingerprint(&self.fp64, fp)?;
                        }
                        Ok(fp)
                    }
                    Some(view) => {
                        let target = Arc::new(StateMut::from_values(canon));
                        let empty = self.empty_state();
                        let val = crate::callstack::untracked(|| {
                            self.eval(
                                view,
                                &Context::empty(),
                                &State::Mut(target),
                                Some(&empty),
                                eval_control::CLEAR,
                            )
                        })?;
                        val.fingerprint(&self.fp64, self.fp64.new_fp())
                    }
                };
            }
        }
        if perms.is_none() && view.is_none() {
            return state.with_values(|slots| tla_value::state_fingerprint_opt(&self.fp64, slots));
        }
        if let Some(perms) = perms {
            if !perms.is_empty() && perms.iter().all(MVPerm::is_bijection) {
                if let Some(fp) = self.try_fast_symmetry_fp(state, perms, view)? {
                    return Ok(fp);
                }
            }
        }
        let (min_vals, min_is_original) =
            state.with_values(|slots| -> VResult<(Vec<Value>, bool)> {
                let size = slots.len();
                let mut min_vals: Vec<Value> = Vec::new();
                let mut min_is_original = true;
                if let Some(perms) = perms {
                    let mut vals: Vec<Value> = Vec::with_capacity(size);
                    'next_perm: for perm in perms {
                        vals.clear();
                        if vals.capacity() < size {
                            vals.reserve(size);
                        }
                        let mut cmp = 0;
                        for j in 0..size {
                            let orig_j = slots[j].as_ref().unwrap_or(&Value::Null);
                            let permuted_j = orig_j.permute_opt(perm)?;
                            if cmp == 0 {
                                let cand_ref = permuted_j.as_ref().unwrap_or(orig_j);
                                let min_ref = if min_is_original {
                                    orig_j
                                } else {
                                    &min_vals[j]
                                };
                                cmp = cand_ref.compare_to(min_ref)?;
                                if cmp > 0 {
                                    continue 'next_perm;
                                }
                            }
                            vals.push(permuted_j.unwrap_or_else(|| orig_j.clone()));
                        }
                        if cmp < 0 {
                            std::mem::swap(&mut min_vals, &mut vals);
                            min_is_original = false;
                        }
                    }
                }
                Ok((min_vals, min_is_original))
            })?;
        let mut fp = self.fp64.new_fp();
        match view {
            None => {
                if min_is_original {
                    state.with_values(|slots| -> VResult<()> {
                        for slot in slots {
                            fp = slot
                                .as_ref()
                                .unwrap_or(&Value::Null)
                                .fingerprint(&self.fp64, fp)?;
                        }
                        Ok(())
                    })?;
                } else {
                    for value in &min_vals {
                        fp = value.fingerprint(&self.fp64, fp)?;
                    }
                    state.with_values(|slots| -> VResult<()> {
                        for slot in slots {
                            slot.as_ref().unwrap_or(&Value::Null).deep_normalize()?;
                        }
                        Ok(())
                    })?;
                }
            }
            Some(view) => {
                state.with_values(|slots| -> VResult<()> {
                    for slot in slots {
                        slot.as_ref().unwrap_or(&Value::Null).deep_normalize()?;
                    }
                    Ok(())
                })?;
                let target = if min_is_original {
                    Arc::clone(state)
                } else {
                    Arc::new(StateMut::from_values(min_vals))
                };
                let empty = self.empty_state();
                // `mytool.eval(viewMap, Context.Empty, state)`: o estado avalia a visão com o
                // avaliador com que o programa começou, não com o que registra a pilha.
                let val = crate::callstack::untracked(|| {
                    self.eval(
                        view,
                        &Context::empty(),
                        &State::Mut(target),
                        Some(&empty),
                        eval_control::CLEAR,
                    )
                })?;
                fp = val.fingerprint(&self.fp64, fp)?;
            }
        }
        Ok(fp)
    }

    fn try_fast_symmetry_fp(
        &self,
        state: &Arc<StateMut>,
        perms: &[MVPerm],
        view: Option<Nid>,
    ) -> VResult<Option<u64>> {
        if crate::callstack::recording_threads() {
            return Ok(None);
        }
        let outcome = state.with_values(|slots| -> VResult<Option<(Option<usize>, u64)>> {
            if view.is_some() {
                for slot in slots {
                    let Some(value) = slot.as_ref() else {
                        return Ok(None);
                    };
                    if !prepare_fast_symmetry(value)? {
                        return Ok(None);
                    }
                }
            } else if slots.iter().any(Option::is_none) {
                return Ok(None);
            }
            let mut best_idx: Option<usize> = None;
            'next_perm: for (p_idx, perm) in perms.iter().enumerate() {
                if perm.is_identity() {
                    continue;
                }
                let best_perm = best_idx.map(|i| &perms[i]);
                for slot in slots {
                    let orig = slot.as_ref().expect("verified slot");
                    let cmp = compare_under_perms(orig, Some(perm), orig, best_perm)?;
                    if cmp > 0 {
                        continue 'next_perm;
                    }
                    if cmp < 0 {
                        best_idx = Some(p_idx);
                        break;
                    }
                }
            }
            if view.is_some() {
                return Ok(Some((best_idx, 0)));
            }
            let fp = match best_idx {
                None => tla_value::state_fingerprint_opt(&self.fp64, slots)?,
                Some(idx) => fingerprint_slots_under_perm(slots, &self.fp64, &perms[idx])?,
            };
            Ok(Some((best_idx, fp)))
        })?;
        let Some((best_idx, direct_fp)) = outcome else {
            return Ok(None);
        };
        let Some(view) = view else {
            return Ok(Some(direct_fp));
        };
        let target = match best_idx {
            None => Arc::clone(state),
            Some(idx) => {
                let win_perm = &perms[idx];
                let min_vals = state.with_values(|slots| -> VResult<Vec<Value>> {
                    let mut out = Vec::with_capacity(slots.len());
                    for slot in slots {
                        out.push(slot.as_ref().expect("verified slot").permute(win_perm)?);
                    }
                    Ok(out)
                })?;
                Arc::new(StateMut::from_values(min_vals))
            }
        };
        let empty = self.empty_state();
        let val = crate::callstack::untracked(|| {
            self.eval(
                view,
                &Context::empty(),
                &State::Mut(target),
                Some(&empty),
                eval_control::CLEAR,
            )
        })?;
        Ok(Some(val.fingerprint(&self.fp64, self.fp64.new_fp())?))
    }

    /// `TLCStateMut.toString()`: `/\ nome = valor` por variável (ou `nome = valor` se é uma só).
    pub fn state_text(&self, state: &Arc<StateMut>) -> VResult<String> {
        self.state_text_using(state, false)
    }

    /// O mesmo com `-view`: `TLCStateMut.toString()` devolve o valor do `VIEW`, sem quebra de linha.
    pub fn state_text_using(&self, state: &Arc<StateMut>, use_view: bool) -> VResult<String> {
        if use_view {
            if let Some(view) = self
                .frozen()
                .and_then(|frozen| frozen.view)
                .or_else(|| lock(&self.spec).view)
            {
                let empty = self.empty_state();
                let value = crate::callstack::untracked(|| {
                    self.eval(
                        view,
                        &Context::empty(),
                        &State::Mut(Arc::clone(state)),
                        Some(&empty),
                        eval_control::CLEAR,
                    )
                })?;
                return value.ppr();
            }
        } else if let Some(alias) = self
            .frozen()
            .and_then(|frozen| frozen.alias)
            .or_else(|| lock(&self.spec).alias)
        {
            let value = self.eval_state_expr(alias, state)?;
            return format_alias_value(&value);
        }
        let names = vars::var_names();
        let mut out = String::new();
        let shown = |value: Option<&Value>| -> VResult<String> {
            match value {
                None => Ok("null".to_string()),
                Some(value) => value.ppr(),
            }
        };
        if names.len() == 1 {
            let key = names[0];
            out.push_str(&tok_text(key));
            out.push_str(" = ");
            out.push_str(&shown(state.lookup(key))?);
            out.push('\n');
        } else {
            for key in names {
                out.push_str("/\\ ");
                out.push_str(&tok_text(key));
                out.push_str(" = ");
                out.push_str(&shown(state.lookup(key))?);
                out.push('\n');
            }
        }
        Ok(out)
    }

    /// `TLCStateMut.toString(lastState)` com `-difftrace`: só as variáveis cujo valor mudou.
    pub fn state_text_diff(
        &self,
        state: &Arc<StateMut>,
        last: &Arc<StateMut>,
        use_view: bool,
    ) -> VResult<String> {
        if use_view {
            return self.state_text_using(state, true);
        }
        if let Some(alias) = self
            .frozen()
            .and_then(|frozen| frozen.alias)
            .or_else(|| lock(&self.spec).alias)
        {
            let cur = self.eval_state_expr(alias, state)?;
            let prev = self.eval_state_expr(alias, last)?;
            if let (Value::Record(cur_rcd), Value::Record(prev_rcd)) = (&cur, &prev) {
                return format_alias_record_diff(cur_rcd, prev_rcd);
            }
            return format_alias_value(&cur);
        }
        let names = vars::var_names();
        let one = names.len() == 1;
        let mut out = String::new();
        for key in names {
            let value = state.lookup(key);
            let old = last.lookup(key);
            let changed = match (&value, &old) {
                (None, None) => false,
                (Some(a), Some(b)) => !a.equals(b)?,
                _ => true,
            };
            if changed {
                out.push_str(if one { "" } else { "/\\ " });
                out.push_str(&tok_text(key));
                out.push_str(" = ");
                out.push_str(&match value {
                    Some(value) => value.ppr()?,
                    None => "null".to_string(),
                });
                out.push('\n');
            }
        }
        Ok(out)
    }
}

fn tok_text(tok: tla_intern::Tok) -> String {
    tla_intern::text_of(tok)
        .map(|text| text.to_string())
        .unwrap_or_default()
}

impl ToolInner {
    fn eval_state_expr(&self, expr: Nid, state: &Arc<StateMut>) -> VResult<Value> {
        let empty = self.empty_state();
        crate::callstack::untracked(|| {
            self.eval(
                expr,
                &Context::empty(),
                &State::Mut(Arc::clone(state)),
                Some(&empty),
                eval_control::CLEAR,
            )
        })
    }
}

fn format_alias_value(value: &Value) -> VResult<String> {
    let Value::Record(rcd) = value else {
        return value.ppr();
    };
    let names = rcd.names_vec();
    let values = tla_value::spin::lock(&rcd.values).clone();
    let mut out = String::new();
    let one = names.len() == 1;
    for (name, val) in names.iter().zip(values.iter()) {
        out.push_str(if one { "" } else { "/\\ " });
        out.push_str(&tok_text(*name));
        out.push_str(" = ");
        out.push_str(&val.ppr()?);
        out.push('\n');
    }
    Ok(out)
}

fn format_alias_record_diff(
    cur: &tla_value::record::Record,
    prev: &tla_value::record::Record,
) -> VResult<String> {
    let names = cur.names_vec();
    let values = tla_value::spin::lock(&cur.values).clone();
    let prev_names = prev.names_vec();
    let prev_values = tla_value::spin::lock(&prev.values).clone();
    let mut out = String::new();
    let one = names.len() == 1;
    for (name, val) in names.iter().zip(values.iter()) {
        let changed = match prev_names.iter().position(|n| n == name) {
            Some(idx) => !val.equals(&prev_values[idx])?,
            None => true,
        };
        if changed {
            out.push_str(if one { "" } else { "/\\ " });
            out.push_str(&tok_text(*name));
            out.push_str(" = ");
            out.push_str(&val.ppr()?);
            out.push('\n');
        }
    }
    Ok(out)
}
