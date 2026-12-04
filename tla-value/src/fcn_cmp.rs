//! A ordem e a igualdade de funções, nas quatro combinações de domínio em intervalo ou em lista.
//!
//! Derivado de `tlc2/value/impl/FcnRcdValue.java (compareTo e equals)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use crate::error::{fail, VResult};
use crate::fcn_rcd::FcnRcd;
use crate::value::Value;

impl Value {
    /// `FcnRcdValue.compareTo(obj)`.
    pub(crate) fn compare_fcn(&self, other: &Value) -> VResult<i32> {
        let Value::Fcn(this) = self else {
            unreachable!("compare_fcn de uma função")
        };
        let Some(Value::Fcn(fcn)) = other.to_fcn_rcd()? else {
            if matches!(other, Value::Model(_)) {
                return Ok(1);
            }
            return fail(format!(
                "Attempted to compare the function {} with the value:\n{}",
                self.ppr()?,
                other.ppr()?
            ));
        };
        this.normalize()?;
        fcn.normalize()?;
        let result = this.raw_len() as i32 - fcn.raw_len() as i32;
        if result != 0 {
            return Ok(result);
        }
        if this.intv.is_some() {
            compare_to_interval(this, &fcn)
        } else {
            compare_other_interval(this, &fcn)
        }
    }

    /// `FcnRcdValue.equals(obj)`.
    pub(crate) fn equals_fcn(&self, other: &Value) -> VResult<bool> {
        let Value::Fcn(this) = self else {
            unreachable!("equals_fcn de uma função")
        };
        let Some(Value::Fcn(fcn)) = other.to_fcn_rcd()? else {
            if let Value::Model(model) = other {
                return model.model_value_equals(self);
            }
            return fail(format!(
                "Attempted to check equality of the function {} with the value:\n{}",
                self.ppr()?,
                other.ppr()?
            ));
        };
        let (this_dom, this_vals) = this.normalized_parts()?;
        let (other_dom, other_vals) = fcn.normalized_parts()?;
        if let Some(this_intv) = this.intv {
            if let Some(other_intv) = fcn.intv {
                if !Value::Interval(this_intv).equals(&Value::Interval(other_intv))? {
                    return Ok(false);
                }
                for (a, b) in this_vals.iter().zip(other_vals) {
                    if !a.equals(b)? {
                        return Ok(false);
                    }
                }
            } else {
                let o_dom = other_dom.unwrap_or_else(|| crate::value::npe());
                if o_dom.len() as i32 != this_intv.size()? {
                    return Ok(false);
                }
                for (i, (d_elem, (a, b))) in o_dom
                    .iter()
                    .zip(this_vals.iter().zip(other_vals))
                    .enumerate()
                {
                    let dom_eq = match d_elem {
                        Value::Int(value) => *value == this_intv.low.wrapping_add(i as i32),
                        _ => {
                            return fail(format!(
                                "Attempted to compare an integer with non-integer:\n{}.",
                                d_elem.ppr()?
                            ))
                        }
                    };
                    if !dom_eq || !a.equals(b)? {
                        return Ok(false);
                    }
                }
            }
        } else {
            if this_vals.len() != other_vals.len() {
                return Ok(false);
            }
            let t_dom = this_dom.unwrap_or_else(|| crate::value::npe());
            if let Some(other_intv) = fcn.intv {
                for (i, (d_elem, (a, b))) in t_dom
                    .iter()
                    .zip(this_vals.iter().zip(other_vals))
                    .enumerate()
                {
                    let dom_eq = match d_elem {
                        Value::Int(value) => *value == other_intv.low.wrapping_add(i as i32),
                        _ => {
                            return fail(format!(
                                "Attempted to compare an integer with non-integer:\n{}.",
                                d_elem.ppr()?
                            ))
                        }
                    };
                    if !dom_eq || !a.equals(b)? {
                        return Ok(false);
                    }
                }
            } else {
                let o_dom = other_dom.unwrap_or_else(|| crate::value::npe());
                for ((da, db), (va, vb)) in t_dom
                    .iter()
                    .zip(o_dom)
                    .zip(this_vals.iter().zip(other_vals))
                {
                    if !da.equals(db)? || !va.equals(vb)? {
                        return Ok(false);
                    }
                }
            }
        }
        Ok(true)
    }
}

fn compare_other_interval(this: &FcnRcd, fcn: &FcnRcd) -> VResult<i32> {
    for i in 0..this.domain_len() {
        if let Some(other_intv) = fcn.intv {
            let result = this.with_domain_unlocked(i, |d_elem| match d_elem {
                Value::Int(value) => Ok(value.wrapping_sub(other_intv.low.wrapping_add(i as i32))),
                _ => fail(format!(
                    "Attempted to compare integer with non-integer\n{}.",
                    d_elem.ppr()?
                )),
            })?;
            if result != 0 {
                return Ok(result);
            }
        } else {
            let result =
                this.with_domain_unlocked(i, |a| fcn.with_domain_unlocked(i, |b| a.compare_to(b)))?;
            if result != 0 {
                return Ok(result);
            }
        }
        let result = this.with_value(i, |a| fcn.with_value(i, |b| a.compare_to(b)))?;
        if result != 0 {
            return Ok(result);
        }
    }
    Ok(0)
}

fn compare_to_interval(this: &FcnRcd, fcn: &FcnRcd) -> VResult<i32> {
    let this_intv = this.intv.expect("domínio em intervalo");
    if let Some(other_intv) = fcn.intv {
        let result = this_intv.low.wrapping_sub(other_intv.low);
        if result != 0 {
            return Ok(result);
        }
        for i in 0..this.raw_len() {
            let result = this.with_value(i, |a| fcn.with_value(i, |b| a.compare_to(b)))?;
            if result != 0 {
                return Ok(result);
            }
        }
    } else {
        for i in 0..fcn.domain_len() {
            let result = fcn.with_domain_unlocked(i, |d_elem| match d_elem {
                Value::Int(value) => Ok(this_intv.low.wrapping_add(i as i32).wrapping_sub(*value)),
                _ => fail(format!(
                    "Attempted to compare integer with non-integer:\n{}.",
                    d_elem.ppr()?
                )),
            })?;
            if result != 0 {
                return Ok(result);
            }
            let result = this.with_value(i, |a| fcn.with_value(i, |b| a.compare_to(b)))?;
            if result != 0 {
                return Ok(result);
            }
        }
    }
    Ok(0)
}
