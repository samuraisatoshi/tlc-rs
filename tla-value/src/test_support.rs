//! Helpers that the fixtures of `read_tests` and `pool_tests` share.

use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;

use crate::fcn_rcd::FcnRcd;
use crate::record::Record;
use crate::set_enum::SetEnum;
use crate::value::Value;

/// A clean intern table and model, with the test gate held for the life of the guard.
pub(crate) fn fresh() -> tla_intern::Exclusive {
    let gate = tla_intern::exclusive();
    tla_intern::reset();
    crate::model::init();
    gate
}

pub(crate) fn ints(numbers: &[i32]) -> Vec<Value> {
    numbers.iter().map(|n| Value::Int(*n)).collect()
}

pub(crate) fn fcn_of(value: &Value) -> Arc<FcnRcd> {
    match value {
        Value::Fcn(fcn) => Arc::clone(fcn),
        _ => panic!("not a function"),
    }
}

pub(crate) fn record_of(value: &Value) -> Arc<Record> {
    match value {
        Value::Record(record) => Arc::clone(record),
        _ => panic!("not a record"),
    }
}

pub(crate) fn set_of(value: &Value) -> Arc<SetEnum> {
    match value {
        Value::Set(set) => Arc::clone(set),
        _ => panic!("not an enumerated set"),
    }
}

/// Runs `read` on another thread. `None` if it does not answer within two seconds.
pub(crate) fn answer_in_time<R: Send + 'static>(
    read: impl FnOnce() -> R + Send + 'static,
) -> Option<R> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(read());
    });
    receiver.recv_timeout(Duration::from_secs(2)).ok()
}
