//! Os valores que se aplicam a um argumento (tuplas, registros e funções): `apply`, `select`, o domínio e o `EXCEPT` que desce por eles.
//!
//! Derivado de `tlc2/value/impl/TupleValue.java, RecordValue.java, FcnRcdValue.java e Value.java (select)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::sync::Arc;

use tla_msg::{ec, sink};

use crate::error::{fail, VResult};
use crate::except::ValueExcept;
use crate::fcn_rcd::FcnRcd;
use crate::record::Record;
use crate::tuple::Tuple;
use crate::value::Value;

impl Value {
    /// `v instanceof Applicable`: tuplas, registros, funções e os operadores e funções que o
    /// avaliador define.
    pub fn is_applicable(&self) -> bool {
        match self {
            Value::Tuple(_) | Value::Record(_) | Value::Fcn(_) => true,
            Value::Ext(ext) => ext.applicable(),
            Value::Bool(_)
            | Value::Int(_)
            | Value::Str(_)
            | Value::Model(_)
            | Value::Undef
            | Value::Set(_)
            | Value::Interval(_)
            | crate::enumerate::lazy_variants!()
            | Value::Null => false,
        }
    }

    /// `v instanceof OpValue`: um operador do avaliador, que se chama avaliando os argumentos.
    pub fn is_op_value(&self) -> bool {
        matches!(self, Value::Ext(ext) if ext.is_op_value())
    }

    /// `Applicable.apply(arg, control)`: tuplas, registros e funções; erro se o argumento não está
    /// no domínio.
    pub fn apply(&self, arg: &Value) -> VResult<Value> {
        self.apply_with(arg, 0)
    }

    /// `Applicable.apply(arg, control)` com o `EvalControl` que o avaliador passa; só os valores
    /// que o avaliador define o leem.
    pub fn apply_with(&self, arg: &Value, control: i32) -> VResult<Value> {
        crate::source::guard(self, || self.apply_with_unguarded(arg, control))
    }

    /// `apply_with` sem o embrulho da exceção (`source::guard`).
    fn apply_with_unguarded(&self, arg: &Value, control: i32) -> VResult<Value> {
        match self {
            Value::Ext(ext) => match ext.apply(self, arg, control) {
                Some(result) => result,
                None => Err(crate::error::ValueError::wrong_invocation(format!(
                    "apply de um valor que não é uma função: {}",
                    self.to_text()
                ))),
            },
            Value::Tuple(tuple) => tuple_apply(tuple, self, arg),
            Value::Record(record) => record_apply(record, self, arg),
            Value::Fcn(_) => {
                let result = self.select_one(arg)?;
                match result {
                    Some(value) => Ok(value),
                    None => fail(format!(
                        "Attempted to apply function:\n{}\nto argument {}, which is not in the domain of the function.",
                        self.ppr()?,
                        arg.ppr()?
                    )),
                }
            }
            _ => Err(crate::error::ValueError::wrong_invocation(format!(
                "apply de um valor que não é uma função: {}",
                self.to_text()
            ))),
        }
    }

    /// `Applicable.apply(Value[] args, control)`: o argumento de uma tupla de um só elemento; uma
    /// função aplica à tupla dos argumentos.
    pub fn apply_args(&self, args: &[Value]) -> VResult<Value> {
        self.apply_args_with(args, 0)
    }

    /// `Applicable.apply(args, control)`.
    pub fn apply_args_with(&self, args: &[Value], control: i32) -> VResult<Value> {
        crate::source::guard(self, || self.apply_args_with_unguarded(args, control))
    }

    /// `apply_args_with` sem o embrulho da exceção (`source::guard`).
    fn apply_args_with_unguarded(&self, args: &[Value], control: i32) -> VResult<Value> {
        match self {
            Value::Ext(ext) => match ext.apply_args(self, args, control) {
                Some(result) => result,
                None => Err(crate::error::ValueError::wrong_invocation(
                    "apply de um valor que não é uma função",
                )),
            },
            Value::Tuple(_) => {
                if args.len() != 1 {
                    return fail("Attetmpted to apply tuple with wrong number of arguments.");
                }
                self.apply(&args[0])
            }
            Value::Record(_) => {
                if args.len() != 1 {
                    return fail("Attempted to apply record to more than one arguments.");
                }
                self.apply(&args[0])
            }
            Value::Fcn(_) => self.apply(&Value::tuple(args.to_vec())),
            _ => Err(crate::error::ValueError::wrong_invocation(
                "apply de um valor que não é uma função",
            )),
        }
    }

    /// `Applicable.select(arg)`: o valor do argumento, ou `None` se ele não está no domínio. Um
    /// elemento nulo (de um `EXCEPT` fora da tupla) é, para o original, o mesmo que "não está".
    pub fn select_one(&self, arg: &Value) -> VResult<Option<Value>> {
        crate::source::guard(self, || self.select_one_unguarded(arg))
    }

    /// `select_one` sem o embrulho da exceção (`source::guard`).
    fn select_one_unguarded(&self, arg: &Value) -> VResult<Option<Value>> {
        Ok(self
            .select_raw(arg)?
            .filter(|value| !matches!(value, Value::Null)))
    }

    fn select_raw(&self, arg: &Value) -> VResult<Option<Value>> {
        match self {
            Value::Ext(ext) => match ext.select(self, arg) {
                Some(result) => result,
                None => Err(crate::error::ValueError::wrong_invocation(
                    "select de um valor que não é uma função",
                )),
            },
            Value::Tuple(tuple) => {
                let Value::Int(idx) = arg else {
                    return fail(format!(
                        "Attempted to apply tuple to a non-integer argument {}.",
                        arg.ppr()?
                    ));
                };
                Ok(if *idx > 0 && (*idx as usize) <= tuple.elems.len() {
                    Some(tuple.elems[*idx as usize - 1].clone())
                } else {
                    None
                })
            }
            Value::Record(record) => {
                let Value::Str(name) = arg else {
                    return fail(format!(
                        "Attempted to apply record to a non-string argument {}.",
                        arg.ppr()?
                    ));
                };
                Ok(record.select(*name))
            }
            Value::Fcn(fcn) => {
                if let Some(intv) = fcn.intv {
                    let Value::Int(idx) = arg else {
                        return fail(format!(
                            "Attempted to apply function with integer domain to the non-integer argument {}",
                            arg.ppr()?
                        ));
                    };
                    if *idx >= intv.low && *idx <= intv.high {
                        return Ok(Some(fcn.value_at((*idx - intv.low) as usize)));
                    }
                    return Ok(None);
                }
                fcn.select_domain(arg)
            }
            _ => Err(crate::error::ValueError::wrong_invocation(
                "select de um valor que não é uma função",
            )),
        }
    }

    /// `Value.select(path)`: desce pelo caminho; `None` se algum passo sai do domínio.
    pub fn select(&self, path: &[Value]) -> VResult<Option<Value>> {
        let mut borrowed: Option<&Value> = Some(self);
        let mut owned: Option<Value> = None;
        for elem in path {
            let receiver = borrowed.unwrap_or_else(|| owned.as_ref().expect("valor em curso"));
            if !receiver.is_applicable() {
                return fail(format!(
                    "Attempted to apply EXCEPT construct to the value {}.",
                    receiver.ppr()?
                ));
            }
            if let Value::Fcn(fcn) = receiver {
                if let Some(selected) = fcn.select_ref(elem)? {
                    match selected {
                        Some(next) if !matches!(next, Value::Null) => {
                            borrowed = Some(next);
                            continue;
                        }
                        _ => return Ok(None),
                    }
                }
            }
            match receiver.select_one(elem)? {
                Some(next) => {
                    borrowed = None;
                    owned = Some(next);
                }
                None => return Ok(None),
            }
        }
        Ok(Some(match borrowed {
            Some(val) => val.clone(),
            None => owned.unwrap_or_else(|| self.clone()),
        }))
    }

    /// `Applicable.getDomain()`: o conjunto dos argumentos.
    pub fn get_domain(&self) -> VResult<Value> {
        crate::source::guard(self, || self.get_domain_unguarded())
    }

    /// `get_domain` sem o embrulho da exceção (`source::guard`).
    fn get_domain_unguarded(&self) -> VResult<Value> {
        match self {
            Value::Ext(ext) => match ext.get_domain(self) {
                Some(result) => result,
                None => Err(crate::error::ValueError::wrong_invocation(
                    "getDomain de um valor que não é uma função",
                )),
            },
            Value::Tuple(tuple) => Ok(Value::interval(1, tuple.elems.len() as i32)),
            Value::Record(record) => {
                let elems = (0..record.len())
                    .map(|i| Value::Str(record.name_at(i)))
                    .collect();
                Ok(Value::set(elems, record.is_normalized()))
            }
            Value::Fcn(fcn) => {
                if let Some(intv) = fcn.intv {
                    return Ok(Value::Interval(intv));
                }
                fcn.normalize()?;
                let elems = fcn.domain_vec();
                Ok(Value::set(elems, true))
            }
            _ => Err(crate::error::ValueError::wrong_invocation(
                "getDomain de um valor que não é uma função",
            )),
        }
    }

    pub(crate) fn tuple_take_except(&self, ex: &ValueExcept) -> VResult<Value> {
        let Value::Tuple(tuple) = self else {
            unreachable!("take_except de uma tupla")
        };
        if ex.has_more() {
            let tlen = tuple.elems.len();
            let arc = ex.current().clone();
            if let Value::Int(value) = arc {
                let idx = i64::from(value) - 1;
                let mut new_elems = vec![Value::Null; tlen];
                if 0 <= idx && (idx as usize) < tlen {
                    new_elems.clone_from_slice(&tuple.elems);
                    ex.advance();
                    new_elems[idx as usize] = tuple.elems[idx as usize].take_except(ex)?;
                }
                return Ok(Value::Tuple(Arc::new(Tuple { elems: new_elems })));
            }
            sink::print_warning(ec::TLC_WRONG_TUPLE_FIELD_NAME, &[arc.ppr()?]);
        }
        Ok(ex.value.clone())
    }

    pub(crate) fn record_take_except(&self, ex: &ValueExcept) -> VResult<Value> {
        let Value::Record(record) = self else {
            unreachable!("take_except de um registro")
        };
        if ex.has_more() {
            let rlen = record.len();
            let arc = ex.current().clone();
            if let Value::Str(name) = arc {
                let mut new_values = Vec::with_capacity(rlen);
                for i in 0..rlen {
                    if record.name_at(i) == name {
                        ex.advance();
                        new_values.push(record.with_value(i, |val| val.take_except(ex))?);
                    } else {
                        new_values.push(record.value_at(i));
                    }
                }
                // os nomes se repartem se o registro já está normalizado; senão ganham uma cópia
                let names = record.names_for_copy();
                return Ok(Value::Record(Arc::new(Record::with_shared_names(
                    names,
                    new_values,
                    record.is_normalized(),
                ))));
            }
            sink::print_warning(ec::TLC_WRONG_RECORD_FIELD_NAME, &[arc.ppr()?]);
        }
        Ok(ex.value.clone())
    }

    pub(crate) fn fcn_take_except(&self, ex: &ValueExcept) -> VResult<Value> {
        let Value::Fcn(fcn) = self else {
            unreachable!("take_except de uma função")
        };
        if !ex.has_more() {
            return Ok(ex.value.clone());
        }
        let flen = fcn.raw_len();
        if let Some(intv) = fcn.intv {
            if let Value::Int(idx) = *ex.current() {
                let new_values = if idx >= intv.low && idx <= intv.high {
                    let vidx = (idx - intv.low) as usize;
                    ex.advance();
                    // O original grava em `newValues[idx]` (e não em `[vidx]`): fora do array é
                    // `ArrayIndexOutOfBoundsException`, e dentro dele pode ser a posição errada.
                    let updated = fcn.with_value(vidx, |val| val.take_except(ex))?;
                    let at = usize::try_from(idx).ok().filter(|&at| at < flen).unwrap_or_else(|| {
                        panic!("ArrayIndexOutOfBoundsException: Index {idx} out of bounds for length {flen}")
                    });
                    fcn.replace_value(at, updated)
                } else {
                    fcn.read_values_vec()
                };
                return Ok(Value::Fcn(Arc::new(FcnRcd::from_interval(
                    intv, new_values,
                ))));
            }
        } else if let Some(i) = fcn.find_domain_index_for_except(ex.current())? {
            ex.advance();
            let updated = fcn.with_value(i, |val| val.take_except(ex))?;
            let new_values = fcn.replace_value(i, updated);
            let new_domain = fcn.domain_for_copy();
            return Ok(Value::Fcn(Arc::new(FcnRcd::with_shared_domain(
                new_domain,
                new_values,
                fcn.is_normalized(),
            ))));
        }
        Ok(self.clone())
    }
}

fn tuple_apply(tuple: &Tuple, this: &Value, arg: &Value) -> VResult<Value> {
    let Value::Int(idx) = arg else {
        return fail("Attempted to apply tuple to a non-integer argument.");
    };
    if *idx <= 0 || (*idx as usize) > tuple.elems.len() {
        return fail(format!(
            "Attempted to apply tuple\n{}\nto integer {idx} which is out of domain.",
            this.ppr()?
        ));
    }
    Ok(tuple.elems[*idx as usize - 1].clone())
}

fn record_apply(record: &Record, this: &Value, arg: &Value) -> VResult<Value> {
    let Value::Str(name) = arg else {
        return fail(format!(
            "Attempted to apply record to a non-string value {}.",
            arg.ppr()?
        ));
    };
    for i in 0..record.len() {
        if record.name_at(i) == *name {
            return Ok(record.value_at(i));
        }
    }
    let shown = tla_intern::text_of(*name)
        .map(|t| t.to_string())
        .unwrap_or_default();
    fail(format!(
        "Attempted to apply the record\n{}\nto nonexistent record field {shown}.",
        this.ppr()?
    ))
}
