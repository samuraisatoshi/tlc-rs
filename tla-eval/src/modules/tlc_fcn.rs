//! As operações do módulo `TLC` sobre funções: `:>`, `@@` e `Permutations`.
//!
//! Derivado de `tlc2/module/TLC.java (MakeFcn, CombineFcn, Permutations)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

// A geração de permutações porta os laços por índice do original, que mexem em vários arrays.
#![allow(clippy::needless_range_loop)]

use std::sync::Arc;

use tla_msg::ec;
use tla_value::error::VResult;
use tla_value::fcn_rcd::FcnRcd;
use tla_value::shared::SharedList;
use tla_value::Value;

use super::support::{eval_error, fcn_parts, ppr};

/// `d :> e`: a função de domínio `{d}`.
pub fn make_fcn(args: &[Value]) -> VResult<Value> {
    Ok(Value::fcn(
        vec![args[0].clone()],
        vec![args[1].clone()],
        true,
    ))
}

/// `f @@ g`: a função que vale `f` onde `f` está definida e `g` no resto.
pub fn combine_fcn(args: &[Value]) -> VResult<Value> {
    let (f1, f2) = (&args[0], &args[1]);
    let fcn1 = f1.to_fcn_rcd()?;
    let fcn2 = f2.to_fcn_rcd()?;
    let Some(fcn1) = fcn1 else {
        return Err(eval_error(
            ec::TLC_MODULE_ARGUMENT_ERROR,
            &["first", "@@", "function", &ppr(f1)?],
        ));
    };
    let Some(fcn2) = fcn2 else {
        return Err(eval_error(
            ec::TLC_MODULE_ARGUMENT_ERROR,
            &["second", "@@", "function", &ppr(f2)?],
        ));
    };
    let (dom1, vals1) = fcn_parts(&fcn1).expect("função");
    let (dom2, vals2) = fcn_parts(&fcn2).expect("função");
    let mut dom = dom1;
    let mut vals = vals1;
    let len1 = dom.len();
    for (index, val) in dom2.iter().enumerate() {
        let mut found = false;
        for existing in dom.iter().take(len1) {
            if val.equals(existing)? {
                found = true;
                break;
            }
        }
        if !found {
            dom.push(val.clone());
            vals.push(vals2[index].clone());
        }
    }
    Ok(Value::fcn(dom, vals, false))
}

/// `Permutations(s)`: o conjunto das `n!` bijeções de `s` em `s`, na ordem do original.
pub fn permutations(args: &[Value]) -> VResult<Value> {
    let s = &args[0];
    let Some(Value::Set(set)) = s.to_set_enum()? else {
        return Err(eval_error(
            ec::TLC_MODULE_APPLYING_TO_WRONG_VALUE,
            &["Permutations", "a finite set", &ppr(s)?],
        ));
    };
    set.normalize()?;
    let domain: Vec<Value> = (0..set.raw_len()).map(|index| set.raw_at(index)).collect();
    let len = domain.len();
    if len == 0 {
        return Ok(Value::set(
            vec![Value::fcn(Vec::new(), Vec::new(), true)],
            true,
        ));
    }
    let shared = Arc::new(SharedList::sealed(domain.clone()));
    let mut idx_array: Vec<usize> = (0..len).collect();
    let mut in_use = vec![true; len];
    let mut fcns: Vec<Value> = Vec::new();
    'done: loop {
        let vals: Vec<Value> = idx_array
            .iter()
            .map(|&index| domain[index].clone())
            .collect();
        fcns.push(Value::Fcn(Arc::new(FcnRcd::with_shared_domain(
            Arc::clone(&shared),
            vals,
            true,
        ))));
        let mut i = len as isize - 1;
        while i >= 0 {
            let at = i as usize;
            let mut found = false;
            for j in idx_array[at] + 1..len {
                if !in_use[j] {
                    in_use[j] = true;
                    in_use[idx_array[at]] = false;
                    idx_array[at] = j;
                    found = true;
                    break;
                }
            }
            if found {
                break;
            }
            if at == 0 {
                break 'done;
            }
            in_use[idx_array[at]] = false;
            i -= 1;
        }
        for j in (i + 1) as usize..len {
            for k in 0..len {
                if !in_use[k] {
                    in_use[k] = true;
                    idx_array[j] = k;
                    break;
                }
            }
        }
    }
    Ok(Value::set(fcns, false))
}
