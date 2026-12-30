use crate::error::VResult;
use crate::kind;
use crate::value::Value;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpaceState {
    Empty,
    EmptyDomain,
    NonEmpty,
}

fn is_non_set_value(val: &Value) -> bool {
    matches!(
        val,
        Value::Tuple(_)
            | Value::Record(_)
            | Value::Fcn(_)
            | Value::Bool(_)
            | Value::Int(_)
            | Value::Str(_)
            | Value::Model(_)
            | Value::Undef
            | Value::Null
    )
}

fn set_emptiness(val: &Value) -> VResult<Option<bool>> {
    if is_non_set_value(val) {
        return Ok(None);
    }
    match val {
        Value::Set(set) => Ok(Some(set.normalized_elems()?.is_empty())),
        Value::Interval(intv) => Ok(Some(intv.low > intv.high)),
        Value::Subset(sub) => {
            if sub.set.kind() != kind::SETPREDVALUE && sub.set.is_finite().is_err() {
                return Ok(None);
            }
            Ok(Some(false))
        }
        Value::SetOfFcns(fcns) => Ok(fcns
            .space_state()?
            .map(|st| matches!(st, SpaceState::Empty))),
        _ => match val.is_finite() {
            Ok(false) => Ok(Some(false)),
            Ok(true) => Ok(Some(val.is_empty()?)),
            Err(_) => Ok(None),
        },
    }
}

pub(crate) fn space_state_of(domain: &Value, range: &Value) -> VResult<Option<SpaceState>> {
    let dom = set_emptiness(domain)?;
    if dom == Some(true) {
        if is_non_set_value(range)
            || (range.kind() != kind::SETPREDVALUE && range.is_finite().is_err())
        {
            return Ok(None);
        }
        return Ok(Some(SpaceState::EmptyDomain));
    }
    let ran = set_emptiness(range)?;
    if ran == Some(true) && dom == Some(false) {
        return Ok(Some(SpaceState::Empty));
    }
    if dom == Some(false) && ran == Some(false) {
        return Ok(Some(SpaceState::NonEmpty));
    }
    Ok(None)
}
