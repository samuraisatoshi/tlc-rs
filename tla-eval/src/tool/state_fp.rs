//! A impressão digital e o texto de um estado: as variáveis na ordem de declaração, o representante da órbita de simetria e a visão (`VIEW`).
//!
//! Derivado de `tlc2/tool/TLCStateMut.java (fingerPrint, toString)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::lock::lock;
use std::sync::Arc;

use tla_sema::graph::Nid;
use tla_value::error::VResult;
use tla_value::{MVPerm, Value};

use crate::context::Context;
use crate::opcode::eval_control;
use crate::state::{State, StateMut};
use crate::tool::ToolInner;
use crate::vars;

impl ToolInner {
    /// `TLCStateMut.fingerPrint()`: com simetria o estado vale o menor, na ordem dos valores, entre
    /// ele e suas imagens pelas permutações; com visão se imprime o valor da visão.
    pub fn state_fingerprint(&self, state: &Arc<StateMut>) -> VResult<u64> {
        if let Some(frozen) = self.frozen() {
            return self.state_fingerprint_with(state, frozen.perms.as_deref(), frozen.view);
        }
        let (perms, view) = {
            let spec = lock(&self.spec);
            (spec.perms.clone(), spec.view)
        };
        self.state_fingerprint_with(state, perms.as_deref(), view)
    }

    fn state_fingerprint_with(
        &self,
        state: &Arc<StateMut>,
        perms: Option<&[MVPerm]>,
        view: Option<Nid>,
    ) -> VResult<u64> {
        // Sem simetria e sem `VIEW` — o caso comum — a impressão digital é a dos valores na ordem
        // das variáveis; montar o `Vec<Value>` intermediário só custava alocação e cópias.
        if perms.is_none() && view.is_none() {
            let fp = state.with_values(|slots| -> VResult<u64> {
                let mut fp = self.fp64.new_fp();
                for slot in slots {
                    fp = match slot {
                        Some(value) => value.fingerprint(&self.fp64, fp)?,
                        None => Value::Null.fingerprint(&self.fp64, fp)?,
                    };
                }
                Ok(fp)
            })?;
            return Ok(fp);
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
