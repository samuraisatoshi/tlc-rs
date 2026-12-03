//! O que as classes de módulo têm em comum: os erros que elas lançam, a conversão de parâmetro que o `MethodHandle` faz e a impressão digital de que `hashCode()` precisa.
//!
//! Derivado de `tlc2/value/impl/MethodValue.java` e de `tlc2/module/*.java` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::cell::RefCell;
use std::sync::Arc;

use tla_value::error::VResult;
use tla_value::{Fp64, Value, ValueError};

thread_local! {
    static FP64: RefCell<Option<Arc<Fp64>>> = const { RefCell::new(None) };
}

/// A função de impressão digital em uso (`FP64` do original é estado estático).
pub fn set_fp64(fp64: Arc<Fp64>) {
    FP64.with(|slot| *slot.borrow_mut() = Some(fp64));
}

/// A função de impressão digital em uso.
pub fn fp64() -> Arc<Fp64> {
    FP64.with(|slot| {
        slot.borrow()
            .clone()
            .expect("a impressão digital foi iniciada")
    })
}

/// `new EvalException(code, parameters)`.
pub fn eval_error(code: i32, parameters: &[&str]) -> ValueError {
    let parameters: Vec<String> = parameters.iter().map(|text| text.to_string()).collect();
    ValueError::eval(code, &parameters)
}

/// `Values.ppr(v.toString())`.
pub fn ppr(value: &Value) -> VResult<String> {
    value.ppr()
}

/// O `ClassCastException` que o `MethodHandle` lança quando o argumento não tem o tipo do
/// parâmetro (`IntValue`, por exemplo); `MethodValue.apply` o embrulha no erro de método
/// sobrescrito.
pub fn cast_error(arg: &Value, target: &str) -> ValueError {
    ValueError::fail(format!("Cannot cast {} to {}", arg.java_class(), target))
}

/// O argumento `index` como `IntValue`.
pub fn int_arg(args: &[Value], index: usize) -> VResult<i32> {
    match args.get(index) {
        Some(Value::Int(number)) => Ok(*number),
        Some(other) => Err(cast_error(other, "tlc2.value.impl.IntValue")),
        None => panic!(
            "ArrayIndexOutOfBoundsException: Index {index} out of bounds for length {}",
            args.len()
        ),
    }
}

/// `NullPointerException` com a mensagem que a JVM calcula (o jar foi compilado com os nomes das
/// variáveis locais).
pub fn npe(message: &str) -> ! {
    panic!("NullPointerException: {message}")
}

/// O `ClassCastException` de uma conversão `(T) value` dentro do código do módulo.
pub fn class_cast(value: &Value, target: &str) -> ! {
    let from = value.java_class();
    panic!(
        "ClassCastException: class {from} cannot be cast to class {target} ({from} and {target} are in unnamed module of loader 'app')"
    )
}

/// O domínio e os valores de uma função enumerada: `getDomainAsValues()` e `values`.
pub fn fcn_parts(value: &Value) -> Option<(Vec<Value>, Vec<Value>)> {
    let Value::Fcn(fcn) = value else { return None };
    let domain = match (fcn.has_domain_list(), &fcn.intv) {
        (true, _) => fcn.domain_vec(),
        (false, Some(intv)) => (intv.low..=intv.high).map(Value::Int).collect(),
        (false, None) => Vec::new(),
    };
    Some((domain, crate::lock::lock(&fcn.values).clone()))
}

/// `(IntValue) value`: o inteiro, ou o `ClassCastException`.
pub fn cast_int(value: &Value) -> i32 {
    match value {
        Value::Int(number) => *number,
        other => class_cast(other, "tlc2.value.impl.IntValue"),
    }
}
