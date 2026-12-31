use std::cell::RefCell;
use std::sync::Arc;

use tla_sema::graph::Nid;

use crate::obj::Obj;

const LINK_POOL_CAP: usize = 256;

#[derive(Debug)]
struct Link {
    name: Option<Nid>,
    value: Option<Obj>,
    next: Context,
    mask: u64,
    symbolic: bool,
    sym_hash: u64,
}

#[inline]
fn mix_sym(base: u64, name: u32, tag: u64) -> u64 {
    let mut x = base
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(u64::from(name).wrapping_mul(0xBF58_476D_1CE4_E5B9))
        ^ tag.wrapping_add(0x94D0_49BB_1331_11EB);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x
}

#[inline]
pub(crate) fn value_may_have_prime(val: &tla_value::Value) -> bool {
    let tla_value::Value::Ext(_) = val else {
        return false;
    };
    if let Some(lazy) = crate::values::LazyValue::of(val) {
        lazy.may_have_prime()
    } else if let Some(sp) = crate::values::SetPredValue::of(val) {
        sp.may_have_prime()
    } else if let Some(fl) = crate::values::FcnLambdaValue::of(val) {
        fl.may_have_prime()
    } else if let Some(ol) = crate::values::OpLambdaValue::of(val) {
        ol.may_have_prime()
    } else {
        false
    }
}

#[inline]
pub(crate) fn value_sym_tag(val: &tla_value::Value) -> Option<u64> {
    let tla_value::Value::Ext(_) = val else {
        return None;
    };
    if let Some(lazy) = crate::values::LazyValue::of(val) {
        return lazy
            .may_have_prime()
            .then(|| mix_sym(lazy.con.sym_hash(), lazy.expr.0, 2));
    }
    if let Some(sp) = crate::values::SetPredValue::of(val) {
        return sp
            .may_have_prime()
            .then(|| mix_sym(sp.pred_context().sym_hash(), sp.pred_node().0, 3));
    }
    if let Some(fl) = crate::values::FcnLambdaValue::of(val) {
        return fl.may_have_prime().then(|| mix_sym(0, fl.body.0, 4));
    }
    if let Some(ol) = crate::values::OpLambdaValue::of(val) {
        return ol.may_have_prime().then(|| mix_sym(0, ol.op_def.0, 5));
    }
    None
}

#[inline]
fn obj_sym_tag(obj: &Obj) -> Option<u64> {
    match obj {
        Obj::Node(nid) => Some(mix_sym(0, nid.0, 1)),
        Obj::Value(val) => value_sym_tag(val),
    }
}

#[inline]
fn obj_is_symbolic(obj: &Obj) -> bool {
    match obj {
        Obj::Node(_) => true,
        Obj::Value(val) => value_may_have_prime(val),
    }
}

thread_local! {
    static LINK_POOL: RefCell<Vec<Arc<Link>>> = const { RefCell::new(Vec::new()) };
}

#[inline]
fn link_mut(arc: &mut Arc<Link>) -> Option<&mut Link> {
    if Arc::strong_count(arc) != 1 {
        return None;
    }
    Arc::get_mut(arc)
}

#[inline]
fn alloc_link(
    name: Option<Nid>,
    value: Option<Obj>,
    next: Context,
    mask: u64,
    symbolic: bool,
    sym_hash: u64,
) -> Arc<Link> {
    let reused = LINK_POOL
        .try_with(|cell| cell.try_borrow_mut().ok().and_then(|mut pool| pool.pop()))
        .ok()
        .flatten();
    if let Some(mut arc) = reused {
        if let Some(link) = link_mut(&mut arc) {
            link.name = name;
            link.value = value;
            link.next = next;
            link.mask = mask;
            link.symbolic = symbolic;
            link.sym_hash = sym_hash;
            return arc;
        }
    }
    Arc::new(Link {
        name,
        value,
        next,
        mask,
        symbolic,
        sym_hash,
    })
}

#[inline]
fn recycle_link(arc: Arc<Link>) {
    let _ = LINK_POOL.try_with(|cell| {
        if let Ok(mut pool) = cell.try_borrow_mut() {
            if pool.len() < LINK_POOL_CAP {
                pool.push(arc);
            }
        }
    });
}

#[inline]
fn bit(name: Nid) -> u64 {
    1u64 << (name.0.wrapping_mul(0x9E37_79B1) >> 26)
}

#[derive(Debug, Clone, Default)]
pub struct Context(Option<Arc<Link>>);

impl Drop for Context {
    #[inline]
    fn drop(&mut self) {
        let mut cur = self.0.take();
        while let Some(mut arc) = cur {
            let Some(link) = link_mut(&mut arc) else {
                break;
            };
            let next = link.next.0.take();
            let old_val = link.value.take();
            link.name = None;
            link.mask = 0;
            link.symbolic = false;
            link.sym_hash = 0;
            drop(old_val);
            recycle_link(arc);
            cur = next;
        }
    }
}

impl Context {
    pub fn empty() -> Context {
        Context(None)
    }

    pub fn unshared_copy(&self) -> Context {
        Context(self.0.as_ref().map(|link| {
            alloc_link(
                link.name,
                link.value.as_ref().map(Obj::unshared_copy),
                link.next.unshared_copy(),
                link.mask,
                link.symbolic,
                link.sym_hash,
            )
        }))
    }

    pub fn without(&self, exclude: &std::collections::HashSet<Nid>) -> Context {
        if exclude.is_empty() {
            return self.clone();
        }
        let mut items = Vec::new();
        let mut cur = self;
        while let Some(link) = &cur.0 {
            if !matches!(link.name, Some(name) if exclude.contains(&name)) {
                let link_sym = link.symbolic && link.sym_hash != link.next.sym_hash();
                items.push((link.name, link.value.clone(), link_sym, link.sym_hash));
            }
            cur = &link.next;
        }
        let mut out = Context::empty();
        for (name, value, link_sym, orig_hash) in items.into_iter().rev() {
            let mask = out.mask() | name.map_or(0, bit);
            let symbolic = out.has_symbolic() || link_sym;
            let sym_hash = if link_sym {
                mix_sym(out.sym_hash(), name.map_or(0, |n| n.0), orig_hash)
            } else {
                out.sym_hash()
            };
            out = Context(Some(alloc_link(name, value, out, mask, symbolic, sym_hash)));
        }
        out
    }

    pub fn collect_symbols_where(
        &self,
        mut pred: impl FnMut(&Obj) -> bool,
    ) -> std::collections::HashSet<Nid> {
        let mut seen = std::collections::HashSet::new();
        let mut out = std::collections::HashSet::new();
        let mut cur = self;
        while let Some(link) = &cur.0 {
            if let Some(name) = link.name {
                if seen.insert(name) {
                    if let Some(val) = &link.value {
                        if pred(val) {
                            out.insert(name);
                        }
                    }
                }
            }
            cur = &link.next;
        }
        out
    }

    pub fn branch(base: &Context) -> Context {
        Context(Some(alloc_link(
            None,
            None,
            base.clone(),
            base.mask(),
            base.has_symbolic(),
            base.sym_hash(),
        )))
    }

    #[inline]
    pub fn cons(&self, name: Nid, value: Obj) -> Context {
        let sym_tag = obj_sym_tag(&value);
        let symbolic = self.has_symbolic() || sym_tag.is_some();
        let sym_hash = match sym_tag {
            Some(tag) => mix_sym(self.sym_hash(), name.0, tag),
            None => self.sym_hash(),
        };
        Context(Some(alloc_link(
            Some(name),
            Some(value),
            self.clone(),
            self.mask() | bit(name),
            symbolic,
            sym_hash,
        )))
    }

    #[inline]
    pub fn push(&mut self, name: Nid, value: Obj) {
        let sym_tag = obj_sym_tag(&value);
        self.push_with_symbolic(name, value, sym_tag);
    }

    #[inline]
    pub fn push_with_symbolic(&mut self, name: Nid, value: Obj, sym_tag: Option<u64>) {
        let mask = self.mask() | bit(name);
        let symbolic = self.has_symbolic() || sym_tag.is_some();
        let sym_hash = match sym_tag {
            Some(tag) => mix_sym(self.sym_hash(), name.0, tag),
            None => self.sym_hash(),
        };
        let next = std::mem::take(self);
        self.0 = Some(alloc_link(
            Some(name),
            Some(value),
            next,
            mask,
            symbolic,
            sym_hash,
        ));
    }

    #[inline]
    pub fn push_preserving_symbolic(&mut self, name: Nid, value: Obj) {
        self.push_with_symbolic(name, value, None);
    }

    #[inline]
    pub fn mark_symbolic(&mut self) {
        self.mark_symbolic_tag(0xA11A_5000_0000_0001);
    }

    #[inline]
    pub fn mark_symbolic_tag(&mut self, tag: u64) {
        let new_hash = mix_sym(self.sym_hash(), 0, tag);
        if let Some(arc) = &mut self.0 {
            if let Some(link) = link_mut(arc) {
                link.symbolic = true;
                link.sym_hash = new_hash;
                return;
            }
        }
        let mask = self.mask();
        let next = std::mem::take(self);
        self.0 = Some(alloc_link(None, None, next, mask, true, new_hash));
    }

    #[inline]
    pub fn rebind_top(&mut self, name: Nid, value: Obj, base: &Context) {
        let new_mask = base.mask() | bit(name);
        let sym_tag = obj_sym_tag(&value);
        let new_symbolic = base.has_symbolic() || sym_tag.is_some();
        let new_hash = match sym_tag {
            Some(tag) => mix_sym(base.sym_hash(), name.0, tag),
            None => base.sym_hash(),
        };
        if let Some(arc) = &mut self.0 {
            if let Some(link) = link_mut(arc) {
                link.name = Some(name);
                let old_val = link.value.replace(value);
                if !link.next.same_chain(base) {
                    link.next = base.clone();
                }
                link.mask = new_mask;
                link.symbolic = new_symbolic;
                link.sym_hash = new_hash;
                drop(old_val);
                return;
            }
        }
        *self = base.cons(name, value);
    }

    #[inline]
    pub fn try_rebind_slot(&mut self, depth: usize, value: Obj) -> Result<(), Obj> {
        if obj_is_symbolic(&value) {
            return Err(value);
        }
        let mut cur = self;
        for _ in 0..depth {
            let Some(arc) = cur.0.as_mut() else {
                return Err(value);
            };
            let Some(link) = link_mut(arc) else {
                return Err(value);
            };
            cur = &mut link.next;
        }
        let Some(arc) = cur.0.as_mut() else {
            return Err(value);
        };
        let Some(link) = link_mut(arc) else {
            return Err(value);
        };
        let old_val = link.value.replace(value);
        if depth == 0 {
            link.symbolic = link.next.has_symbolic();
            link.sym_hash = link.next.sym_hash();
        }
        drop(old_val);
        Ok(())
    }

    #[inline]
    pub fn has_symbolic(&self) -> bool {
        self.0.as_ref().is_some_and(|link| link.symbolic)
    }

    #[inline]
    pub fn sym_hash(&self) -> u64 {
        self.0.as_ref().map_or(0, |link| link.sym_hash)
    }

    #[inline]
    fn mask(&self) -> u64 {
        match &self.0 {
            Some(link) => link.mask,
            None => 0,
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.0.is_none()
    }

    #[inline]
    pub fn raw_mask(&self) -> u64 {
        self.mask()
    }

    #[inline]
    pub fn may_bind(&self, var: Nid) -> bool {
        self.mask() & bit(var) != 0
    }

    #[inline]
    pub fn lookup_ref(&self, var: Nid) -> Option<&Obj> {
        if self.mask() & bit(var) == 0 {
            return None;
        }
        let mut cur = self;
        while let Some(link) = &cur.0 {
            if link.name == Some(var) {
                return link.value.as_ref();
            }
            cur = &link.next;
        }
        None
    }

    #[inline]
    pub fn lookup(&self, var: Nid) -> Option<Obj> {
        self.lookup_ref(var).cloned()
    }

    #[inline]
    pub fn lookup_cutoff_ref(&self, var: Nid, cutoff: bool) -> Option<&Obj> {
        if self.mask() & bit(var) == 0 {
            return None;
        }
        let mut cur = self;
        while let Some(link) = &cur.0 {
            match link.name {
                Some(name) => {
                    if name == var {
                        return link.value.as_ref();
                    }
                }
                None => {
                    if cutoff {
                        return None;
                    }
                }
            }
            cur = &link.next;
        }
        None
    }

    #[inline]
    pub fn lookup_cutoff(&self, var: Nid, cutoff: bool) -> Option<Obj> {
        self.lookup_cutoff_ref(var, cutoff).cloned()
    }

    #[inline]
    pub fn nid_bit(var: Nid) -> u64 {
        bit(var)
    }

    #[inline]
    pub fn binds_any(&self, mask: u64, nids: &[Nid]) -> bool {
        if self.mask() & mask == 0 {
            return false;
        }
        let mut cur = self;
        while let Some(link) = &cur.0 {
            if let Some(name) = link.name {
                if nids.contains(&name) {
                    return true;
                }
            }
            cur = &link.next;
        }
        false
    }

    pub fn same_chain(&self, other: &Context) -> bool {
        match (&self.0, &other.0) {
            (None, None) => true,
            (Some(left), Some(right)) => Arc::ptr_eq(left, right),
            _ => false,
        }
    }
}

#[cfg(test)]
#[path = "context_tests.rs"]
mod tests;
