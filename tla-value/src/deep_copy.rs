//! A cópia profunda de um valor (`deepCopy`): tuplas, registros e funções enumeradas copiam os componentes; conjuntos, intervalos, átomos e operadores devolvem o próprio valor, como no original (por isso normalizar a cópia de um conjunto normaliza o conjunto).
//!
//! Derivado de `tlc2/value/impl/*.java (deepCopy)` do TLA+ Tools, tag v1.7.4 (commit 5a47802b). Licença MIT do original: veja
//! NOTICE.

use std::sync::Arc;

use crate::error::VResult;
use crate::fcn_rcd::FcnRcd;
use crate::record::Record;
use crate::set_enum::SetEnum;
use crate::spin::lock;
use crate::tuple::Tuple;
use crate::value::Value;

impl Value {
    /// Uma cópia profunda com objetos `Arc` novos para isolar as threads da busca em largura:
    /// diferente de `deep_copy`, também descompartilha conjuntos enumerados, domínios de funções e
    /// conjuntos preguiçosos para que duas threads não disputem a mesma contagem de referência.
    pub fn unshared_copy(&self) -> Value {
        match self {
            Value::Set(set) => {
                let elems = (0..set.raw_len())
                    .map(|i| set.raw_at(i).unshared_copy())
                    .collect();
                Value::Set(Arc::new(SetEnum::new(elems, set.is_normalized())))
            }
            Value::Tuple(tuple) => {
                let elems = tuple.elems.iter().map(Value::unshared_copy).collect();
                Value::Tuple(Arc::new(Tuple { elems }))
            }
            Value::Record(record) => {
                let values = (0..record.len())
                    .map(|i| record.value_at(i).unshared_copy())
                    .collect();
                Value::Record(Arc::new(Record::new(
                    record.names_vec(),
                    values,
                    record.is_normalized(),
                )))
            }
            Value::Fcn(fcn) => {
                let values = (0..fcn.raw_len())
                    .map(|i| fcn.value_at(i).unshared_copy())
                    .collect();
                if let Some(intv) = fcn.intv {
                    Value::Fcn(Arc::new(FcnRcd::from_interval(intv, values)))
                } else {
                    let domain = fcn
                        .domain_vec()
                        .into_iter()
                        .map(|v| v.unshared_copy())
                        .collect();
                    Value::Fcn(Arc::new(FcnRcd::from_domain(
                        domain,
                        values,
                        fcn.is_normalized(),
                    )))
                }
            }
            Value::Cup(set) => Value::Cup(Arc::new(set.unshared_copy())),
            Value::Cap(set) => Value::Cap(Arc::new(set.unshared_copy())),
            Value::Diff(set) => Value::Diff(Arc::new(set.unshared_copy())),
            Value::Union(set) => Value::Union(Arc::new(set.unshared_copy())),
            Value::Subset(set) => Value::Subset(Arc::new(set.unshared_copy())),
            Value::SetOfFcns(set) => Value::SetOfFcns(Arc::new(set.unshared_copy())),
            Value::SetOfRcds(set) => Value::SetOfRcds(Arc::new(set.unshared_copy())),
            Value::SetOfTuples(set) => Value::SetOfTuples(Arc::new(set.unshared_copy())),
            other => other.clone(),
        }
    }

    /// `deepCopy()`.
    pub fn deep_copy(&self) -> VResult<Value> {
        crate::source::guard(self, || self.deep_copy_unguarded())
    }

    /// `deep_copy` sem o embrulho da exceção (`source::guard`).
    fn deep_copy_unguarded(&self) -> VResult<Value> {
        match self {
            Value::Tuple(tuple) => {
                let elems = tuple
                    .elems
                    .iter()
                    .map(Value::deep_copy)
                    .collect::<VResult<Vec<_>>>()?;
                Ok(Value::Tuple(Arc::new(Tuple { elems })))
            }
            Value::Record(record) => {
                let values = lock(&record.values)
                    .iter()
                    .map(Value::deep_copy)
                    .collect::<VResult<Vec<_>>>()?;
                // Os nomes também se copiam: normalizar o original não pode mexer na cópia.
                let names = record.names_vec();
                Ok(Value::Record(Arc::new(Record::new(
                    names,
                    values,
                    record.is_normalized(),
                ))))
            }
            Value::Fcn(fcn) => {
                let values = lock(&fcn.values)
                    .iter()
                    .map(Value::deep_copy)
                    .collect::<VResult<Vec<_>>>()?;
                Ok(Value::Fcn(Arc::new(FcnRcd::with_values(fcn, values))))
            }
            Value::Ext(ext) => ext.deep_copy(self),
            Value::Null => crate::value::npe(),
            other => Ok(other.clone()),
        }
    }

    /// O nome completo da classe de Java do valor (`getClass().getName()`).
    pub fn java_class(&self) -> &'static str {
        crate::kind::java_class(self.kind())
    }

    /// `toStringUnchecked()`: o texto do valor, sem engolir os erros dos componentes.
    pub fn to_string_unchecked(&self) -> VResult<String> {
        let mut out = String::new();
        self.print(&mut out, 0, false)?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn int(value: i32) -> Value {
        Value::Int(value)
    }

    #[test]
    fn a_tuple_copies_its_components_but_a_set_is_shared() {
        let _gate = tla_intern::exclusive();
        let set = Value::set(vec![int(2), int(1), int(2)], false);
        let tuple = Value::tuple(vec![set.clone(), int(3)]);
        let copy = tuple.deep_copy().expect("copiar");
        let (Value::Tuple(original), Value::Tuple(copied)) = (&tuple, &copy) else {
            panic!("tuplas")
        };
        assert!(!Arc::ptr_eq(original, copied));
        // o conjunto é o mesmo objeto: normalizar a cópia normaliza o original
        assert!(copied.elems[0].same_object(&set));
        copy.deep_normalize().expect("normalizar");
        assert!(set.is_normalized());
    }

    #[test]
    fn a_record_copy_has_its_own_name_array() {
        let _gate = tla_intern::exclusive();
        // os campos se ordenam pelo número de internação: `a` vem antes de `b`
        let a = tla_intern::intern("a");
        let b = tla_intern::intern("b");
        let names = vec![b, a];
        let record = Value::record(names, vec![int(1), int(2)], false);
        let copy = record.deep_copy().expect("copiar");
        record.normalize().expect("normalizar o original");
        // normalizar o original reordena os nomes dele, não os da cópia
        assert!(!copy.is_normalized());
        assert_eq!(copy.text().unwrap(), "[b |-> 1, a |-> 2]");
        assert_eq!(record.text().unwrap(), "[a |-> 2, b |-> 1]");
    }

    #[test]
    fn atoms_and_models_are_their_own_copy() {
        let _gate = tla_intern::exclusive();
        let model = crate::model::make("m1");
        assert!(model.deep_copy().unwrap().same_object(&model));
        assert!(Value::string("s")
            .deep_copy()
            .unwrap()
            .same_object(&Value::string("s")));
        assert_eq!(model.java_class(), "tlc2.value.impl.ModelValue");
    }
}
