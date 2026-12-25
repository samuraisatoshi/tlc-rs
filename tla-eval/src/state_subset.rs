use std::sync::Arc;

use crate::state::{State, StateFun, StateMut};
use crate::vars;

pub(crate) fn is_subset(s1: Option<&State>, s2: Option<&State>) -> bool {
    let Some(sub) = s2 else {
        return true;
    };
    if sub.is_empty() {
        return true;
    }
    let Some(sup) = s1 else {
        return false;
    };
    match (sup, sub) {
        (State::Mut(a), State::Mut(b)) => mut_is_subset(a, b),
        (sup, State::Mut(b)) => mut_in_state(sup, b),
        (sup, State::Fun(b)) => fun_in_state(sup, b),
    }
}

fn mut_is_subset(a: &Arc<StateMut>, b: &Arc<StateMut>) -> bool {
    if Arc::ptr_eq(a, b) || a.same_backing(b) {
        return true;
    }
    if (a.assigned_mask_raw() & b.assigned_mask_raw()) != b.assigned_mask_raw() {
        return false;
    }
    b.with_values(|b_vals| {
        a.with_values(|a_vals| {
            for (idx, bv) in b_vals.iter().enumerate() {
                if let Some(bv) = bv {
                    let Some(av) = a_vals.get(idx).and_then(Option::as_ref) else {
                        return false;
                    };
                    if !matches!(av.equals(bv), Ok(true)) {
                        return false;
                    }
                }
            }
            true
        })
    })
}

fn mut_in_state(sup: &State, b: &StateMut) -> bool {
    b.with_values(|b_vals| {
        for (idx, bv) in b_vals.iter().enumerate() {
            if let Some(bv) = bv {
                let Some(name) = vars::var_name(idx) else {
                    return false;
                };
                let Some(av) = sup.lookup(name) else {
                    return false;
                };
                if !matches!(av.equals(bv), Ok(true)) {
                    return false;
                }
            }
        }
        true
    })
}

fn fun_in_state(sup: &State, b: &StateFun) -> bool {
    let mut ok = true;
    b.for_each_binding(|_, name, bv| {
        if !ok {
            return;
        }
        if let Some(latest) = b.lookup(name) {
            match latest.equals(bv) {
                Ok(true) => {
                    ok = matches!(sup.lookup(name), Some(av) if matches!(av.equals(bv), Ok(true)));
                }
                Ok(false) => {}
                Err(_) => ok = false,
            }
        }
    });
    if ok {
        b.for_each_param(|node, bv| {
            if !ok {
                return;
            }
            if let Some(latest) = b.lookup_node(node) {
                match latest.equals(bv) {
                    Ok(true) => {
                        ok = matches!(sup.lookup_node(node), Some(av) if matches!(av.equals(bv), Ok(true)));
                    }
                    Ok(false) => {}
                    Err(_) => ok = false,
                }
            }
        });
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;
    use tla_sema::graph::Nid;
    use tla_value::Value;

    #[test]
    fn is_subset_checks_empty_backing_mask_values_and_state_fun() {
        let _gate = tla_intern::exclusive();
        let a_tok = tla_intern::intern("subset_a");
        let b_tok = tla_intern::intern("subset_b");
        vars::set_variables(&[a_tok, b_tok]);
        let empty = State::Mut(Arc::new(StateMut::empty()));
        let partial = State::Mut(Arc::new(StateMut::from_opt_values(vec![
            Some(Value::Int(1)),
            None,
        ])));
        let full = State::Mut(Arc::new(StateMut::from_opt_values(vec![
            Some(Value::Int(1)),
            Some(Value::Int(2)),
        ])));
        let other = State::Mut(Arc::new(StateMut::from_opt_values(vec![
            Some(Value::Int(9)),
            Some(Value::Int(2)),
        ])));
        assert!(is_subset(None, None));
        assert!(is_subset(None, Some(&empty)));
        assert!(!is_subset(None, Some(&partial)));
        assert!(is_subset(Some(&full), Some(&full)));
        assert!(is_subset(Some(&full), Some(&partial)));
        assert!(!is_subset(Some(&partial), Some(&full)));
        assert!(!is_subset(Some(&other), Some(&partial)));
        let fun_sub = State::Fun(StateFun::empty().bind(Nid(0), a_tok, Value::Int(1)));
        assert!(is_subset(Some(&full), Some(&fun_sub)));
        assert!(!is_subset(Some(&other), Some(&fun_sub)));
        vars::reset();
    }

    #[test]
    fn bind_param_resolves_by_nid_and_is_subset_compares_params() {
        let _gate = tla_intern::exclusive();
        let tok = tla_intern::intern("param_iso_x");
        let f1 = StateFun::empty()
            .bind(Nid(10), tok, Value::Int(1))
            .bind_param(Nid(20), Value::Int(99));
        let f2 = StateFun::empty()
            .bind(Nid(10), tok, Value::Int(1))
            .bind_param(Nid(20), Value::Int(100));
        assert!(f1.lookup(tok).unwrap().equals(&Value::Int(1)).unwrap());
        assert!(f1
            .lookup_node(Nid(20))
            .unwrap()
            .equals(&Value::Int(99))
            .unwrap());
        assert!(f1.lookup_node(Nid(10)).is_none());
        assert!(f1.lookup_node(Nid::NULL).is_none());
        let s1 = State::Fun(f1);
        let s2 = State::Fun(f2);
        assert!(is_subset(Some(&s1), Some(&s1)));
        assert!(!is_subset(Some(&s1), Some(&s2)));
    }
}
