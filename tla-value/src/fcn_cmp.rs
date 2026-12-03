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
        this.normalize()?;
        fcn.normalize()?;
        if let Some(this_intv) = this.intv {
            if let Some(other_intv) = fcn.intv {
                if !Value::Interval(this_intv).equals(&Value::Interval(other_intv))? {
                    return Ok(false);
                }
                for i in 0..this.raw_len() {
                    if !this.value_at(i).equals(&fcn.value_at(i))? {
                        return Ok(false);
                    }
                }
            } else {
                if fcn.domain_len() as i32 != this_intv.size()? {
                    return Ok(false);
                }
                for i in 0..fcn.domain_len() {
                    let d_elem = fcn.domain_at(i);
                    let Value::Int(value) = d_elem else {
                        return fail(format!(
                            "Attempted to compare an integer with non-integer:\n{}.",
                            d_elem.ppr()?
                        ));
                    };
                    if value != this_intv.low.wrapping_add(i as i32)
                        || !this.value_at(i).equals(&fcn.value_at(i))?
                    {
                        return Ok(false);
                    }
                }
            }
        } else {
            if this.raw_len() != fcn.raw_len() {
                return Ok(false);
            }
            if let Some(other_intv) = fcn.intv {
                for i in 0..this.domain_len() {
                    let d_elem = this.domain_at(i);
                    let Value::Int(value) = d_elem else {
                        return fail(format!(
                            "Attempted to compare an integer with non-integer:\n{}.",
                            d_elem.ppr()?
                        ));
                    };
                    if value != other_intv.low.wrapping_add(i as i32)
                        || !this.value_at(i).equals(&fcn.value_at(i))?
                    {
                        return Ok(false);
                    }
                }
            } else {
                for i in 0..this.domain_len() {
                    if !this.domain_at(i).equals(&fcn.domain_at(i))?
                        || !this.value_at(i).equals(&fcn.value_at(i))?
                    {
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
            let d_elem = this.domain_at(i);
            let Value::Int(value) = d_elem else {
                return fail(format!(
                    "Attempted to compare integer with non-integer\n{}.",
                    d_elem.ppr()?
                ));
            };
            let result = value.wrapping_sub(other_intv.low.wrapping_add(i as i32));
            if result != 0 {
                return Ok(result);
            }
        } else {
            let result = this.domain_at(i).compare_to(&fcn.domain_at(i))?;
            if result != 0 {
                return Ok(result);
            }
        }
        let result = this.value_at(i).compare_to(&fcn.value_at(i))?;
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
            let result = this.value_at(i).compare_to(&fcn.value_at(i))?;
            if result != 0 {
                return Ok(result);
            }
        }
    } else {
        for i in 0..fcn.domain_len() {
            let d_elem = fcn.domain_at(i);
            let Value::Int(value) = d_elem else {
                return fail(format!(
                    "Attempted to compare integer with non-integer:\n{}.",
                    d_elem.ppr()?
                ));
            };
            let result = this_intv.low.wrapping_add(i as i32).wrapping_sub(value);
            if result != 0 {
                return Ok(result);
            }
            let result = this.value_at(i).compare_to(&fcn.value_at(i))?;
            if result != 0 {
                return Ok(result);
            }
        }
    }
    Ok(0)
}
