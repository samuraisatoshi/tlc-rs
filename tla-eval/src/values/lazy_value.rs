use std::any::Any;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use tla_sema::graph::Nid;
use tla_value::error::{fail, VResult};
use tla_value::kind;
use tla_value::{ExtKind, ExtValue, Fp64, MVPerm, Value, ValueExcept};

use crate::context::Context;
use crate::opcode::eval_control;
use crate::state::State;
use crate::tool::Tool;

#[derive(Debug, Clone)]
struct LazyCache {
    val: Value,
    s0: Option<State>,
    s1: Option<State>,
    control: i32,
}

impl LazyCache {
    #[inline]
    fn matches(&self, s0: Option<&State>, s1: Option<&State>, control: i32) -> bool {
        eval_control::semantically_equivalent(control, self.control)
            && State::is_subset(s0, self.s0.as_ref())
            && State::is_subset(s1, self.s1.as_ref())
    }
}

#[derive(Debug)]
pub struct LazyValue {
    pub expr: Nid,
    pub con: Context,
    tool: Tool,
    uncachable: bool,
    may_have_prime: bool,
    first: OnceLock<LazyCache>,
    overwritten: AtomicBool,
    latest: OnceLock<Box<Mutex<LazyCache>>>,
}

impl LazyValue {
    pub fn new(tool: &Tool, expr: Nid, con: Context, cachable: bool) -> Value {
        let may_have_prime = con.has_symbolic()
            || (!expr.is_null() && tool.sema.node(expr).lvl.level >= tla_sema::ast::ACTION_LEVEL);
        Value::ext(LazyValue {
            expr,
            con,
            tool: tool.clone(),
            uncachable: !cachable,
            may_have_prime,
            first: OnceLock::new(),
            overwritten: AtomicBool::new(false),
            latest: OnceLock::new(),
        })
    }

    pub fn new_subst(tool: &Tool, sub_op: Nid, expr: Nid, con: Context, cachable: bool) -> Value {
        let is_plain_var = !expr.is_null()
            && (tool.info(expr).is_some_and(|i| i.appl_var.is_some())
                || matches!(
                    &tool.sema.node(expr).data,
                    tla_sema::graph::Data::OpAppl(appl)
                        if appl.operands.is_empty()
                            && tool.sema.kind(appl.operator) == tla_sema::ast::VARIABLE_DECL_KIND
                ));
        let non_var_subst =
            tool.sema.kind(sub_op) == tla_sema::ast::VARIABLE_DECL_KIND && !is_plain_var;
        let may_have_prime = con.has_symbolic()
            || non_var_subst
            || (!expr.is_null() && tool.sema.node(expr).lvl.level >= tla_sema::ast::ACTION_LEVEL);
        Value::ext(LazyValue {
            expr,
            con,
            tool: tool.clone(),
            uncachable: !cachable,
            may_have_prime,
            first: OnceLock::new(),
            overwritten: AtomicBool::new(false),
            latest: OnceLock::new(),
        })
    }

    #[inline]
    pub fn may_have_prime(&self) -> bool {
        self.may_have_prime
    }

    pub fn of(value: &Value) -> Option<&LazyValue> {
        match value {
            Value::Ext(ext) => ext.cast::<LazyValue>(),
            _ => None,
        }
    }

    #[inline]
    pub fn is_uncachable(&self) -> bool {
        self.uncachable
    }

    #[inline]
    pub fn has_cached_value(&self) -> bool {
        self.first.get().is_some()
    }

    #[inline]
    pub fn cached(&self) -> Option<&Value> {
        if self.uncachable || self.overwritten.load(Ordering::Acquire) {
            return None;
        }
        self.first.get().map(|entry| &entry.val)
    }

    #[inline]
    pub fn cached_for(
        &self,
        s0: Option<&State>,
        s1: Option<&State>,
        control: i32,
    ) -> Option<&Value> {
        if self.uncachable || self.overwritten.load(Ordering::Acquire) {
            return None;
        }
        self.first
            .get()
            .filter(|entry| entry.matches(s0, s1, control))
            .map(|entry| &entry.val)
    }

    #[inline]
    pub fn get_cached(
        &self,
        s0: Option<&State>,
        s1: Option<&State>,
        control: i32,
    ) -> Option<Value> {
        if self.uncachable {
            return None;
        }
        if !self.overwritten.load(Ordering::Acquire) {
            return self
                .first
                .get()
                .filter(|entry| entry.matches(s0, s1, control))
                .map(|entry| entry.val.clone());
        }
        let cell = self.latest.get()?;
        let guard = cell.lock().unwrap_or_else(|e| e.into_inner());
        guard.matches(s0, s1, control).then(|| guard.val.clone())
    }

    pub fn store_cached(&self, val: Value, s0: Option<&State>, s1: Option<&State>, control: i32) {
        if self.uncachable {
            return;
        }
        let entry = LazyCache {
            val,
            s0: s0.cloned(),
            s1: s1.cloned(),
            control,
        };
        if !self.overwritten.load(Ordering::Relaxed) {
            if let Err(entry) = self.first.set(entry) {
                self.write_latest(entry);
                self.overwritten.store(true, Ordering::Release);
            }
            return;
        }
        self.write_latest(entry);
    }

    fn write_latest(&self, entry: LazyCache) {
        if let Some(cell) = self.latest.get() {
            let mut guard = cell.lock().unwrap_or_else(|e| e.into_inner());
            *guard = entry;
            return;
        }
        if let Err(boxed) = self.latest.set(Box::new(Mutex::new(entry))) {
            let cell = self.latest.get().expect("latest initialized");
            let mut guard = cell.lock().unwrap_or_else(|e| e.into_inner());
            *guard = boxed.into_inner().unwrap_or_else(|e| e.into_inner());
        }
    }

    pub fn set_value(&self, value: Value) {
        assert!(
            !self.is_uncachable(),
            "AssertionError: valor preguiçoso que não se guarda"
        );
        self.store_cached(value, None, None, eval_control::CLEAR);
    }

    pub fn get_value(&self) -> Option<Value> {
        if self.uncachable {
            return None;
        }
        if !self.overwritten.load(Ordering::Acquire) {
            return self.first.get().map(|entry| entry.val.clone());
        }
        let cell = self.latest.get()?;
        Some(cell.lock().unwrap_or_else(|e| e.into_inner()).val.clone())
    }

    fn stored(&self, what: &str) -> VResult<Value> {
        match self.get_value() {
            Some(value) => Ok(value),
            None => fail(format!("Error(TLC): {what}")),
        }
    }
}

impl ExtKind for LazyValue {
    const KIND: u8 = kind::LAZYVALUE;
}

impl ExtValue for LazyValue {
    fn deep_copy(&self, me: &Value) -> VResult<Value> {
        match self.get_value() {
            Some(Value::Undef) | None => Ok(me.clone()),
            Some(value) => value.deep_copy(),
        }
    }

    fn kind(&self) -> u8 {
        kind::LAZYVALUE
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn compare_to(&self, _me: &Value, other: &Value) -> VResult<i32> {
        self.stored("Attempted to compare lazy values.")?
            .compare_to(other)
    }

    fn equals(&self, _me: &Value, other: &Value) -> VResult<bool> {
        self.stored("Attempted to check equality of lazy values.")?
            .equals(other)
    }

    fn member(&self, _me: &Value, elem: &Value) -> VResult<bool> {
        self.stored("Attempted to check set membership of lazy values.")?
            .member(elem)
    }

    fn is_finite(&self, _me: &Value) -> VResult<bool> {
        self.stored("Attempted to check if a lazy value is a finite set.")?
            .is_finite()
    }

    fn size(&self, _me: &Value) -> VResult<i32> {
        self.stored("Attempted to compute size of lazy value.")?
            .size()
    }

    fn is_normalized(&self) -> bool {
        match self.get_value() {
            Some(value) => value.is_normalized(),
            None => panic!(
                "util.Assert$TLCRuntimeException: Error(TLC): Attempted to normalize lazy value."
            ),
        }
    }

    fn normalize(&self) -> VResult<()> {
        self.stored("Attempted to normalize lazy value.")?
            .normalize()
    }

    fn deep_normalize(&self) -> VResult<()> {
        Ok(())
    }

    fn is_defined(&self) -> bool {
        true
    }

    fn take_except(&self, _me: &Value, ex: &ValueExcept) -> VResult<Value> {
        self.stored("Attempted to apply EXCEPT construct to lazy value.")?
            .take_except(ex)
    }

    fn take_excepts(&self, _me: &Value, exs: &[ValueExcept]) -> VResult<Value> {
        self.stored("Attempted to apply EXCEPT construct to lazy value.")?
            .take_excepts(exs)
    }

    fn fingerprint(&self, _me: &Value, fp64: &Fp64, fp: u64) -> VResult<u64> {
        self.stored("Attempted to fingerprint a lazy value.")?
            .fingerprint(fp64, fp)
    }

    fn permute(&self, _me: &Value, perm: &MVPerm) -> VResult<Value> {
        self.stored("Attempted to apply permutation to lazy value.")?
            .permute(perm)
    }

    fn print(&self, _me: &Value, out: &mut String, offset: i32, swallow: bool) -> VResult<()> {
        match self.get_value() {
            Some(value) => value.print(out, offset, swallow),
            None => {
                out.push_str(&format!("<LAZY {}>", self.tool.node_text(self.expr)));
                Ok(())
            }
        }
    }
}
